// Script classes: the Rust traits for parts, tools, characters, worlds, games and
// terrain, split server/client classes, and the registration that exposes them.
// Copyright (c) 2026 The ATL Team.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::{Any, TypeId};
use core::cell::RefCell;
use core::marker::PhantomData;

use crate::callback::{self, current_self, enter, release_owned_by, with_self};
use crate::sm::{
    log, Character, CollisionHit, Color, Connection, Container, Harvestable, Interactable, Joint, MaterialWeights,
    MeleeHit, MineSpawn, Network, Player, ProjectileHit, ScriptableObject, ClientScriptableObject, Shape, Storage,
    Target, TerrainColor, Tool, Unit, Uuid, Vec3, World, WorldCollision, WorldMeleeHit, WorldProjectileHit,
};
use crate::sys::{self, Handle};
use crate::value::{Arg, Args, FromLua, Global, IntoLua, Value};
use crate::wire::{self, AssembleResult, Assembler, Message, Packet, PacketKind, Reader, TypeInfo, UnpackError};

// Arguments and handlers

/// A callback parameter read from the game's arguments. FromLua types read one argument;
/// the hit structs (ProjectileHit, ...) read several.
pub trait FromArgs: Sized {
    /// Reads the value from the callback's arguments, starting at args[i], and moves i past it.
    ///
    /// # Arguments
    /// * `args` - the callback's argument list.
    /// * `i` - the 1-based index to start at; advanced past what was read.
    ///
    /// # Returns
    /// The value.
    fn from_args(args: &Value, i: &mut i32) -> Self;
}
impl<T: FromLua> FromArgs for T {
    fn from_args(args: &Value, i: &mut i32) -> Self {
        let v = args.get(*i);
        *i += 1;
        v
    }
}

/// A function the game can call on a script object: fn(&mut T, params...) -> R, with
/// FromArgs parameters and an IntoLua result.
pub trait Handler<T, M>: 'static {
    /// Converts the arguments, calls the function on the object and converts its result.
    ///
    /// # Arguments
    /// * `obj` - the script object.
    /// * `args` - the Lua arguments.
    ///
    /// # Returns
    /// The function's result, converted to Lua.
    fn invoke(&self, obj: &mut T, args: &Value) -> Value;
}
macro_rules! handler {
    ($($a:ident $v:ident),*) => {
        impl<T, F, R, $($a,)*> Handler<T, (R, $($a,)*)> for F
        where
            F: Fn(&mut T, $($a),*) -> R + 'static,
            R: IntoLua,
            $($a: FromArgs,)*
        {
            #[allow(unused_variables, unused_mut)]
            fn invoke(&self, obj: &mut T, args: &Value) -> Value {
                let mut i = 1;
                $(let $v = $a::from_args(args, &mut i);)*
                Value::from(&(self)(obj, $($v),*))
            }
        }
    };
}
handler!();
handler!(A a);
handler!(A a, B b);
handler!(A a, B b, C c);
handler!(A a, B b, C c, D d);
handler!(A a, B b, C c, D d, E e);
handler!(A a, B b, C c, D d, E e, G g);
handler!(A a, B b, C c, D d, E e, G g, H h);
handler!(A a, B b, C c, D d, E e, G g, H h, I i2);
handler!(A a, B b, C c, D d, E e, G g, H h, I i2, J j);
handler!(A a, B b, C c, D d, E e, G g, H h, I i2, J j, K k);

/// A typed-message handler of a server half: `fn(&mut T, &Msg)`, optionally with a third `Player sender`.
pub trait ServerHandler<T, M>: 'static {
    /// The message type.
    type Msg: Message;
    #[doc(hidden)]
    fn run(&self, obj: &mut T, msg: &Self::Msg, sender: &Value);
}
impl<T, Msg: Message, F: Fn(&mut T, &Msg) + 'static> ServerHandler<T, (Msg,)> for F {
    type Msg = Msg;
    fn run(&self, obj: &mut T, msg: &Msg, _: &Value) {
        self(obj, msg)
    }
}
impl<T, Msg: Message, F: Fn(&mut T, &Msg, Player) + 'static> ServerHandler<T, (Msg, Player)> for F {
    type Msg = Msg;
    fn run(&self, obj: &mut T, msg: &Msg, sender: &Value) {
        self(obj, msg, Player::new(sender.clone()))
    }
}
/// A typed-message handler of a client half: `fn(&mut T, &Msg)`.
pub trait ClientHandler<T, M>: 'static {
    /// The message type.
    type Msg: Message;
    #[doc(hidden)]
    fn run(&self, obj: &mut T, msg: &Self::Msg);
}
impl<T, Msg: Message, F: Fn(&mut T, &Msg) + 'static> ClientHandler<T, (Msg,)> for F {
    type Msg = Msg;
    fn run(&self, obj: &mut T, msg: &Msg) {
        self(obj, msg)
    }
}

// Callback results the game receives as several values

/// What a tool's client_onEquippedUpdate returns: whether to stop the primary (left click) and
/// secondary (right click) input from also doing the game's default action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputBlock {
    pub primary: bool,
    pub secondary: bool,
}

/// Packs several values into a table the loader hands back to the game as several results, for
/// callbacks that return more than one value.
///
/// # Arguments
/// * `values` - the results, in order.
///
/// # Returns
/// The packed results.
pub fn multi(values: &[Value]) -> Value {
    let t = Value::table();
    for (i, v) in values.iter().enumerate() {
        t.set(i as i32 + 1, v);
    }
    t.set("n", &(values.len() as i32)).set("__atlMulti", &true);
    t
}
impl IntoLua for InputBlock {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(multi(&[Value::from(&self.primary), Value::from(&self.secondary)]))
    }
}
impl IntoLua for TerrainColor {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(multi(&[Value::from(&self.r), Value::from(&self.g), Value::from(&self.b)]))
    }
}
impl IntoLua for MaterialWeights {
    fn to_arg(&self) -> Arg<'_> {
        let v: Vec<Value> = self.weights.iter().map(Value::from).collect();
        Arg::Owned(multi(&v))
    }
}

/// The culling portals and zones that hide parts of the world the camera can't see.
#[derive(Clone, Debug, Default)]
pub struct CullingZoneTree {
    pub portals: Value,
    pub zones: Value,
}
impl IntoLua for CullingZoneTree {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(multi(&[self.portals.clone(), self.zones.clone()]))
    }
}
impl FromLua for MineSpawn {
    fn from_lua(v: &Value) -> Self {
        MineSpawn { position: v.get("position"), spawn_id: v.number("spawnId") as i32 }
    }
}

// The script instance

/// The Lua script instance (`self`) whose code is running right now.
///
/// # Returns
/// The instance, or nil outside any script.
pub fn this() -> Value {
    Value::borrow(current_self())
}

/// Calls the Lua base class's version of a method for the running script, when its class extends
/// a Lua class (the `base` argument of scriptClass).
///
/// # Arguments
/// * `method` - the method's name.
/// * `args` - the arguments to pass.
///
/// # Returns
/// The base method's first result converted to R, or nil converted to R if there is none.
pub fn call_base<R: FromLua>(method: &str, args: impl Args) -> R {
    let me = this();
    let mut f = me.field("__atlBase");
    if !f.is_nil() {
        f = f.field(method);
    }
    if f.is_nil() {
        return R::from_lua(&Value::nil());
    }
    let prepared = args.prepare();
    let n = unsafe {
        sys::call_begin();
        sys::arg_value(me.handle());
        for a in prepared.as_ref() {
            a.push();
        }
        sys::call(f.handle())
    };
    drop(prepared);
    if n < 0 {
        crate::value::lua_error("atl: call failed");
    }
    R::from_result(n)
}

/// Runs a closure on the running script's object of type T, for example from a GUI or trigger
/// callback. If that object is busy, the closure runs once its current callback returns.
///
/// # Arguments
/// * `f` - the closure; it gets the object.
///
/// # Returns
/// False if the running script has no object of type T.
pub fn with_mut<T: 'static>(f: impl FnOnce(&mut T) + 'static) -> bool {
    let self_h = current_self();
    let Some(obj) = find_object(self_h, TypeId::of::<T>()) else { return false };
    run_on(&obj, self_h, move |o| {
        if let Some(t) = o.downcast_mut::<T>() {
            f(t);
        }
        Value::nil()
    });
    true
}

type Obj = Rc<RefCell<Box<dyn Any>>>;

/// Runs `f` on `obj` with `self_h` as the running script, or defers it if `obj` is already running.
fn run_on(obj: &Obj, self_h: Handle, f: impl FnOnce(&mut dyn Any) -> Value + 'static) -> Value {
    match obj.try_borrow_mut() {
        Ok(mut b) => with_self(self_h, || f(&mut **b)),
        Err(_) => {
            let obj = obj.clone();
            callback::defer(move || {
                if let Ok(mut b) = obj.try_borrow_mut() {
                    with_self(self_h, || f(&mut **b));
                }
            });
            Value::nil()
        }
    }
}

struct Instance {
    class: usize,
    main: Option<(TypeId, Obj)>,
    server: Option<(TypeId, Obj)>,
    client: Option<(TypeId, Obj)>,
    server_parts: Rc<RefCell<Assembler>>,
    client_parts: Rc<RefCell<Assembler>>,
}

static INSTANCES: Global<Vec<Option<Instance>>> = Global::new(Vec::new());

fn find_object(self_h: Handle, ty: TypeId) -> Option<Obj> {
    let list = unsafe { INSTANCES.get() };
    let inst = list.get(self_h as usize)?.as_ref()?;
    [&inst.main, &inst.server, &inst.client]
        .into_iter()
        .flatten()
        .find(|(t, _)| *t == ty)
        .map(|(_, o)| o.clone())
}

/// Which object of an instance a method runs on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Main,
    Server,
    Client,
}

/// The object `part` of instance `self_h`, created on first use.
fn instance_part(self_h: Handle, class: usize, entry: &ClassEntry, part: Part, create: bool) -> Option<Obj> {
    let list = unsafe { INSTANCES.get() };
    let idx = self_h as usize;
    if list.len() <= idx {
        if !create {
            return None;
        }
        list.resize_with(idx + 1, || None);
    }
    if list[idx].as_ref().is_some_and(|i| i.class != class) {
        return None;
    }
    if list[idx].is_none() {
        if !create {
            return None;
        }
        list[idx] = Some(Instance {
            class,
            main: None,
            server: None,
            client: None,
            server_parts: Rc::default(),
            client_parts: Rc::default(),
        });
    }
    let inst = list[idx].as_mut().unwrap();
    let (slot, maker) = match part {
        Part::Main => (&mut inst.main, entry.create),
        Part::Server => (&mut inst.server, entry.create_server),
        Part::Client => (&mut inst.client, entry.create_client),
    };
    if slot.is_none() {
        let (ty, make) = maker?;
        *slot = Some((ty, Rc::new(RefCell::new(make()))));
        if let (Part::Main, Some(t)) = (part, &entry.terrain) {
            unsafe { *CURRENT_TERRAIN.get() = Some((slot.as_ref().unwrap().1.clone(), *t)) };
        }
    }
    slot.as_ref().map(|(_, o)| o.clone())
}

fn assembler(self_h: Handle, server: bool) -> Option<Rc<RefCell<Assembler>>> {
    let list = unsafe { INSTANCES.get() };
    let inst = list.get(self_h as usize)?.as_ref()?;
    Some(if server { inst.server_parts.clone() } else { inst.client_parts.clone() })
}

// The class registry

/// Which side may call a method. Engine callbacks are Any: the game already only calls
/// server_* on the server. A split class's custom methods are pinned to their half.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Any,
    Server,
    Client,
}

type Thunk = Box<dyn Fn(&mut dyn Any, &Value) -> Value>;
type MakeObj = (TypeId, fn() -> Box<dyn Any>);
type MsgThunk = Rc<dyn Fn(&mut dyn Any, &mut Reader, &Value) -> bool>;

enum Kind {
    Call(Part, Rc<Thunk>),
    /// client_onDestroy of a plain class: the override (if any), then cleanup.
    ClientDestroy,
    /// client_onDestroy of a split class.
    SplitClientDestroy,
    /// Typed messages arriving on a side.
    Inbox(Side),
    /// client_onClientDataUpdate of a split class: synced state or the client half's own.
    ClientData,
}

struct MethodEntry {
    name: &'static str,
    side: Side,
    kind: Kind,
}

struct HandlerEntry {
    info: TypeInfo,
    run: MsgThunk,
}

#[derive(Clone, Copy)]
struct TerrainFast {
    height: fn(&mut dyn Any, f64, f64, i32) -> f64,
    clutter: fn(&mut dyn Any, f64, f64) -> i32,
}

#[derive(Default)]
struct ClassEntry {
    name: &'static str,
    split: bool,
    create: Option<MakeObj>,
    create_server: Option<MakeObj>,
    create_client: Option<MakeObj>,
    methods: Vec<MethodEntry>,
    client_destroy: Option<Rc<Thunk>>,
    client_data: Option<Rc<Thunk>>,
    client_data_hooked: bool,
    server_handlers: Vec<HandlerEntry>,
    client_handlers: Vec<HandlerEntry>,
    server_type: &'static str,
    client_type: &'static str,
    terrain: Option<TerrainFast>,
}

static CLASSES: Global<Vec<Rc<RefCell<ClassEntry>>>> = Global::new(Vec::new());
static CURRENT_TERRAIN: Global<Option<(Obj, TerrainFast)>> = Global::new(None);

/// Traps the mod with a registration error.
fn class_error(message: &str) -> ! {
    sys::abort_str(message)
}

fn thunk<T: 'static, M, H: Handler<T, M>>(h: H) -> Rc<Thunk> {
    Rc::new(Box::new(move |o: &mut dyn Any, args: &Value| match o.downcast_mut::<T>() {
        Some(t) => h.invoke(t, args),
        None => Value::nil(),
    }))
}

fn make<T: Default + 'static>() -> MakeObj {
    (TypeId::of::<T>(), || Box::new(T::default()))
}

/// The registration of a script class; #[atl::class] builds one. Chain .method("name",
/// T::name) to add custom methods.
pub struct ClassBuilder<T> {
    entry: ClassEntry,
    _t: PhantomData<T>,
}

impl<T: Default + 'static> ClassBuilder<T> {
    /// Starts registering T as a script class. #[atl::class] does this for you.
    ///
    /// # Arguments
    /// * `name` - the class name the game uses, as in the part's JSON definition (scriptClass).
    ///
    /// # Returns
    /// The builder.
    pub fn new(name: &'static str) -> Self {
        let mut entry = ClassEntry { name, create: Some(make::<T>()), ..Default::default() };
        // client_onDestroy always exists: it frees what the script owned.
        entry.methods.push(MethodEntry { name: "client_onDestroy", side: Side::Any, kind: Kind::ClientDestroy });
        ClassBuilder { entry, _t: PhantomData }
    }

    /// Adds an engine callback under its game name.
    ///
    /// # Arguments
    /// * `name` - the game's callback name, such as "server_onCreate".
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn callback<M>(mut self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.entry.methods.push(MethodEntry { name, side: Side::Any, kind: Kind::Call(Part::Main, thunk(h)) });
        self
    }

    /// Adds a custom method the game can call by name, such as a send_to_server target, with its
    /// parameters converted from Lua by type.
    ///
    /// # Arguments
    /// * `name` - the method's name in Lua.
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn method<M>(self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.callback(name, h)
    }

    /// Sets the class's own client_onDestroy, which runs before the script's resources are freed.
    ///
    /// # Arguments
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn client_destroy<M>(mut self, h: impl Handler<T, M>) -> Self {
        self.entry.client_destroy = Some(thunk(h));
        self
    }
    /// Adds the class to the registry.
    pub fn register(self) {
        unsafe { CLASSES.get() }.push(Rc::new(RefCell::new(self.entry)));
    }
}

impl<T: TerrainScript> ClassBuilder<T> {
    /// Marks the class as a terrain script: Init always exists, and get_height_at and
    /// get_clutter_idx_at take a faster path.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn terrain(mut self) -> Self {
        if !self.entry.methods.iter().any(|m| m.name == "Init") {
            self = self.callback("Init", <T as TerrainScript>::init);
        }
        self.entry.terrain = Some(TerrainFast {
            height: |o, x, y, lod| o.downcast_mut::<T>().map_or(0.0, |t| t.get_height_at(x, y, lod)),
            clutter: |o, x, y| o.downcast_mut::<T>().map_or(-1, |t| t.get_clutter_idx_at(x, y)),
        });
        self
    }
}

/// The split class registered as `name`, created on first use.
fn split_entry(name: &'static str) -> Rc<RefCell<ClassEntry>> {
    let classes = unsafe { CLASSES.get() };
    if let Some(e) = classes.iter().find(|e| {
        let e = e.borrow();
        e.split && e.name == name
    }) {
        return e.clone();
    }
    let mut entry = ClassEntry { name, split: true, ..Default::default() };
    entry.methods.push(MethodEntry { name: "client_onDestroy", side: Side::Any, kind: Kind::SplitClientDestroy });
    let e = Rc::new(RefCell::new(entry));
    classes.push(e.clone());
    e
}

fn add_handler(e: &mut ClassEntry, server: bool, info: TypeInfo, run: MsgThunk) {
    let handlers = if server { &mut e.server_handlers } else { &mut e.client_handlers };
    if handlers.iter().any(|h| h.info.name == info.name) {
        class_error(&alloc::format!("atl: split class \"{}\" has two handlers for {}", e.name, info.display));
    }
    let first = handlers.is_empty();
    handlers.push(HandlerEntry { info, run });
    if first {
        let (name, side) = if server { (wire::SERVER_INBOX, Side::Server) } else { (wire::CLIENT_INBOX, Side::Client) };
        e.methods.push(MethodEntry { name, side, kind: Kind::Inbox(side) });
    }
    if !server {
        hook_client_data(e);
    }
}

fn hook_client_data(e: &mut ClassEntry) {
    if e.client_data_hooked {
        return;
    }
    e.client_data_hooked = true;
    e.methods.push(MethodEntry { name: "client_onClientDataUpdate", side: Side::Any, kind: Kind::ClientData });
}

/// The registration of the server half of a split class; #[atl::server] builds one.
pub struct ServerBuilder<T> {
    entry: Rc<RefCell<ClassEntry>>,
    _t: PhantomData<T>,
}

impl<T: ServerShapeClass> ServerBuilder<T> {
    /// Registers T as the server half of a split class. #[atl::server] does this for you.
    ///
    /// # Arguments
    /// * `class_name` - the class name the game uses; the client half registers under the same name.
    /// * `type_name` - T's name, used in messages and logs.
    ///
    /// # Returns
    /// The builder.
    pub fn new(class_name: &'static str, type_name: &'static str) -> Self {
        let entry = split_entry(class_name);
        {
            let mut e = entry.borrow_mut();
            if e.create_server.is_some() {
                class_error(&alloc::format!("atl: split class \"{}\" has two server halves", class_name));
            }
            e.create_server = Some(make::<T>());
            e.server_type = type_name;
        }
        ServerBuilder { entry, _t: PhantomData }
    }

    /// Adds an engine callback under its game name. The game only calls it on the server.
    ///
    /// # Arguments
    /// * `name` - the game's callback name, such as "server_onCreate".
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn callback<M>(self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.entry.borrow_mut().methods.push(MethodEntry {
            name,
            side: Side::Any,
            kind: Kind::Call(Part::Server, thunk(h)),
        });
        self
    }

    /// Adds a network target or other custom method of this half. It only runs on the server: a call
    /// that arrives on a client is logged and dropped.
    ///
    /// # Arguments
    /// * `name` - the method's name in Lua.
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn method<M>(self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.entry.borrow_mut().methods.push(MethodEntry {
            name,
            side: Side::Server,
            kind: Kind::Call(Part::Server, thunk(h)),
        });
        self
    }

    /// Adds a typed-message handler: fn(&mut self, &Msg), or fn(&mut self, &Msg, Player) to also get
    /// the sender.
    ///
    /// # Arguments
    /// * `h` - the handler.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn on<M, H: ServerHandler<T, M>>(self, h: H) -> Self {
        let info = wire::register::<H::Msg>();
        let run: MsgThunk = Rc::new(move |o: &mut dyn Any, r: &mut Reader, sender: &Value| {
            let msg = <H::Msg as wire::Codec>::read(r);
            if !r.done() {
                return false;
            }
            if let Some(t) = o.downcast_mut::<T>() {
                h.run(t, &msg, sender);
            }
            true
        });
        add_handler(&mut self.entry.borrow_mut(), true, info, run);
        self
    }
    /// Finishes the registration.
    pub fn register(self) {}
}

/// The registration of the client half of a split class; #[atl::client] builds one.
pub struct ClientBuilder<T> {
    entry: Rc<RefCell<ClassEntry>>,
    _t: PhantomData<T>,
}

impl<T: ClientShapeClass> ClientBuilder<T> {
    /// Registers T as the client half of a split class. #[atl::client] does this for you.
    ///
    /// # Arguments
    /// * `class_name` - the class name the game uses; the server half registers under the same name.
    /// * `type_name` - T's name, used in messages and logs.
    ///
    /// # Returns
    /// The builder.
    pub fn new(class_name: &'static str, type_name: &'static str) -> Self {
        let entry = split_entry(class_name);
        {
            let mut e = entry.borrow_mut();
            if e.create_client.is_some() {
                class_error(&alloc::format!("atl: split class \"{}\" has two client halves", class_name));
            }
            e.create_client = Some(make::<T>());
            e.client_type = type_name;
        }
        ClientBuilder { entry, _t: PhantomData }
    }

    /// Adds an engine callback under its game name. The game only calls it on clients.
    ///
    /// # Arguments
    /// * `name` - the game's callback name, such as "client_onInteract".
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn callback<M>(self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.entry.borrow_mut().methods.push(MethodEntry {
            name,
            side: Side::Any,
            kind: Kind::Call(Part::Client, thunk(h)),
        });
        self
    }

    /// Adds a network target or other custom method of this half. It only runs on clients: a call that
    /// arrives on the server is logged and dropped.
    ///
    /// # Arguments
    /// * `name` - the method's name in Lua.
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn method<M>(self, name: &'static str, h: impl Handler<T, M>) -> Self {
        self.entry.borrow_mut().methods.push(MethodEntry {
            name,
            side: Side::Client,
            kind: Kind::Call(Part::Client, thunk(h)),
        });
        self
    }

    /// Sets the half's own on_destroy, which runs before the script's resources are freed.
    ///
    /// # Arguments
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn client_destroy<M>(self, h: impl Handler<T, M>) -> Self {
        self.entry.borrow_mut().client_destroy = Some(thunk(h));
        self
    }

    /// Sets the half's own on_client_data_update, for client data that isn't a typed message.
    ///
    /// # Arguments
    /// * `h` - the function to call.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn client_data<M>(self, h: impl Handler<T, M>) -> Self {
        let mut e = self.entry.borrow_mut();
        e.client_data = Some(thunk(h));
        hook_client_data(&mut e);
        drop(e);
        self
    }

    /// Adds a typed-message handler: fn(&mut self, &Msg).
    ///
    /// # Arguments
    /// * `h` - the handler.
    ///
    /// # Returns
    /// The builder, so calls can be chained.
    pub fn on<M, H: ClientHandler<T, M>>(self, h: H) -> Self {
        let info = wire::register::<H::Msg>();
        let run: MsgThunk = Rc::new(move |o: &mut dyn Any, r: &mut Reader, _: &Value| {
            let msg = <H::Msg as wire::Codec>::read(r);
            if !r.done() {
                return false;
            }
            if let Some(t) = o.downcast_mut::<T>() {
                h.run(t, &msg);
            }
            true
        });
        add_handler(&mut self.entry.borrow_mut(), false, info, run);
        self
    }
    /// Finishes the registration.
    pub fn register(self) {}
}

/// Checks mistakes no type check can see: two classes with one name, or a method
/// registered twice on a split class. Runs when the game first asks for the class.
fn validate_class(name: &str, entry: &ClassEntry, duplicate: bool) {
    if duplicate {
        class_error(&alloc::format!("atl: two Rust classes are registered as \"{}\"", name));
    }
    if !entry.split {
        return;
    }
    for (i, a) in entry.methods.iter().enumerate() {
        if entry.methods[i + 1..].iter().any(|b| b.name == a.name) {
            class_error(&alloc::format!(
                "atl: split class \"{}\" registers method \"{}\" twice (both halves, or a callback also added as a method)",
                name, a.name
            ));
        }
    }
}

// Typed message delivery

/// Finds the half's handler for an incoming message and runs it. Anything that doesn't
/// fit (malformed, unknown, built from another definition) is logged and dropped, so a
/// remote player's build can never trap this mod.
fn deliver(entry: &ClassEntry, class: usize, self_h: Handle, server: bool, mut packet: Packet, sender: &Value) {
    let half = if server { "server" } else { "client" };
    if packet.kind == PacketKind::Chunk {
        let Some(asm) = assembler(self_h, server) else { return };
        let mut whole = Vec::new();
        let result = asm.borrow_mut().add(sender, &packet.bytes, &mut whole);
        match result {
            AssembleResult::Pending => return,
            AssembleResult::Error => {
                log::error(&alloc::format!(
                    "{}: the {} half got a broken or out-of-order message part; dropped",
                    entry.name, half
                ));
                return;
            }
            AssembleResult::Complete => {
                packet.bytes = whole;
                packet.kind = PacketKind::Whole;
            }
        }
    }
    let objects = packet.objects.clone();
    let bytes = packet.bytes;
    let mut r = Reader::new(&bytes, objects.clone());
    let name = r.u32();
    let schema = r.u32();
    if packet.kind != PacketKind::Whole || !r.ok() {
        log::error(&alloc::format!("{}: the {} half got a malformed message; dropped", entry.name, half));
        return;
    }
    let handlers = if server { &entry.server_handlers } else { &entry.client_handlers };
    if let Some(h) = handlers.iter().find(|h| h.info.name == name) {
        if h.info.schema != schema {
            log::error(&alloc::format!(
                "{}: {} arrived with a different definition than this build's (is the sender on another version of the mod?); dropped",
                entry.name, h.info.display
            ));
            return;
        }
        let part = if server { Part::Server } else { Part::Client };
        let Some(obj) = instance_part(self_h, class, entry, part, true) else { return };
        let run = h.run.clone();
        let (class_name, display) = (entry.name, h.info.display);
        let sender = sender.clone();
        run_on(&obj, self_h, move |o| {
            let mut r = Reader::new(&bytes, objects);
            r.u32();
            r.u32();
            if !run(o, &mut r, &sender) {
                log::error(&alloc::format!("{}: a malformed {} reached the {} half; dropped", class_name, display, half));
            }
            Value::nil()
        });
        return;
    }
    match wire::find_type(name) {
        Some(t) => log::error(&alloc::format!(
            "{}: the {} half has no handler for {} (add .on() for it); dropped",
            entry.name, half, t.display
        )),
        None => log::error(&alloc::format!(
            "{}: the {} half got a message type this build doesn't know (is the sender on another version of the mod?); dropped",
            entry.name, half
        )),
    }
}

// Dispatch and the exports the loader calls

fn class_entry(class: usize) -> Option<Rc<RefCell<ClassEntry>>> {
    unsafe { CLASSES.get() }.get(class).cloned()
}

/// Runs method `method` (1-based) of class `class` for script instance `self_h`.
fn dispatch(class: usize, method: usize, self_h: Handle, args: &Value, create: bool) -> Value {
    let Some(entry_rc) = class_entry(class) else { sys::abort_str("atl: bad class id") };
    let entry = entry_rc.borrow();
    let Some(m) = entry.methods.get(method.wrapping_sub(1)) else { sys::abort_str("atl: bad method index") };
    if m.side != Side::Any && (m.side == Side::Server) != crate::sm::is_server() {
        let server = m.side == Side::Server;
        log::error(&alloc::format!(
            "{}.{} belongs to the {} half ({}) but was called on the {}; ignored",
            entry.name,
            m.name,
            if server { "server" } else { "client" },
            if server { entry.server_type } else { entry.client_type },
            if server { "client" } else { "server" }
        ));
        return Value::nil();
    }
    let redo = |args: &Value| {
        let args = args.clone();
        move || {
            dispatch(class, method, self_h, &args, false);
        }
    };
    match &m.kind {
        Kind::Call(part, t) => {
            let Some(obj) = instance_part(self_h, class, &entry, *part, create) else { return Value::nil() };
            if obj.try_borrow_mut().is_err() {
                callback::defer(redo(args));
                return Value::nil();
            }
            let t = t.clone();
            let args = args.clone();
            run_on(&obj, self_h, move |o| t(o, &args))
        }
        Kind::ClientDestroy => {
            let Some(obj) = instance_part(self_h, class, &entry, Part::Main, create) else { return Value::nil() };
            if obj.try_borrow_mut().is_err() {
                callback::defer(redo(args));
                return Value::nil();
            }
            if let Some(t) = entry.client_destroy.clone() {
                let args = args.clone();
                run_on(&obj, self_h, move |o| t(o, &args));
            }
            with_self(self_h, || release_owned_by(self_h, true));
            Value::nil()
        }
        Kind::SplitClientDestroy => {
            if let Some(t) = entry.client_destroy.clone() {
                if let Some(obj) = instance_part(self_h, class, &entry, Part::Client, create) {
                    if obj.try_borrow_mut().is_err() {
                        callback::defer(redo(args));
                        return Value::nil();
                    }
                    let args = args.clone();
                    run_on(&obj, self_h, move |o| t(o, &args));
                }
            }
            with_self(self_h, || release_owned_by(self_h, true));
            Value::nil()
        }
        Kind::Inbox(side) => {
            if instance_part(self_h, class, &entry, Part::Server, false).is_none()
                && instance_part(self_h, class, &entry, Part::Client, false).is_none()
                && !create
            {
                return Value::nil();
            }
            let server = *side == Side::Server;
            let part = if server { Part::Server } else { Part::Client };
            instance_part(self_h, class, &entry, part, true);
            let packet = wire::read_packet(&args.field(1));
            deliver(&entry, class, self_h, server, packet, &args.field(2));
            Value::nil()
        }
        Kind::ClientData => {
            let data = args.field(1);
            let packet = wire::read_packet(&data);
            if packet.kind != PacketKind::None {
                instance_part(self_h, class, &entry, Part::Client, create);
                deliver(&entry, class, self_h, false, packet, &Value::nil());
            } else if let Some(t) = entry.client_data.clone() {
                if let Some(obj) = instance_part(self_h, class, &entry, Part::Client, create) {
                    let args = args.clone();
                    run_on(&obj, self_h, move |o| t(o, &args));
                }
            }
            Value::nil()
        }
    }
}

extern "C" {
    /// Runs static constructors; generated by the linker.
    fn __wasm_call_ctors();
}

static INITIALIZED: Global<bool> = Global::new(false);

/// Module initializer the loader calls once before anything else: runs the class registrations.
#[no_mangle]
pub extern "C" fn _initialize() {
    let done = unsafe { INITIALIZED.get() };
    if *done {
        return;
    }
    *done = true;
    #[cfg(target_arch = "wasm32")]
    unsafe {
        __wasm_call_ctors()
    };
}

/// Describes class `name` to the loader: its id and the methods the game-side class
/// gets. Returns nil if no such class is registered.
#[no_mangle]

/// Called by the loader: describes a registered class, its id and the methods the game-side class
/// gets. Not for mod code.
///
/// # Arguments
/// * `name_h` - the class name, as a handle.
///
/// # Returns
/// A table with the id and methods, or nil if no such class is registered.
pub extern "C" fn atl_class_describe(name_h: Handle) -> Handle {
    let _entry = enter();
    let name = Value::borrow(name_h).to_lua_string();
    let classes = unsafe { CLASSES.get() }.clone();
    let mut found: Option<usize> = None;
    for (i, e) in classes.iter().enumerate() {
        if e.borrow().name != name {
            continue;
        }
        if let Some(f) = found {
            validate_class(&name, &classes[f].borrow(), true);
        }
        found = Some(i);
    }
    let Some(found) = found else { return 0 };
    let entry = classes[found].borrow();
    validate_class(&name, &entry, false);
    let methods = Value::table();
    for m in &entry.methods {
        methods.append(m.name);
    }
    let desc = Value::table();
    desc.set("id", &(found as i32)).set("methods", &methods);
    desc.release()
}

/// Calls method `method` (1-based) of class `class_id` for script instance `self_h`,
/// creating the Rust object on first use.
#[no_mangle]

/// Called by the loader: runs one method of a class for a script instance, creating the Rust object
/// on first use. Not for mod code.
///
/// # Arguments
/// * `class_id` - the class's id.
/// * `method` - the method's 1-based index.
/// * `self_h` - the script instance.
/// * `args` - the call's arguments, as a handle.
///
/// # Returns
/// The method's result, as a handle.
pub extern "C" fn atl_class_call(class_id: i32, method: i32, self_h: Handle, args: Handle) -> Handle {
    let _entry = enter();
    if class_id < 0 || method < 1 || self_h < 0 {
        sys::abort_str("atl: bad class call");
    }
    dispatch(class_id as usize, method as usize, self_h, &Value::borrow(args), true).release()
}

/// Destroys the Rust objects of a script instance once both its sides are gone.
#[no_mangle]

/// Called by the loader: destroys the Rust objects of a script instance once both its sides are
/// gone. Not for mod code.
///
/// # Arguments
/// * `self_h` - the script instance.
pub extern "C" fn atl_class_release(self_h: Handle) {
    let _entry = enter();
    let list = unsafe { INSTANCES.get() };
    if self_h < 0 || self_h as usize >= list.len() {
        return;
    }
    with_self(self_h, || release_owned_by(self_h, false));
    let inst = unsafe { INSTANCES.get() }[self_h as usize].take();
    if let Some(inst) = inst {
        let terrain = unsafe { CURRENT_TERRAIN.get() };
        if let (Some((cur, _)), Some((_, main))) = (terrain.as_ref(), inst.main.as_ref()) {
            if Rc::ptr_eq(cur, main) {
                *terrain = None;
            }
        }
        drop(inst);
    }
}

/// Terrain fast path: plain numbers in and out, no handle table.
#[no_mangle]

/// Called by the loader: the terrain height fast path, with plain numbers instead of handles. Not for
/// mod code.
///
/// # Arguments
/// * `x` - the x coordinate, in world space.
/// * `y` - the y coordinate, in world space.
/// * `lod` - the level of detail asked for.
///
/// # Returns
/// The height from the terrain script's get_height_at().
pub extern "C" fn atl_terrain_height(x: f64, y: f64, lod: i32) -> f64 {
    let Some((obj, fast)) = unsafe { CURRENT_TERRAIN.get() }.clone() else { return 0.0 };
    let Ok(mut b) = obj.try_borrow_mut() else { return 0.0 };
    (fast.height)(&mut **b, x, y, lod)
}
#[no_mangle]

/// Called by the loader: the clutter index fast path, with plain numbers instead of handles. Not for
/// mod code.
///
/// # Arguments
/// * `x` - the x coordinate, in world space.
/// * `y` - the y coordinate, in world space.
///
/// # Returns
/// The clutter index from the terrain script's get_clutter_idx_at(), or -1.
pub extern "C" fn atl_terrain_clutter(x: f64, y: f64) -> i32 {
    let Some((obj, fast)) = unsafe { CURRENT_TERRAIN.get() }.clone() else { return -1 };
    let Ok(mut b) = obj.try_borrow_mut() else { return -1 };
    (fast.clutter)(&mut **b, x, y)
}

// Mod-wide lifecycle

/// Code that runs for the whole mod, without anything placed: implement it on a type and register it
/// with export_mod!(MyMod). The loader calls each callback once per tick, however many players there are.
pub trait Mod: Default + 'static {
    /// Called once on the server when the mod starts.
    fn server_on_create(&mut self) {}

    /// Called on the server every physics tick, 40 times a second.
    ///
    /// # Arguments
    /// * `dt` - the time since the last tick, in seconds.
    fn server_on_fixed_update(&mut self, dt: f64) {
        let _ = dt;
    }

    /// Called on the server when the mod shuts down.
    fn server_on_destroy(&mut self) {}

    /// Called once on each client when the mod starts.
    fn client_on_create(&mut self) {}

    /// Called on each client every physics tick.
    ///
    /// # Arguments
    /// * `dt` - the time since the last tick, in seconds.
    fn client_on_fixed_update(&mut self, dt: f64) {
        let _ = dt;
    }

    /// Called on each client every rendered frame.
    ///
    /// # Arguments
    /// * `dt` - the time since the last frame, in seconds.
    fn client_on_update(&mut self, dt: f64) {
        let _ = dt;
    }

    /// Called on each client when the mod shuts down.
    fn client_on_destroy(&mut self) {}
}

/// Holds the export_mod! instance, created on first use.
pub struct ModCell<T>(Global<Option<Rc<RefCell<T>>>>);
impl<T: Mod> ModCell<T> {
    /// Creates the empty cell. export_mod! makes one for you.
    ///
    /// # Returns
    /// The cell.
    pub const fn new() -> Self {
        ModCell(Global::new(None))
    }

    /// Runs a closure on the mod object, creating it on first use. If the mod object is already
    /// running, the closure runs once its current callback returns.
    ///
    /// # Arguments
    /// * `f` - the closure; it gets the mod object.
    pub fn with(&'static self, f: impl FnOnce(&mut T) + 'static) {
        let _entry = enter();
        let cell = unsafe { self.0.get() }.get_or_insert_with(|| Rc::new(RefCell::new(T::default()))).clone();
        let busy = cell.try_borrow_mut().is_err();
        if busy {
            callback::defer(move || {
                if let Ok(mut m) = cell.try_borrow_mut() {
                    with_self(0, || f(&mut m));
                }
            });
        } else {
            let mut m = cell.borrow_mut();
            with_self(0, || f(&mut m));
        }
    }
}
impl<T: Mod> Default for ModCell<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Exports T (a Mod) as the mod-wide lifecycle.
#[macro_export]
macro_rules! export_mod {
    ($t:ty) => {
        const _: () = {
            static ATL_MOD: $crate::script::ModCell<$t> = $crate::script::ModCell::new();
            #[export_name = "server_onCreate"]
            extern "C" fn atl_mod_server_on_create() {
                ATL_MOD.with(|m| $crate::script::Mod::server_on_create(m))
            }
            #[export_name = "server_onFixedUpdate"]
            extern "C" fn atl_mod_server_on_fixed_update(dt: f64) {
                ATL_MOD.with(move |m| $crate::script::Mod::server_on_fixed_update(m, dt))
            }
            #[export_name = "server_onDestroy"]
            extern "C" fn atl_mod_server_on_destroy() {
                ATL_MOD.with(|m| $crate::script::Mod::server_on_destroy(m))
            }
            #[export_name = "client_onCreate"]
            extern "C" fn atl_mod_client_on_create() {
                ATL_MOD.with(|m| $crate::script::Mod::client_on_create(m))
            }
            #[export_name = "client_onFixedUpdate"]
            extern "C" fn atl_mod_client_on_fixed_update(dt: f64) {
                ATL_MOD.with(move |m| $crate::script::Mod::client_on_fixed_update(m, dt))
            }
            #[export_name = "client_onUpdate"]
            extern "C" fn atl_mod_client_on_update(dt: f64) {
                ATL_MOD.with(move |m| $crate::script::Mod::client_on_update(m, dt))
            }
            #[export_name = "client_onDestroy"]
            extern "C" fn atl_mod_client_on_destroy() {
                ATL_MOD.with(|m| $crate::script::Mod::client_on_destroy(m))
            }
        };
    };
}

// The script class traits

/// The accessors and callbacks every script class trait shares.
macro_rules! script_class {
    ($(#[$m:meta])* $name:ident { $($body:tt)* }) => {
        $(#[$m])*
        #[allow(unused_variables)]
        pub trait $name: Default + 'static {
            /// The Lua script instance, `self` in a Lua script.
            ///
            /// # Returns
            /// The instance.
            fn this(&self) -> Value {
                this()
            }

            /// `self.network`, for calling methods between the server and client sides of this script.
            ///
            /// # Returns
            /// The network.
            fn network(&self) -> Network {
                this().get("network")
            }

            /// `self.data`: the data in the class's JSON definition, such as a part's "data" block.
            ///
            /// # Returns
            /// The data table, or nil.
            fn data(&self) -> Value {
                this().field("data")
            }

            /// [server] `self.storage`: data kept with the object and loaded again next time it loads.
            ///
            /// # Returns
            /// The storage.
            fn storage(&self) -> Storage {
                this().get("storage")
            }

            /// Calls the Lua base class's version of a method, when the class extends a Lua class (the `base`
            /// argument of scriptClass). Does nothing if the base has no such method.
            ///
            /// # Arguments
            /// * `method` - the method's name.
            /// * `args` - the arguments to pass.
            ///
            /// # Returns
            /// The base method's first result converted to R, or nil converted to R if there is none.
            fn call_base<R: FromLua>(&self, method: &str, args: impl Args) -> R {
                call_base(method, args)
            }

            /// Called once on the server when the object is created or loaded.
            fn server_on_create(&mut self) {}

            /// Called once on each client when the object is created or loaded there.
            fn client_on_create(&mut self) {}

            /// Called on the server when the object is destroyed or unloaded.
            fn server_on_destroy(&mut self) {}

            /// Called on each client when the object is destroyed or unloaded there.
            fn client_on_destroy(&mut self) {}

            /// Called on the server after the script is reloaded, in dev mode.
            fn server_on_refresh(&mut self) {}

            /// Called on each client after the script is reloaded, in dev mode.
            fn client_on_refresh(&mut self) {}

            /// Called on the server every physics tick, 40 times a second.
            ///
            /// # Arguments
            /// * `dt` - the time since the last tick, in seconds.
            fn server_on_fixed_update(&mut self, dt: f64) {}

            /// Called on each client every physics tick, 40 times a second.
            ///
            /// # Arguments
            /// * `dt` - the time since the last tick, in seconds.
            fn client_on_fixed_update(&mut self, dt: f64) {}

            /// Called on each client every rendered frame. Use it for visuals; use client_on_fixed_update()
            /// for logic.
            ///
            /// # Arguments
            /// * `dt` - the time since the last frame, in seconds.
            fn client_on_update(&mut self, dt: f64) {}

            /// Called on clients with the data the server set with Network::set_client_data(), and on joining.
            ///
            /// # Arguments
            /// * `data` - the value the server set: any Lua value, such as a table, number or string.
            /// * `channel` - the channel it was set on, 1 or 2.
            fn client_on_client_data_update(&mut self, data: Value, channel: i32) {}

            /// Called on the server when the object receives a network update.
            fn server_on_receive_update(&mut self) {}

            /// Called on the client when the local player moves to another world.
            ///
            /// # Arguments
            /// * `world` - the world the player moved to.
            fn client_on_local_player_changed_world(&mut self, world: World) {}

            $($body)*
        }
    };
}

script_class! {
    /// A part or block script (scriptClass for a shape).
    ShapeClass {
        /// The shape this script runs on.
        ///
        /// # Returns
        /// The shape.
        fn shape(&self) -> Shape {
            this().get("shape")
        }

        /// The shape's interactable: its connections, power and active state.
        ///
        /// # Returns
        /// The interactable.
        fn interactable(&self) -> Interactable {
            this().get("interactable")
        }

        /// Called on the client when a player presses or releases the interact key (E) while looking at the
        /// part. Defining it makes the part interactable.
        ///
        /// # Arguments
        /// * `character` - the character of the player who interacted.
        /// * `pressed` - true on press, false on release.
        fn client_on_interact(&mut self, character: Character, pressed: bool) {}

        /// Called on the client to ask whether the player may interact with the part right now. Also the
        /// place to set the interaction text with gui::interaction().
        ///
        /// # Arguments
        /// * `character` - the player's character.
        ///
        /// # Returns
        /// True to allow interacting.
        fn client_can_interact(&mut self, character: Character) -> bool {
            true
        }

        /// Called on the client when a player presses or releases the tinker key (U) on the part.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        /// * `pressed` - true on press, false on release.
        fn client_on_tinker(&mut self, character: Character, pressed: bool) {}

        /// Called on the client to ask whether the player may tinker with the part right now.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        ///
        /// # Returns
        /// True to allow tinkering.
        fn client_can_tinker(&mut self, character: Character) -> bool {
            false
        }

        /// Called on the client for movement and other input while a player is seated in the part.
        ///
        /// # Arguments
        /// * `action` - the input action, from sm.interactable.actions.
        /// * `pressed` - true on press, false on release.
        fn client_on_action(&mut self, action: i32, pressed: bool) {}

        /// Called on the server to ask whether the part may be removed right now.
        ///
        /// # Returns
        /// True to allow removing it.
        fn server_can_erase(&mut self) -> bool {
            true
        }

        /// Called on the client to ask whether the player may remove the part right now.
        ///
        /// # Returns
        /// True to allow removing it.
        fn client_can_erase(&mut self) -> bool {
            true
        }

        /// Called on the client to ask whether the player may pick the part up and carry it.
        ///
        /// # Returns
        /// True to allow carrying it.
        fn client_can_carry(&mut self) -> bool {
            false
        }

        /// Called on the server when the part unloads because its cell unloads.
        fn server_on_unload(&mut self) {}

        /// Called on the server when a player hits the part with a sledgehammer.
        fn server_on_sledgehammer(&mut self) {}

        /// Called on the server when a projectile hits the part.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the projectile type, its damage, shooter and so on.
        fn server_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on clients when a projectile hits the part.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the projectile type, its damage, shooter and so on.
        fn client_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on the server when a melee attack hits the part.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn server_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on clients when a melee attack hits the part.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn client_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on the server when an explosion hits the part.
        ///
        /// # Arguments
        /// * `center` - where the explosion was.
        /// * `destruction_level` - how destructive it was.
        /// * `damage` - how much damage it dealt.
        fn server_on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

        /// Called on the server when the part collides with something.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, and how hard.
        fn server_on_collision(&mut self, hit: CollisionHit) {}

        /// Called on clients when the part collides with something.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, and how hard.
        fn client_on_collision(&mut self, hit: CollisionHit) {}

        /// Called on the client when a player interacts with the part through one of its child joints, such
        /// as a bearing on it.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        /// * `pressed` - always true.
        /// * `joint` - the joint interacted through.
        fn client_on_interact_through_joint(&mut self, character: Character, pressed: bool, joint: Joint) {}

        /// Called on the client to ask whether the player may interact through a child joint.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        /// * `joint` - the child joint, such as a bearing, the player is looking at.
        ///
        /// # Returns
        /// True to allow it.
        fn client_can_interact_through_joint(&mut self, character: Character, joint: Joint) -> bool {
            true
        }

        /// Called on the client to ask how many more parents of a connection type the part may have. Only
        /// called when the class's maxParentCount field is 1 or more.
        ///
        /// # Arguments
        /// * `flags` - the connection type.
        ///
        /// # Returns
        /// How many more are allowed; 0 allows none.
        fn client_get_available_parent_connection_count(&mut self, flags: Connection) -> i32 {
            1
        }

        /// Called on the client to ask how many more children of a connection type the part may have. Only
        /// called when the class's maxChildCount field is 1 or more.
        ///
        /// # Arguments
        /// * `flags` - the connection type.
        ///
        /// # Returns
        /// How many more are allowed; 0 allows none.
        fn client_get_available_child_connection_count(&mut self, flags: Connection) -> i32 {
            1
        }

        /// Called on the client when a joint attached to the part is removed.
        ///
        /// # Arguments
        /// * `joint` - the joint that was removed. It may already be gone from the world.
        fn client_on_child_joint_removed(&mut self, joint: Joint) {}

        /// Called on the server when the part moves to another world, through a portal.
        fn server_on_world_changed(&mut self) {}
    }
}

script_class! {
    /// A tool script.
    ToolClass {
        /// The tool this script runs on.
        ///
        /// # Returns
        /// The tool.
        fn tool(&self) -> Tool {
            this().get("tool")
        }

        /// The player holding the tool.
        ///
        /// # Returns
        /// The player.
        fn owner(&self) -> Player {
            self.tool().owner()
        }

        /// Whether this client is the one whose player owns the tool.
        ///
        /// # Returns
        /// True on the owner's client.
        fn is_local(&self) -> bool {
            self.tool().is_local()
        }

        /// Whether the tool is in the player's hands.
        ///
        /// # Returns
        /// True while it's equipped.
        fn is_equipped(&self) -> bool {
            self.tool().is_equipped()
        }

        /// Called on clients when the player equips the tool.
        ///
        /// # Arguments
        /// * `animate` - true if the equip animation should play.
        fn client_on_equip(&mut self, animate: bool) {}

        /// Called on clients when the player puts the tool away.
        ///
        /// # Arguments
        /// * `animate` - true if the unequip animation should play.
        fn client_on_unequip(&mut self, animate: bool) {}

        /// Called on the owner's client every frame while the tool is equipped, with the state of the
        /// primary and secondary inputs.
        ///
        /// # Arguments
        /// * `primary_state` - the primary input (left click), from sm.tool.interactState.
        /// * `secondary_state` - the secondary input (right click), from sm.tool.interactState.
        ///
        /// # Returns
        /// Which inputs to stop from also doing the game's default action.
        fn client_on_equipped_update(&mut self, primary_state: i32, secondary_state: i32) -> InputBlock {
            InputBlock::default()
        }

        /// Called on the owner's client when the player presses the toggle key (Q).
        ///
        /// # Returns
        /// True to consume the key.
        fn client_on_toggle(&mut self) -> bool {
            false
        }

        /// Called on the owner's client when the player presses the reload key (R).
        ///
        /// # Returns
        /// True to consume the key.
        fn client_on_reload(&mut self) -> bool {
            false
        }

        /// Called on the client to ask whether the player may equip the tool right now.
        ///
        /// # Returns
        /// True to allow equipping it.
        fn client_can_equip(&mut self) -> bool {
            true
        }
    }
}

script_class! {
    /// A character script (scriptClass for a character type).
    CharacterClass {
        /// The character this script runs on.
        ///
        /// # Returns
        /// The character.
        fn character(&self) -> Character {
            this().get("character")
        }

        /// Called on clients when the character's model has loaded, so effects and animations can start.
        fn client_on_graphics_loaded(&mut self) {}

        /// Called on clients when the character's model unloads.
        fn client_on_graphics_unloaded(&mut self) {}

        /// Called on the client when a player presses or releases the interact key on the character.
        ///
        /// # Arguments
        /// * `character` - the interacting player's character.
        /// * `pressed` - true on press, false on release.
        fn client_on_interact(&mut self, character: Character, pressed: bool) {}

        /// Called on the client to ask whether the player may interact with the character right now.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        ///
        /// # Returns
        /// True to allow interacting.
        fn client_can_interact(&mut self, character: Character) -> bool {
            true
        }

        /// Called on clients for events in the character's animations, such as a footstep.
        ///
        /// # Arguments
        /// * `event` - the event's name.
        fn client_on_event(&mut self, event: String) {}

        /// Called on clients when a projectile hits the character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the shooter and so on.
        fn client_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on clients when a melee attack hits the character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn client_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on clients when the character collides with something.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, and how hard.
        fn client_on_collision(&mut self, hit: CollisionHit) {}
    }
}

script_class! {
    /// A harvestable script (trees, rocks, crops...).
    HarvestableClass {
        /// The harvestable this script runs on.
        ///
        /// # Returns
        /// The harvestable.
        fn harvestable(&self) -> Harvestable {
            this().get("harvestable")
        }

        /// Called on the server when the harvestable unloads because its cell unloads.
        fn server_on_unload(&mut self) {}

        /// Called on the client when a player presses or releases the interact key on the harvestable.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        /// * `pressed` - true on press, false on release.
        fn client_on_interact(&mut self, character: Character, pressed: bool) {}

        /// Called on the client to ask whether the player may interact with the harvestable right now.
        ///
        /// # Arguments
        /// * `character` - the player's character.
        ///
        /// # Returns
        /// True to allow interacting.
        fn client_can_interact(&mut self, character: Character) -> bool {
            true
        }

        /// Called on the client for input actions.
        ///
        /// # Arguments
        /// * `action` - the input action.
        /// * `pressed` - true on press, false on release.
        fn client_on_action(&mut self, action: i32, pressed: bool) {}

        /// Called on the server to ask whether the harvestable may be removed right now.
        ///
        /// # Returns
        /// True to allow removing it.
        fn server_can_erase(&mut self) -> bool {
            true
        }

        /// Called on the client to ask whether the player may remove the harvestable right now.
        ///
        /// # Returns
        /// True to allow removing it.
        fn client_can_erase(&mut self) -> bool {
            true
        }

        /// Called on the server when a player removes the harvestable, for example by picking it.
        ///
        /// # Arguments
        /// * `player` - the player who removed it, if a player did.
        fn server_on_removed(&mut self, player: Player) {}

        /// Called on the server when the harvestable catches fire.
        fn server_on_ignite(&mut self) {}

        /// Called on the server when the harvestable starts floating in water.
        fn server_on_floating(&mut self) {}

        /// Called on the server when a projectile hits the harvestable.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the shooter and so on.
        fn server_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on clients when a projectile hits the harvestable.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the shooter and so on.
        fn client_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on the server when a melee attack hits the harvestable, such as an axe on a tree.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn server_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on clients when a melee attack hits the harvestable.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn client_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on the server when an explosion hits the harvestable.
        ///
        /// # Arguments
        /// * `center` - where the explosion was.
        /// * `destruction_level` - how destructive it was.
        /// * `damage` - how much damage it dealt.
        fn server_on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

        /// Called on the server when something collides with the harvestable.
        ///
        /// # Arguments
        /// * `hit` - what hit it, where, and how hard.
        fn server_on_collision(&mut self, hit: CollisionHit) {}

        /// Called on clients when something collides with the harvestable.
        ///
        /// # Arguments
        /// * `hit` - what hit it, where, and how hard.
        fn client_on_collision(&mut self, hit: CollisionHit) {}
    }
}

script_class! {
    /// A unit script: the AI that controls a creature, server only.
    UnitClass {
        /// The unit this script runs on.
        ///
        /// # Returns
        /// The unit.
        fn unit(&self) -> Unit {
            this().get("unit")
        }

        /// Called on the server for each AI update, where the unit decides what to do.
        ///
        /// # Arguments
        /// * `dt` - the time since the last update, in seconds.
        fn server_on_unit_update(&mut self, dt: f64) {}

        /// Called on the server when a projectile hits the unit's character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the shooter and so on.
        fn server_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on the server when a melee attack hits the unit's character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn server_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on the server when an explosion hits the unit's character.
        ///
        /// # Arguments
        /// * `center` - where the explosion was.
        /// * `destruction_level` - how destructive it was.
        /// * `damage` - how much damage it dealt.
        fn server_on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

        /// Called on the server when the unit's character collides with something.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, and how hard.
        fn server_on_collision(&mut self, hit: CollisionHit) {}

        /// Called on the server when the unit's character is crushed between objects.
        fn server_on_collision_crush(&mut self) {}

        /// Called on the server when the unit's character is painted.
        ///
        /// # Arguments
        /// * `color` - the new color.
        fn server_on_character_changed_color(&mut self, color: Color) {}
    }
}

script_class! {
    /// A player script (the game's player class).
    PlayerClass {
        /// The player this script runs on.
        ///
        /// # Returns
        /// The player.
        fn player(&self) -> Player {
            this().get("player")
        }

        /// Called on the client when the player presses or releases the interact key on a character.
        ///
        /// # Arguments
        /// * `character` - the character interacted with.
        /// * `pressed` - true on press, false on release.
        fn client_on_interact(&mut self, character: Character, pressed: bool) {}

        /// Called on the client when the player presses the cancel key (Escape).
        fn client_on_cancel(&mut self) {}

        /// Called on the client when the player presses the key to skip a dialog.
        fn client_on_skip_dialog(&mut self) {}

        /// Called on the client when the player presses the reload key (R).
        fn client_on_reload(&mut self) {}

        /// Called on the server when a projectile hits the player's character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the shooter and so on.
        fn server_on_projectile(&mut self, hit: ProjectileHit) {}

        /// Called on the server when a melee attack hits the player's character.
        ///
        /// # Arguments
        /// * `hit` - where it hit, the damage, the attacker and so on.
        fn server_on_melee(&mut self, hit: MeleeHit) {}

        /// Called on the server when an explosion hits the player's character.
        ///
        /// # Arguments
        /// * `center` - where the explosion was.
        /// * `destruction_level` - how destructive it was.
        /// * `damage` - how much damage it dealt.
        fn server_on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

        /// Called on the server when the player's character collides with something.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, and how hard.
        fn server_on_collision(&mut self, hit: CollisionHit) {}

        /// Called on the server when the player's character is crushed between objects.
        fn server_on_collision_crush(&mut self) {}

        /// Called on the server when the player removes a shape, with what it gave back.
        ///
        /// # Arguments
        /// * `items` - the items the player received.
        fn server_on_shape_removed(&mut self, items: Value) {}

        /// Called on the server when the player's inventory changes.
        ///
        /// # Arguments
        /// * `inventory` - the player's inventory, after the change.
        /// * `changes` - what changed: item uuids and how many were added or removed.
        fn server_on_inventory_changes(&mut self, inventory: Container, changes: Value) {}
    }
}

script_class! {
    /// A world script.
    WorldClass {
        /// The world this script runs on.
        ///
        /// # Returns
        /// The world.
        fn world(&self) -> World {
            this().get("world")
        }

        /// Called on the server when the world unloads.
        fn server_on_unload(&mut self) {}

        /// Called on the server once, when the world's terrain is first generated.
        fn server_on_terrain_created(&mut self) {}

        /// Called on the server when the world's terrain has loaded.
        fn server_on_terrain_loaded(&mut self) {}

        /// Called on clients when the world's terrain is first generated.
        fn client_on_terrain_created(&mut self) {}

        /// Called on clients when the world's terrain has loaded.
        fn client_on_terrain_loaded(&mut self) {}

        /// Called on the server the first time a cell loads, so the script can place things in it.
        ///
        /// # Arguments
        /// * `x` - the cell's x coordinate.
        /// * `y` - the cell's y coordinate.
        fn server_on_cell_created(&mut self, x: i32, y: i32) {}

        /// Called on the server each later time a cell loads.
        ///
        /// # Arguments
        /// * `x` - the cell's x coordinate.
        /// * `y` - the cell's y coordinate.
        fn server_on_cell_loaded(&mut self, x: i32, y: i32) {}

        /// Called on the server when a cell unloads.
        ///
        /// # Arguments
        /// * `x` - the cell's x coordinate.
        /// * `y` - the cell's y coordinate.
        fn server_on_cell_unloaded(&mut self, x: i32, y: i32) {}

        /// Called on clients when a cell loads.
        ///
        /// # Arguments
        /// * `x` - the cell's x coordinate.
        /// * `y` - the cell's y coordinate.
        fn client_on_cell_loaded(&mut self, x: i32, y: i32) {}

        /// Called on clients when a cell unloads.
        ///
        /// # Arguments
        /// * `x` - the cell's x coordinate.
        /// * `y` - the cell's y coordinate.
        fn client_on_cell_unloaded(&mut self, x: i32, y: i32) {}

        /// Called on the server when a part with an interactable is placed in the world.
        ///
        /// # Arguments
        /// * `interactable` - the interactable.
        fn server_on_interactable_created(&mut self, interactable: Interactable) {}

        /// Called on the server when a part with an interactable is removed from the world.
        ///
        /// # Arguments
        /// * `interactable` - the interactable.
        fn server_on_interactable_destroyed(&mut self, interactable: Interactable) {}

        /// Called on the server when a projectile hits anything in the world.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, the projectile type and so on.
        fn server_on_projectile(&mut self, hit: WorldProjectileHit) {}

        /// Called on clients when a projectile hits anything in the world.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, the projectile type and so on.
        fn client_on_projectile(&mut self, hit: WorldProjectileHit) {}

        /// Called on the server when anything fires a projectile in the world.
        ///
        /// # Arguments
        /// * `position` - where it was fired from.
        /// * `velocity` - its direction and speed.
        /// * `projectile` - the projectile's name.
        /// * `shooter` - who fired it.
        /// * `uuid` - the projectile type's uuid.
        fn server_on_projectile_fire(&mut self, position: Vec3, velocity: Vec3, projectile: String, shooter: Target, uuid: Uuid) {}

        /// Called on the server when a melee attack hits anything in the world.
        ///
        /// # Arguments
        /// * `hit` - what it hit, where, the attacker and so on.
        fn server_on_melee(&mut self, hit: WorldMeleeHit) {}

        /// Called on the server when an explosion happens anywhere in the world.
        ///
        /// # Arguments
        /// * `center` - where it was.
        /// * `destruction_level` - how destructive it was.
        /// * `damage` - how much damage it dealt.
        fn server_on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

        /// Called on the server for collisions anywhere in the world.
        ///
        /// # Arguments
        /// * `hit` - the two objects, where, and how hard.
        fn server_on_collision(&mut self, hit: WorldCollision) {}

        /// Called on clients for collisions anywhere in the world.
        ///
        /// # Arguments
        /// * `hit` - the two objects, where, and how hard.
        fn client_on_collision(&mut self, hit: WorldCollision) {}

        /// Called on the server when a player or creation removes voxel terrain, such as by digging.
        ///
        /// # Arguments
        /// * `density_loss` - how much density each material lost.
        /// * `positions` - where the terrain was removed.
        fn server_on_voxel_destruction(&mut self, density_loss: Value, positions: Value) {}

        /// Called on the server when voxel terrain is added.
        ///
        /// # Arguments
        /// * `density_gain` - how much density each material gained.
        /// * `positions` - where the terrain was added.
        fn server_on_voxel_construction(&mut self, density_gain: Value, positions: Value) {}

        /// Called on the server when mining should spawn loot (see World::set_mining_config()).
        ///
        /// # Arguments
        /// * `spawns` - where to spawn loot, and which loot.
        fn server_on_mining(&mut self, spawns: Vec<MineSpawn>) {}
    }
}

script_class! {
    /// A scriptable object script: a script with no body in the world.
    ScriptableObjectClass {
        /// The scriptable object this script runs on.
        ///
        /// # Returns
        /// The object.
        fn scriptable_object(&self) -> ScriptableObject {
            this().get("scriptableObject")
        }

        /// The values the object was created with.
        ///
        /// # Returns
        /// The params table, or nil.
        fn params(&self) -> Value {
            this().field("params")
        }

        /// Called on the server when the object unloads.
        fn server_on_unload(&mut self) {}
    }
}

script_class! {
    /// A scriptable object that exists on one client only (client_scriptable_objects::create).
    ClientScriptableObjectClass {
        /// The scriptable object this script runs on.
        ///
        /// # Returns
        /// The object.
        fn scriptable_object(&self) -> ClientScriptableObject {
            this().get("scriptableObject")
        }

        /// The values the object was created with.
        ///
        /// # Returns
        /// The params table, or nil.
        fn params(&self) -> Value {
            this().field("params")
        }
    }
}

script_class! {
    /// A terrain generation script. The world class's `terrainScript` file runs one per
    /// generator thread, each in its own Lua state. Implement what your terrain provides;
    /// the engine calls Init, then Load (or Create when Load returns false), then
    /// PrepareCell before each cell's Get* queries. The Lua side is
    /// sm.allthelanguages.terrainScript.
    TerrainScript {
        /// Called first on each generator thread.
        ///
        /// # Arguments
        /// * `world` - the world.
        /// * `generator_index` - which generator thread this is.
        fn init(&mut self, world: World, generator_index: i32) {}

        /// Loads terrain data saved earlier, usually with terrain_data::exists() and terrain_data::load().
        ///
        /// # Returns
        /// True if data was loaded; false makes the game call create() instead.
        fn load(&mut self) -> bool {
            false
        }

        /// Generates terrain data for a new world. Save what you need with terrain_data::save().
        ///
        /// # Arguments
        /// * `x_min` - the lowest cell x coordinate.
        /// * `x_max` - the highest cell x coordinate.
        /// * `y_min` - the lowest cell y coordinate.
        /// * `y_max` - the highest cell y coordinate.
        /// * `seed` - the world's random seed.
        /// * `data` - the values the world was created with.
        fn create(&mut self, x_min: i32, x_max: i32, y_min: i32, y_max: i32, seed: i32, data: Value) {}

        /// Called before the game asks for a cell's contents, to load whatever the cell needs.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        /// * `load_flags` - which contents are wanted, as bits: creations, surface, assets, nodes,
        ///   harvestables, kinematics.
        fn prepare_cell(&mut self, cell_x: i32, cell_y: i32, load_flags: i32) {}

        /// Gives the file path of a tile, by its uuid.
        ///
        /// # Arguments
        /// * `tile` - the tile's uuid.
        ///
        /// # Returns
        /// The tile file's path.
        fn get_tile_path(&mut self, tile: Uuid) -> String {
            String::new()
        }

        /// Gives the terrain height at a point. Called for every vertex, so keep it fast.
        ///
        /// # Arguments
        /// * `x` - the x coordinate, in world space.
        /// * `y` - the y coordinate, in world space.
        /// * `lod` - the level of detail asked for.
        ///
        /// # Returns
        /// The height, in meters.
        fn get_height_at(&mut self, x: f64, y: f64, lod: i32) -> f64 {
            0.0
        }

        /// Gives the terrain color at a point.
        ///
        /// # Arguments
        /// * `x` - the x coordinate, in world space.
        /// * `y` - the y coordinate, in world space.
        /// * `lod` - the level of detail asked for.
        ///
        /// # Returns
        /// The color.
        fn get_color_at(&mut self, x: f64, y: f64, lod: i32) -> TerrainColor {
            TerrainColor::default()
        }

        /// Gives how much of each of the 8 ground materials is at a point.
        ///
        /// # Arguments
        /// * `x` - the x coordinate, in world space.
        /// * `y` - the y coordinate, in world space.
        /// * `lod` - the level of detail asked for.
        ///
        /// # Returns
        /// The 8 material weights.
        fn get_material_at(&mut self, x: f64, y: f64, lod: i32) -> MaterialWeights {
            MaterialWeights::default()
        }

        /// Gives which clutter (grass, small plants) grows at a point.
        ///
        /// # Arguments
        /// * `x` - the x coordinate, in world space.
        /// * `y` - the y coordinate, in world space.
        ///
        /// # Returns
        /// The clutter index, or -1 for none.
        fn get_clutter_idx_at(&mut self, x: f64, y: f64) -> i32 {
            -1
        }

        /// Gives the material used for footstep and impact sounds at a point.
        ///
        /// # Arguments
        /// * `x` - the x coordinate, in world space.
        /// * `y` - the y coordinate, in world space.
        ///
        /// # Returns
        /// The material's name.
        fn get_effect_material_at(&mut self, x: f64, y: f64) -> String {
            String::new()
        }

        /// Gives the assets (static meshes) in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        /// * `lod` - the size class asked for.
        ///
        /// # Returns
        /// A list of asset tables, like terrain_tile::assets_for_cell() returns.
        fn get_assets_for_cell(&mut self, cell_x: i32, cell_y: i32, lod: i32) -> Value {
            Value::nil()
        }

        /// Gives the nodes (named points for scripts) in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        ///
        /// # Returns
        /// A list of node tables.
        fn get_nodes_for_cell(&mut self, cell_x: i32, cell_y: i32) -> Value {
            Value::nil()
        }

        /// Gives the creations (blueprints) in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        ///
        /// # Returns
        /// A list of creation tables.
        fn get_creations_for_cell(&mut self, cell_x: i32, cell_y: i32) -> Value {
            Value::nil()
        }

        /// Gives the harvestables in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        /// * `lod` - the size class asked for.
        ///
        /// # Returns
        /// A list of harvestable tables.
        fn get_harvestables_for_cell(&mut self, cell_x: i32, cell_y: i32, lod: i32) -> Value {
            Value::nil()
        }

        /// Gives the kinematics (moving scenery) in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        /// * `lod` - the size class asked for.
        ///
        /// # Returns
        /// A list of kinematic tables.
        fn get_kinematics_for_cell(&mut self, cell_x: i32, cell_y: i32, lod: i32) -> Value {
            Value::nil()
        }

        /// Gives the decals in a cell.
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        /// * `lod` - the size class asked for.
        ///
        /// # Returns
        /// A list of decal tables.
        fn get_decals_for_cell(&mut self, cell_x: i32, cell_y: i32, lod: i32) -> Value {
            Value::nil()
        }

        /// Gives a cell's tags, which scripts can read with cell::tags().
        ///
        /// # Arguments
        /// * `cell_x` - the cell's x coordinate.
        /// * `cell_y` - the cell's y coordinate.
        ///
        /// # Returns
        /// The tags.
        fn get_tags_for_cell(&mut self, cell_x: i32, cell_y: i32) -> Vec<String> {
            Vec::new()
        }

        /// Gives the cells covered by ocean.
        ///
        /// # Returns
        /// A list of {cellX, cellY} pairs.
        fn get_ocean_cells(&mut self) -> Value {
            Value::nil()
        }

        /// Gives the cells with high level-of-detail models.
        ///
        /// # Returns
        /// A list of {x, y, z, effectName} entries.
        fn get_h_lod_cells(&mut self) -> Value {
            Value::nil()
        }

        /// Gives the culling zones for the whole terrain.
        ///
        /// # Returns
        /// The portals and zones.
        fn get_culling_zone_tree(&mut self) -> CullingZoneTree {
            CullingZoneTree::default()
        }
    }
}

/// One parameter of a chat command: its type ("int", "string", ...), its name, and whether it's
/// optional.
#[derive(Clone, Copy, Debug)]
pub struct ChatParam {
    pub kind: &'static str,
    pub name: &'static str,
    pub optional: bool,
}

script_class! {
    /// The game script of a custom game (gameClass).
    GameClass {
        /// Adds a chat command that runs a closure, for example
        /// `self.bind_chat_command("/heal", &[ChatParam { kind: "int", name: "amount", optional: true }], "Heals you", |args| { ... })`.
        ///
        /// # Arguments
        /// * `command` - the command, including the slash.
        /// * `params` - the command's parameters.
        /// * `help` - the help text shown for it.
        /// * `handler` - called with the parsed parameters when a player uses the command.
        fn bind_chat_command(&self, command: &str, params: &[ChatParam], help: &str, handler: impl FnMut(Value) + 'static) {
            bind_chat_command(command, params, help, handler)
        }

        /// Called on the server when a player joins.
        ///
        /// # Arguments
        /// * `player` - the player.
        /// * `is_new_player` - true the first time this player joins this save.
        fn server_on_player_joined(&mut self, player: Player, is_new_player: bool) {}

        /// Called on the server when a player leaves.
        ///
        /// # Arguments
        /// * `player` - the player.
        fn server_on_player_left(&mut self, player: Player) {}

        /// Called on the server when the game is reset.
        fn server_on_reset(&mut self) {}

        /// Called on the server when the game restarts.
        fn server_on_restart(&mut self) {}

        /// Challenge mode: called on the server when the level is saved.
        fn server_on_save_level(&mut self) {}

        /// Challenge mode: called on the server when testing of the level starts.
        fn server_on_test_level(&mut self) {}

        /// Challenge mode: called on the server when testing stops.
        fn server_on_stop_test(&mut self) {}

        /// Called on the server when the game unloads.
        fn server_on_unload(&mut self) {}

        /// Called on the client when the loading screen goes away.
        fn client_on_loading_screen_lifted(&mut self) {}

        /// Called on the client when the player changes the game's language.
        ///
        /// # Arguments
        /// * `language` - the new language.
        fn client_on_language_change(&mut self, language: String) {}

        /// Called on the client when the player uses the /unstuck command.
        fn client_on_unstuck(&mut self) {}
    }
}

/// Adds a chat command that runs a closure (see GameClass::bind_chat_command).
///
/// # Arguments
/// * `command` - the command, including the slash.
/// * `params` - the command's parameters.
/// * `help` - the help text shown for it.
/// * `handler` - called with the parsed parameters when a player uses the command.
pub fn bind_chat_command(command: &str, params: &[ChatParam], help: &str, mut handler: impl FnMut(Value) + 'static) {
    let spec = Value::table();
    for p in params {
        let entry = Value::table();
        entry.set(1, p.kind).set(2, p.name).set(3, &p.optional);
        spec.append(&entry);
    }
    let (_, name) = callback::bind_callback(move |a: &Value| handler(a.field(1)));
    crate::global!("sm.game.bindChatCommand").call::<()>((command, &spec, name, help));
}

// Split script classes
//
// On a host, a ShapeClass's server and client callbacks share one object, so a field
// written on one side and read on the other works in singleplayer but breaks for remote
// clients. A split class prevents that: the server half and the client half are separate
// objects, can live in separate files, see only their own side's callbacks and network
// calls, and talk to each other only through the network:
//
//     // lamp_server.rs
//     #[atl::server("Lamp", on(on_toggle))]
//     impl ServerShapeClass for LampServer { ... }
//
//     // lamp_client.rs
//     #[atl::client("Lamp", on(on_state))]
//     impl ClientShapeClass for LampClient { ... }
//
// Both register into the one game-side class `Lamp` (scriptClass("Lamp")).

/// The network of a split part's server half: sends to its client halves. Server only.
pub struct ServerNetwork(Network);

impl ServerNetwork {
    /// Wraps a split part's network (`self.network`) as its server half's network.
    ///
    /// # Arguments
    /// * `n` - the network.
    ///
    /// # Returns
    /// The server network.
    pub fn new(n: Network) -> Self {
        ServerNetwork(n)
    }

    /// [server] Calls a method on every client half.
    ///
    /// # Arguments
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_clients(&self, method: &str, data: impl IntoLua) {
        self.0.send_to_clients(method, data)
    }

    /// [server] Calls a method on one player's client half.
    ///
    /// # Arguments
    /// * `player` - the player.
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_client(&self, player: &Player, method: &str, data: impl IntoLua) {
        self.0.send_to_client(player, method, data)
    }

    /// [server] Sends data to every client half's onClientDataUpdate, including players who join later.
    ///
    /// # Arguments
    /// * `data` - the value to send: any Lua value, such as a table, number or string.
    /// * `channel` - the channel, 1 or 2.
    pub fn set_client_data(&self, data: impl IntoLua, channel: i32) {
        self.0.set_client_data(data, channel)
    }

    /// [server] Sends a typed message (a plain struct) to every client half, where
    /// the handler added with on() receives it. Large messages are split into packets and put back
    /// together on arrival.
    ///
    /// # Arguments
    /// * `msg` - the message: a plain struct whose fields are all sendable types.
    pub fn send<M: Message>(&self, msg: &M) {
        for p in wire::packets(msg, "send") {
            self.0.send_to_clients(wire::CLIENT_INBOX, &p);
        }
    }

    /// [server] Sends a typed message to one player's client half.
    ///
    /// # Arguments
    /// * `player` - the player.
    /// * `msg` - the message: a plain struct whose fields are all sendable types.
    pub fn send_to(&self, player: &Player, msg: &impl Message) {
        for p in wire::packets(msg, "send_to") {
            self.0.send_to_client(player, wire::CLIENT_INBOX, &p);
        }
    }

    /// [server] Like send(), but kept: players who join later get the latest state too. A newer sync
    /// replaces the older one. The state must fit in one packet; a bigger one is logged and not sent.
    ///
    /// # Arguments
    /// * `state` - the state to send and keep: a plain struct whose fields are all sendable types.
    /// * `channel` - the channel, 1 or 2.
    pub fn sync<M: Message>(&self, state: &M, channel: i32) {
        let packets = wire::packets(state, "sync");
        if packets.len() == 1 {
            self.0.set_client_data(&packets[0], channel);
        } else if packets.len() > 1 {
            log::error(&alloc::format!(
                "sync: {} is {} bytes encoded; synced state must fit in one packet ({} bytes); not sent",
                wire::type_name::<M>(),
                wire::encoded_size(state),
                wire::CHUNK_BYTES
            ));
        }
    }
}

/// The network of a split part's client half: sends to its server half.
pub struct ClientNetwork(Network);

impl ClientNetwork {
    /// Wraps a split part's network (`self.network`) as its client half's network.
    ///
    /// # Arguments
    /// * `n` - the network.
    ///
    /// # Returns
    /// The client network.
    pub fn new(n: Network) -> Self {
        ClientNetwork(n)
    }

    /// Calls a method on the server half.
    ///
    /// # Arguments
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_server(&self, method: &str, data: impl IntoLua) {
        self.0.send_to_server(method, data)
    }

    /// Sends a typed message to the server half's handler added with on().
    ///
    /// # Arguments
    /// * `msg` - the message: a plain struct whose fields are all sendable types.
    pub fn send<M: Message>(&self, msg: &M) {
        for p in wire::packets(msg, "send") {
            self.0.send_to_server(wire::SERVER_INBOX, &p);
        }
    }
}

/// The server half of a split part. Its callbacks drop the game's server_ prefix: on_create() is
/// server_onCreate, and so on. Everything in this half runs on the server.
#[allow(unused_variables)]
pub trait ServerShapeClass: Default + 'static {
    /// The Lua script instance, `self` in a Lua script.
    ///
    /// # Returns
    /// The instance.
    fn this(&self) -> Value {
        this()
    }

    /// `self.data`: the data in the class's JSON definition, such as a part's "data" block.
    ///
    /// # Returns
    /// The data table, or nil.
    fn data(&self) -> Value {
        this().field("data")
    }

    /// The shape this script runs on.
    ///
    /// # Returns
    /// The shape.
    fn shape(&self) -> Shape {
        this().get("shape")
    }

    /// The shape's interactable.
    ///
    /// # Returns
    /// The interactable.
    fn interactable(&self) -> Interactable {
        this().get("interactable")
    }

    /// The network, for sending to the client halves.
    ///
    /// # Returns
    /// The network.
    fn network(&self) -> ServerNetwork {
        ServerNetwork(this().get("network"))
    }

    /// Data kept with the part and loaded again next time it loads.
    ///
    /// # Returns
    /// The storage.
    fn storage(&self) -> Storage {
        this().get("storage")
    }

    /// Saves a plain struct to the part's storage.
    ///
    /// # Arguments
    /// * `state` - the struct to save; its fields must all be sendable types.
    fn save_state<T: Message>(&self, state: &T) {
        self.storage().save(&wire::pack(state))
    }

    /// Reads back the struct save_state() saved. A save from a build with a different definition of the
    /// struct is ignored with a warning, and the part starts fresh.
    ///
    /// # Returns
    /// The struct, or None if none was saved or it can't be read.
    fn load_state<T: Message>(&self) -> Option<T> {
        let saved = self.storage().load();
        if saved.is_nil() {
            return None;
        }
        match wire::unpack_as::<T>(&saved) {
            Ok(v) => Some(v),
            Err(e) => {
                log::warn(&alloc::format!(
                    "ignoring saved data that isn't a {} from this build ({}); starting fresh",
                    wire::type_name::<T>(),
                    if e == UnpackError::OtherDefinition {
                        "saved by another version of the mod"
                    } else {
                        "saved in another format"
                    }
                ));
                None
            }
        }
    }

    /// Called when the part is created or loaded.
    fn on_create(&mut self) {}

    /// Called when the part is destroyed or unloaded.
    fn on_destroy(&mut self) {}

    /// Called after the script is reloaded, in dev mode.
    fn on_refresh(&mut self) {}

    /// Called every physics tick, 40 times a second.
    ///
    /// # Arguments
    /// * `dt` - the time since the last tick, in seconds.
    fn on_fixed_update(&mut self, dt: f64) {}

    /// Called when the part receives a network update.
    fn on_receive_update(&mut self) {}

    /// Called to ask whether the part may be removed right now.
    ///
    /// # Returns
    /// True to allow removing it.
    fn can_erase(&mut self) -> bool {
        true
    }

    /// Called when the part unloads with its cell.
    fn on_unload(&mut self) {}

    /// Called when a player hits the part with a sledgehammer.
    fn on_sledgehammer(&mut self) {}

    /// Called when a projectile hits the part.
    ///
    /// # Arguments
    /// * `hit` - where it hit, the damage, the shooter and so on.
    fn on_projectile(&mut self, hit: ProjectileHit) {}

    /// Called when a melee attack hits the part.
    ///
    /// # Arguments
    /// * `hit` - where it hit, the damage, the attacker and so on.
    fn on_melee(&mut self, hit: MeleeHit) {}

    /// Called when an explosion hits the part.
    ///
    /// # Arguments
    /// * `center` - where the explosion was.
    /// * `destruction_level` - how destructive it was.
    /// * `damage` - how much damage it dealt.
    fn on_explosion(&mut self, center: Vec3, destruction_level: i32, damage: i32) {}

    /// Called when the part collides with something.
    ///
    /// # Arguments
    /// * `hit` - what it hit, where, and how hard.
    fn on_collision(&mut self, hit: CollisionHit) {}

    /// Called when the part moves to another world.
    fn on_world_changed(&mut self) {}
}

/// The client half of a split part. Its callbacks drop the game's client_ prefix: on_interact() is
/// client_onInteract, and so on. Everything in this half runs on clients.
#[allow(unused_variables)]
pub trait ClientShapeClass: Default + 'static {
    /// The Lua script instance, `self` in a Lua script.
    ///
    /// # Returns
    /// The instance.
    fn this(&self) -> Value {
        this()
    }

    /// `self.data`: the data in the class's JSON definition, such as a part's "data" block.
    ///
    /// # Returns
    /// The data table, or nil.
    fn data(&self) -> Value {
        this().field("data")
    }

    /// The shape this script runs on.
    ///
    /// # Returns
    /// The shape.
    fn shape(&self) -> Shape {
        this().get("shape")
    }

    /// The shape's interactable.
    ///
    /// # Returns
    /// The interactable.
    fn interactable(&self) -> Interactable {
        this().get("interactable")
    }

    /// The network, for sending to the server half.
    ///
    /// # Returns
    /// The network.
    fn network(&self) -> ClientNetwork {
        ClientNetwork(this().get("network"))
    }

    /// Called when the part is created or loaded on this client.
    fn on_create(&mut self) {}

    /// Called when the part is destroyed or unloaded on this client.
    fn on_destroy(&mut self) {}

    /// Called after the script is reloaded, in dev mode.
    fn on_refresh(&mut self) {}

    /// Called every physics tick, 40 times a second.
    ///
    /// # Arguments
    /// * `dt` - the time since the last tick, in seconds.
    fn on_fixed_update(&mut self, dt: f64) {}

    /// Called every rendered frame.
    ///
    /// # Arguments
    /// * `dt` - the time since the last frame, in seconds.
    fn on_update(&mut self, dt: f64) {}

    /// Called with data the server half set with set_client_data(), and on joining.
    ///
    /// # Arguments
    /// * `data` - the value the server half set: any Lua value, such as a table, number or string.
    /// * `channel` - the channel, 1 or 2.
    fn on_client_data_update(&mut self, data: Value, channel: i32) {}

    /// Called when the local player moves to another world.
    ///
    /// # Arguments
    /// * `world` - the world the player moved to.
    fn on_local_player_changed_world(&mut self, world: World) {}

    /// Called when a player presses or releases the interact key on the part.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    /// * `pressed` - true on press, false on release.
    fn on_interact(&mut self, character: Character, pressed: bool) {}

    /// Called to ask whether the player may interact with the part right now; also the place to set the
    /// interaction text.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    ///
    /// # Returns
    /// True to allow interacting.
    fn can_interact(&mut self, character: Character) -> bool {
        true
    }

    /// Called when a player presses or releases the tinker key on the part.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    /// * `pressed` - true on press, false on release.
    fn on_tinker(&mut self, character: Character, pressed: bool) {}

    /// Called to ask whether the player may tinker with the part right now.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    ///
    /// # Returns
    /// True to allow tinkering.
    fn can_tinker(&mut self, character: Character) -> bool {
        false
    }

    /// Called for movement and other input while a player is seated in the part.
    ///
    /// # Arguments
    /// * `action` - the input action.
    /// * `pressed` - true on press, false on release.
    fn on_action(&mut self, action: i32, pressed: bool) {}

    /// Called to ask whether the player may remove the part right now.
    ///
    /// # Returns
    /// True to allow removing it.
    fn can_erase(&mut self) -> bool {
        true
    }

    /// Called to ask whether the player may pick the part up.
    ///
    /// # Returns
    /// True to allow carrying it.
    fn can_carry(&mut self) -> bool {
        false
    }

    /// Called when a projectile hits the part.
    ///
    /// # Arguments
    /// * `hit` - where it hit, the damage, the shooter and so on.
    fn on_projectile(&mut self, hit: ProjectileHit) {}

    /// Called when a melee attack hits the part.
    ///
    /// # Arguments
    /// * `hit` - where it hit, the damage, the attacker and so on.
    fn on_melee(&mut self, hit: MeleeHit) {}

    /// Called when the part collides with something.
    ///
    /// # Arguments
    /// * `hit` - what it hit, where, and how hard.
    fn on_collision(&mut self, hit: CollisionHit) {}

    /// Called when a player interacts with the part through one of its child joints.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    /// * `pressed` - always true.
    /// * `joint` - the joint interacted through.
    fn on_interact_through_joint(&mut self, character: Character, pressed: bool, joint: Joint) {}

    /// Called to ask whether the player may interact through a child joint.
    ///
    /// # Arguments
    /// * `character` - the player's character.
    /// * `joint` - the child joint, such as a bearing, the player is looking at.
    ///
    /// # Returns
    /// True to allow it.
    fn can_interact_through_joint(&mut self, character: Character, joint: Joint) -> bool {
        true
    }

    /// Called to ask how many more parents of a connection type the part may have.
    ///
    /// # Arguments
    /// * `flags` - the connection type.
    ///
    /// # Returns
    /// How many more are allowed.
    fn get_available_parent_connection_count(&mut self, flags: Connection) -> i32 {
        1
    }

    /// Called to ask how many more children of a connection type the part may have.
    ///
    /// # Arguments
    /// * `flags` - the connection type.
    ///
    /// # Returns
    /// How many more are allowed.
    fn get_available_child_connection_count(&mut self, flags: Connection) -> i32 {
        1
    }

    /// Called when a joint attached to the part is removed.
    ///
    /// # Arguments
    /// * `joint` - the joint that was removed. It may already be gone from the world.
    fn on_child_joint_removed(&mut self, joint: Joint) {}
}
