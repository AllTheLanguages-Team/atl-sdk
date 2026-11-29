// atl::Value: a handle to a Lua value, and the conversions between Rust and Lua types.
// Copyright (c) 2026 The ATL Team.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::fmt;

use crate::sys::{self, Handle};

/// The Lua type of a Value. Game objects (Shape, Vec3, ...) are Userdata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Type {
    Nil = 0,
    Boolean = 1,
    Number = 2,
    String = 3,
    Table = 4,
    Function = 5,
    Userdata = 6,
    Thread = 7,
}

/// Any Lua value: a number, string, table, function or game object, held by the game on the mod's
/// behalf. Use it for anything the typed API doesn't cover, such as calling a Lua function by name
/// or reading a table.
///
/// Each Value owns a handle to the Lua value and frees it when it's dropped; a clone gets its own
/// handle.
pub struct Value {
    h: Handle,
    owned: bool,
}

impl Default for Value {
    fn default() -> Self {
        Value::nil()
    }
}

impl Clone for Value {
    fn clone(&self) -> Self {
        Value { h: if self.h != 0 { unsafe { sys::val_dup(self.h) } } else { 0 }, owned: true }
    }
}

impl Drop for Value {
    fn drop(&mut self) {
        if self.owned && self.h != 0 {
            unsafe { sys::val_free(self.h) }
        }
    }
}

/// Lua equality (==).
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        unsafe { sys::val_equals(self.h, other.h) != 0 }
    }
}

/// Lua's tostring() of the value.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_lua_string())
    }
}
impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Value({})", self.to_lua_string())
    }
}

/// A table key: a string field or a 1-based integer index.
pub trait Key {
    #[doc(hidden)]
    fn get(&self, t: Handle) -> Handle;
    #[doc(hidden)]
    fn set(&self, t: Handle, v: Handle);
}
impl Key for &str {
    fn get(&self, t: Handle) -> Handle {
        unsafe { sys::val_get_field(t, self.as_ptr(), self.len() as i32) }
    }
    fn set(&self, t: Handle, v: Handle) {
        unsafe { sys::val_set_field(t, self.as_ptr(), self.len() as i32, v) }
    }
}
impl Key for &String {
    fn get(&self, t: Handle) -> Handle {
        Key::get(&self.as_str(), t)
    }
    fn set(&self, t: Handle, v: Handle) {
        Key::set(&self.as_str(), t, v)
    }
}
impl Key for i32 {
    fn get(&self, t: Handle) -> Handle {
        unsafe { sys::val_get_index(t, *self) }
    }
    fn set(&self, t: Handle, v: Handle) {
        unsafe { sys::val_set_index(t, *self, v) }
    }
}
impl Key for &Value {
    fn get(&self, t: Handle) -> Handle {
        unsafe { sys::val_get(t, self.h) }
    }
    fn set(&self, t: Handle, v: Handle) {
        unsafe { sys::val_set(t, self.h, v) }
    }
}

impl Value {
    /// The nil value. Usable in constants.
    ///
    /// # Returns
    /// Nil.
    pub const fn nil() -> Value {
        Value { h: 0, owned: true }
    }

    /// Wraps a raw handle from the C API and takes over freeing it.
    ///
    /// # Arguments
    /// * `h` - a handle from the C API that the Value now owns.
    ///
    /// # Returns
    /// The Value.
    pub fn adopt(h: Handle) -> Value {
        Value { h, owned: true }
    }

    /// Wraps a raw handle without taking it over: the Value won't free it.
    ///
    /// # Arguments
    /// * `h` - a handle from the C API; the caller keeps owning it.
    ///
    /// # Returns
    /// The Value.
    pub fn borrow(h: Handle) -> Value {
        Value { h, owned: false }
    }

    /// Gives up the handle without freeing it, for passing to the C API.
    ///
    /// # Returns
    /// The handle, which the caller must now free.
    pub fn release(mut self) -> Handle {
        let h = self.h;
        self.h = 0;
        if self.owned || h == 0 {
            h
        } else {
            unsafe { sys::val_dup(h) }
        }
    }

    /// Looks up a global by its dotted path, such as "sm.vec3.new" or a Lua mod's global table.
    ///
    /// # Arguments
    /// * `path` - the path, with fields separated by dots.
    ///
    /// # Returns
    /// The value found there, or nil.
    pub fn global(path: &str) -> Value {
        Value::adopt(unsafe { sys::val_global(path.as_ptr(), path.len() as i32) })
    }

    /// Creates a new, empty Lua table.
    ///
    /// # Returns
    /// The table.
    pub fn table() -> Value {
        Value::adopt(unsafe { sys::val_table() })
    }

    /// Converts a Rust value to Lua: numbers, strings, bools, Option, Vec, game objects and
    /// anything that implements IntoLua.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// The Lua value.
    pub fn from<T: IntoLua + ?Sized>(v: &T) -> Value {
        v.to_arg().into_value()
    }

    /// The raw handle, for passing to the C API. The Value still owns it.
    ///
    /// # Returns
    /// The handle.
    pub fn handle(&self) -> Handle {
        self.h
    }

    /// Whether the value is nil.
    ///
    /// # Returns
    /// True for nil.
    pub fn is_nil(&self) -> bool {
        self.h == 0
    }

    /// The value's Lua type. Game objects such as Shape and Vec3 are Type::Userdata.
    ///
    /// # Returns
    /// The type.
    pub fn kind(&self) -> Type {
        match unsafe { sys::val_type(self.h) } {
            1 => Type::Boolean,
            2 => Type::Number,
            3 => Type::String,
            4 => Type::Table,
            5 => Type::Function,
            6 => Type::Userdata,
            7 => Type::Thread,
            _ => Type::Nil,
        }
    }

    /// Whether the value has a Lua type.
    ///
    /// # Arguments
    /// * `t` - the type to test for.
    ///
    /// # Returns
    /// True if it has that type.
    pub fn is(&self, t: Type) -> bool {
        self.kind() == t
    }

    /// Whether Lua would treat the value as true: everything but nil and false is.
    ///
    /// # Returns
    /// The value's truth.
    pub fn truthy(&self) -> bool {
        self.h != 0 && unsafe { sys::val_to_bool(self.h) } != 0
    }

    /// The value as a number.
    ///
    /// # Returns
    /// The number, or 0 if it isn't one.
    pub fn to_number(&self) -> f64 {
        unsafe { sys::val_to_number(self.h) }
    }

    /// The value as text, as Lua's tostring() gives it.
    ///
    /// # Returns
    /// The text.
    pub fn to_lua_string(&self) -> String {
        let mut buf = [0u8; 256];
        let n = unsafe { sys::val_to_string(self.h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
        if n <= buf.len() {
            return String::from_utf8_lossy(&buf[..n]).into_owned();
        }
        let mut big = alloc::vec![0u8; n];
        unsafe { sys::val_to_string(self.h, big.as_mut_ptr(), n as i32) };
        String::from_utf8(big).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
    }

    /// The raw bytes of a Lua string, which may hold any data; anything else gives the bytes of its
    /// tostring() text.
    ///
    /// # Returns
    /// The bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = [0u8; 256];
        let n = unsafe { sys::val_to_string(self.h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
        if n <= buf.len() {
            return buf[..n].to_vec();
        }
        let mut big = alloc::vec![0u8; n];
        unsafe { sys::val_to_string(self.h, big.as_mut_ptr(), n as i32) };
        big
    }

    /// Converts the value to a Rust type: numbers, strings, booleans, Vecs, game objects, and any type
    /// that implements FromLua.
    ///
    /// # Returns
    /// The value as a T.
    pub fn to<T: FromLua>(&self) -> T {
        T::from_lua(self)
    }

    /// Reads a table entry: t[key].
    ///
    /// # Arguments
    /// * `key` - a field name, a 1-based index or a Value.
    ///
    /// # Returns
    /// The entry's value, or nil.
    pub fn field<K: Key>(&self, key: K) -> Value {
        Value::adopt(key.get(self.h))
    }

    /// Reads a table entry with any kind of key.
    ///
    /// # Arguments
    /// * `key` - any Lua value used as a key: a string, number, table or object.
    ///
    /// # Returns
    /// The entry's value, or nil.
    pub fn get<T: FromLua, K: Key>(&self, key: K) -> T {
        self.field(key).to()
    }

    /// Reads a number field of a table, faster than get<double>() because it skips creating a handle.
    ///
    /// # Arguments
    /// * `field` - the field's name.
    ///
    /// # Returns
    /// The number, or 0 if the field isn't a number.
    pub fn number(&self, field: &str) -> f64 {
        unsafe { sys::val_get_number(self.h, field.as_ptr(), field.len() as i32) }
    }

    /// Sets a field of a table: `t.set("name", value)`.
    ///
    /// # Arguments
    /// * `key` - the index, starting at 1.
    /// * `v` - the value to store; converted to Lua.
    ///
    /// # Returns
    /// This Value, so calls can be chained.
    pub fn set<K: Key, T: IntoLua + ?Sized>(&self, key: K, v: &T) -> &Self {
        let val = Value::from(v);
        key.set(self.h, val.h);
        self
    }

    /// The length of a table or string, as Lua's # operator gives it.
    ///
    /// # Returns
    /// The length.
    pub fn length(&self) -> i32 {
        unsafe { sys::val_len(self.h) }
    }

    /// Adds a value after a table's last element.
    ///
    /// # Arguments
    /// * `v` - the value to add; converted to Lua.
    ///
    /// # Returns
    /// This Value, so calls can be chained.
    pub fn append<T: IntoLua + ?Sized>(&self, v: &T) -> &Self {
        self.set(self.length() + 1, v)
    }

    /// Lists a table's keys and values, for `for (auto &[key, value] : t.pairs())`.
    ///
    /// # Returns
    /// The range to loop over.
    pub fn pairs(&self) -> Pairs<'_> {
        Pairs { t: self, key: Value::nil(), started: false }
    }

    /// Calls the value as a function. A Lua error in the call stops the mod, like an uncaught error in
    /// a Lua script; use try_call() to handle errors yourself.
    ///
    /// # Arguments
    /// * `args` - the arguments; each is converted to Lua.
    ///
    /// # Returns
    /// The first result, converted to R (Value by default).
    pub fn call<R: FromLua>(&self, args: impl Args) -> R {
        let n = invoke(self.h, &args);
        if n < 0 {
            lua_error("atl: call failed");
        }
        R::from_result(n)
    }

    /// Calls a method on the value, like `value:name(args)` in Lua. A Lua error stops the mod.
    ///
    /// # Arguments
    /// * `name` - the method's name.
    /// * `args` - the arguments, as a tuple; () for none.
    ///
    /// # Returns
    /// The first result, converted to R.
    pub fn method<R: FromLua>(&self, name: &str, args: impl Args) -> R {
        let n = invoke_method(self.h, name, &args);
        if n < 0 {
            lua_error(&alloc::format!(":{}", name));
        }
        R::from_result(n)
    }

    /// Calls the value as a function, catching Lua errors instead of stopping the mod.
    ///
    /// # Arguments
    /// * `args` - the arguments; each is converted to Lua.
    ///
    /// # Returns
    /// Every result, or None if the call raised an error.
    pub fn try_call(&self, args: impl Args) -> Option<Vec<Value>> {
        let n = invoke(self.h, &args);
        if n < 0 {
            return None;
        }
        Some(collect_results(n))
    }

    /// Calls a method on the value, like `value:name(args)` in Lua, catching Lua errors instead of
    /// stopping the mod.
    ///
    /// # Arguments
    /// * `name` - the method's name.
    /// * `args` - the arguments, as a tuple; () for none.
    ///
    /// # Returns
    /// Every result, or None if the call raised an error.
    pub fn try_method(&self, name: &str, args: impl Args) -> Option<Vec<Value>> {
        let n = invoke_method(self.h, name, &args);
        if n < 0 {
            return None;
        }
        Some(collect_results(n))
    }

    /// Calls a method on the value and keeps every result, for Lua functions that return several
    /// values.
    ///
    /// # Arguments
    /// * `name` - the method's name.
    /// * `args` - the arguments; each is converted to Lua.
    ///
    /// # Returns
    /// All the results.
    pub fn method_all(&self, name: &str, args: impl Args) -> Vec<Value> {
        let n = invoke_method(self.h, name, &args);
        if n < 0 {
            lua_error(&alloc::format!(":{}", name));
        }
        collect_results(n)
    }

    /// Calls the value as a function and keeps every result.
    ///
    /// # Arguments
    /// * `args` - the arguments; each is converted to Lua.
    ///
    /// # Returns
    /// All the results.
    pub fn call_all(&self, args: impl Args) -> Vec<Value> {
        let n = invoke(self.h, &args);
        if n < 0 {
            lua_error("atl: call failed");
        }
        collect_results(n)
    }
}

fn collect_results(n: i32) -> Vec<Value> {
    (0..n).map(|i| Value::adopt(unsafe { sys::result(i) })).collect()
}

/// Iterator over a table with Lua's next(); used by Value::pairs().
pub struct Pairs<'a> {
    t: &'a Value,
    key: Value,
    started: bool,
}
impl Iterator for Pairs<'_> {
    type Item = (Value, Value);
    fn next(&mut self) -> Option<(Value, Value)> {
        if self.started && self.key.is_nil() {
            return None;
        }
        self.started = true;
        self.key = Value::adopt(unsafe { sys::val_next(self.t.h, self.key.h) });
        if self.key.is_nil() {
            return None;
        }
        let v = self.t.field(&self.key);
        Some((self.key.clone(), v))
    }
}

/// Stops the mod with an error made of `context` and the last Lua error message.
///
/// # Arguments
/// * `context` - what was being done, for the message.
///
/// # Returns
/// Never returns.
pub fn lua_error(context: &str) -> ! {
    let mut buf = [0u8; 512];
    let n = unsafe { sys::last_error(buf.as_mut_ptr(), buf.len() as i32) }.clamp(0, buf.len() as i32) as usize;
    let msg = alloc::format!("{}: {}", context, String::from_utf8_lossy(&buf[..n]));
    sys::abort_str(&msg)
}

// Conversions

/// One argument of a pending call, converted without creating a handle where possible
/// (numbers, booleans and strings go straight to the host).
pub enum Arg<'a> {
    Nil,
    Number(f64),
    Bool(bool),
    Str(&'a [u8]),
    /// A handle owned by someone else.
    Handle(Handle),
    /// A handle created for this call, freed with the Arg.
    Owned(Value),
}

impl Arg<'_> {
    /// Appends this argument to the host's argument buffer.
    pub fn push(&self) {
        unsafe {
            match self {
                Arg::Nil => sys::arg_nil(),
                Arg::Number(x) => sys::arg_number(*x),
                Arg::Bool(b) => sys::arg_bool(*b as i32),
                Arg::Str(s) => sys::arg_string(s.as_ptr(), s.len() as i32),
                Arg::Handle(h) => {
                    if *h == 0 {
                        sys::arg_nil()
                    } else {
                        sys::arg_value(*h)
                    }
                }
                Arg::Owned(v) => {
                    if v.h == 0 {
                        sys::arg_nil()
                    } else {
                        sys::arg_value(v.h)
                    }
                }
            }
        }
    }

    /// Turns the argument into a standalone Lua value.
    ///
    /// # Returns
    /// The value.
    pub fn into_value(self) -> Value {
        unsafe {
            match self {
                Arg::Nil => Value::nil(),
                Arg::Number(x) => Value::adopt(sys::val_number(x)),
                Arg::Bool(b) => Value::adopt(sys::val_bool(b as i32)),
                Arg::Str(s) => Value::adopt(sys::val_string(s.as_ptr(), s.len() as i32)),
                Arg::Handle(h) => Value::adopt(if h != 0 { sys::val_dup(h) } else { 0 }),
                Arg::Owned(v) => v,
            }
        }
    }
}

/// Converts a Rust value to a Lua argument. Implement it to pass your own types to Lua.
pub trait IntoLua {
    /// Converts the value to a call argument. Borrowed strings and handles stay borrowed.
    ///
    /// # Returns
    /// The argument.
    fn to_arg(&self) -> Arg<'_>;
}

/// Converts a Lua value to a Rust value. Implement it to read your own types from Lua.
pub trait FromLua: Sized {
    /// Reads the Rust value from a Lua value.
    ///
    /// # Arguments
    /// * `v` - the Lua value.
    ///
    /// # Returns
    /// The Rust value.
    fn from_lua(v: &Value) -> Self;
    /// Reads the first result of the last call (nil when there was none). Numbers skip creating a handle.
    #[doc(hidden)]
    fn from_result(n: i32) -> Self {
        let v = if n > 0 { Value::adopt(unsafe { sys::result(0) }) } else { Value::nil() };
        Self::from_lua(&v)
    }
}

/// Converts to Lua nil; pass `atl::nil` as an argument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nil;

impl<T: IntoLua + ?Sized> IntoLua for &T {
    fn to_arg(&self) -> Arg<'_> {
        (**self).to_arg()
    }
}
impl<T: IntoLua + ?Sized> IntoLua for &mut T {
    fn to_arg(&self) -> Arg<'_> {
        (**self).to_arg()
    }
}
impl IntoLua for Value {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Handle(self.h)
    }
}
impl FromLua for Value {
    fn from_lua(v: &Value) -> Self {
        v.clone()
    }
    fn from_result(n: i32) -> Self {
        if n > 0 {
            Value::adopt(unsafe { sys::result(0) })
        } else {
            Value::nil()
        }
    }
}
impl IntoLua for Nil {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Nil
    }
}
impl IntoLua for () {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Nil
    }
}
impl FromLua for () {
    fn from_lua(_: &Value) -> Self {}
    fn from_result(_: i32) -> Self {}
}
impl IntoLua for bool {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Bool(*self)
    }
}
impl FromLua for bool {
    fn from_lua(v: &Value) -> Self {
        v.truthy()
    }
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl IntoLua for $t {
            fn to_arg(&self) -> Arg<'_> {
                Arg::Number(*self as f64)
            }
        }
        impl FromLua for $t {
            fn from_lua(v: &Value) -> Self {
                v.to_number() as $t
            }
            fn from_result(n: i32) -> Self {
                if n > 0 { unsafe { sys::result_number(0) as $t } } else { 0 as $t }
            }
        }
    )*};
}
numbers!(f64, f32, i8, u8, i16, u16, i32, u32, i64, u64, isize, usize);

impl IntoLua for str {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Str(self.as_bytes())
    }
}
impl IntoLua for String {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Str(self.as_bytes())
    }
}
impl FromLua for String {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            String::new()
        } else {
            v.to_lua_string()
        }
    }
}
impl<T: IntoLua> IntoLua for Option<T> {
    fn to_arg(&self) -> Arg<'_> {
        match self {
            Some(v) => v.to_arg(),
            None => Arg::Nil,
        }
    }
}
impl<T: FromLua> FromLua for Option<T> {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            None
        } else {
            Some(T::from_lua(v))
        }
    }
}
/// Slices and vectors are 1-based array tables.
impl<T: IntoLua> IntoLua for [T] {
    fn to_arg(&self) -> Arg<'_> {
        let t = Value::table();
        for (i, v) in self.iter().enumerate() {
            t.set(i as i32 + 1, v);
        }
        Arg::Owned(t)
    }
}
impl<T: IntoLua> IntoLua for Vec<T> {
    fn to_arg(&self) -> Arg<'_> {
        self.as_slice().to_arg()
    }
}
impl<T: FromLua> FromLua for Vec<T> {
    fn from_lua(v: &Value) -> Self {
        if !v.is(Type::Table) {
            return Vec::new();
        }
        let n = v.length();
        (1..=n).map(|i| T::from_lua(&v.field(i))).collect()
    }
}

/// The arguments of a call: a tuple of IntoLua values, () for none.
pub trait Args {
    /// The prepared arguments.
    type Prepared<'a>: AsRef<[Arg<'a>]>
    where
        Self: 'a;

    /// Converts every argument before the call starts, since a conversion may itself call Lua.
    ///
    /// # Returns
    /// The converted arguments.
    fn prepare(&self) -> Self::Prepared<'_>;
}
macro_rules! tuple_args {
    ($n:literal $(, $t:ident . $i:tt)*) => {
        impl<$($t: IntoLua),*> Args for ($($t,)*) {
            type Prepared<'a> = [Arg<'a>; $n] where Self: 'a;
            #[allow(clippy::unused_unit)]
            fn prepare(&self) -> Self::Prepared<'_> {
                [$(self.$i.to_arg()),*]
            }
        }
    };
}
tuple_args!(0);
tuple_args!(1, A.0);
tuple_args!(2, A.0, B.1);
tuple_args!(3, A.0, B.1, C.2);
tuple_args!(4, A.0, B.1, C.2, D.3);
tuple_args!(5, A.0, B.1, C.2, D.3, E.4);
tuple_args!(6, A.0, B.1, C.2, D.3, E.4, F.5);
tuple_args!(7, A.0, B.1, C.2, D.3, E.4, F.5, G.6);
tuple_args!(8, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7);
tuple_args!(9, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8);
tuple_args!(10, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9);
tuple_args!(11, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10);
tuple_args!(12, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10, L.11);
tuple_args!(13, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10, L.11, M.12);
tuple_args!(14, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10, L.11, M.12, N.13);
tuple_args!(15, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10, L.11, M.12, N.13, O.14);
tuple_args!(16, A.0, B.1, C.2, D.3, E.4, F.5, G.6, H.7, I.8, J.9, K.10, L.11, M.12, N.13, O.14, P.15);

/// A run of values passed as separate arguments (varargs).
impl Args for [Value] {
    type Prepared<'a> = Vec<Arg<'a>>;
    fn prepare(&self) -> Vec<Arg<'_>> {
        self.iter().map(|v| v.to_arg()).collect()
    }
}
impl Args for Vec<Value> {
    type Prepared<'a> = Vec<Arg<'a>>;
    fn prepare(&self) -> Vec<Arg<'_>> {
        self.iter().map(|v| v.to_arg()).collect()
    }
}
impl<A: Args + ?Sized> Args for &A {
    type Prepared<'a> = A::Prepared<'a> where Self: 'a;
    fn prepare(&self) -> Self::Prepared<'_> {
        (**self).prepare()
    }
}

/// Calls a function on the host with raw handles. Value::call() is the usual way.
///
/// # Arguments
/// * `f` - the function.
/// * `args` - the arguments.
///
/// # Returns
/// How many results the call returned, or -1 if it raised an error.
pub fn invoke<A: Args + ?Sized>(f: Handle, args: &A) -> i32 {
    let prepared = args.prepare();
    unsafe {
        sys::call_begin();
        for a in prepared.as_ref() {
            a.push();
        }
        sys::call(f)
    }
}

/// Calls a method on the host with raw handles, obj:name(args...). Value::method() is the usual way.
///
/// # Arguments
/// * `obj` - the object.
/// * `name` - the method's name.
/// * `args` - the arguments.
///
/// # Returns
/// How many results the call returned, or -1 if it raised an error.
pub fn invoke_method<A: Args + ?Sized>(obj: Handle, name: &str, args: &A) -> i32 {
    let prepared = args.prepare();
    unsafe {
        sys::call_begin();
        for a in prepared.as_ref() {
            a.push();
        }
        sys::call_method(obj, name.as_ptr(), name.len() as i32)
    }
}

// Cached globals and single-threaded statics

/// A static holding mutable state. WASM mods are single-threaded, so this is a plain cell.
pub struct Global<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Global<T> {}
impl<T> Global<T> {
    /// Creates the cell around a starting value. Usable in statics.
    ///
    /// # Arguments
    /// * `v` - the starting value.
    ///
    /// # Returns
    /// The cell.
    pub const fn new(v: T) -> Self {
        Global(UnsafeCell::new(v))
    }
    /// The contents. Don't hold the reference across a call that could re-enter the mod.
    #[allow(clippy::mut_from_ref)]
    pub(crate) unsafe fn get(&self) -> &mut T {
        &mut *self.0.get()
    }
}

/// A Lua global looked up once and cached (global!).
pub struct GlobalCell {
    value: UnsafeCell<Value>,
    done: UnsafeCell<bool>,
}
unsafe impl Sync for GlobalCell {}
impl GlobalCell {
    /// An empty cache. global! makes one for you.
    ///
    /// # Returns
    /// The cache.
    pub const fn new() -> Self {
        GlobalCell { value: UnsafeCell::new(Value::nil()), done: UnsafeCell::new(false) }
    }

    /// The global, looked up the first time and cached after that.
    ///
    /// # Arguments
    /// * `path` - the global's dotted path, such as "sm.game.getDifficulty".
    ///
    /// # Returns
    /// The value.
    pub fn get(&'static self, path: &str) -> &'static Value {
        unsafe {
            if !*self.done.get() {
                *self.value.get() = Value::global(path);
                *self.done.get() = true;
            }
            &*self.value.get()
        }
    }
}
impl Default for GlobalCell {
    fn default() -> Self {
        Self::new()
    }
}

/// A Value for a global path, looked up once and cached, e.g. global!("sm.game.getDifficulty").
#[macro_export]
macro_rules! global {
    ($path:expr) => {{
        static CACHED: $crate::GlobalCell = $crate::GlobalCell::new();
        CACHED.get($path)
    }};
}

// Game objects

/// The base of every game object type: Shape, Body, Player, World and the rest. It holds the Lua
/// object and calls its methods. Use is_nil() to see whether it refers to anything, and exists()
/// to see whether that thing is still in the game.
pub trait Object: Sized {
    /// The Lua type name type() reports for this object ("Shape", ...).
    const LUA_TYPE: &'static str;

    /// The wrapped Lua value, for passing to functions that take a Value.
    ///
    /// # Returns
    /// The value.
    fn value(&self) -> &Value;

    /// Wraps a Lua value as this type.
    ///
    /// # Arguments
    /// * `v` - the Lua value.
    ///
    /// # Returns
    /// The wrapper.
    fn from_value(v: Value) -> Self;

    /// Whether the wrapper holds no object at all. A destroyed object is not nil; use exists() for that.
    ///
    /// # Returns
    /// True if it holds nothing.
    fn is_nil(&self) -> bool {
        self.value().is_nil()
    }

    /// Whether the object still exists in the game. A Shape that was destroyed, for example, is still
    /// not nil but no longer exists.
    ///
    /// # Returns
    /// True if it exists.
    fn exists(&self) -> bool {
        !self.value().is_nil() && crate::global!("sm.exists").call::<bool>((self.value(),))
    }

    /// Calls a Lua method on the object, like `object:name(args)` in Lua.
    ///
    /// # Arguments
    /// * `name` - the method's name.
    /// * `args` - the arguments, as a tuple; () for none.
    ///
    /// # Returns
    /// The first result, converted to R.
    fn method<R: FromLua>(&self, name: &str, args: impl Args) -> R {
        self.value().method(name, args)
    }
}

/// Declares a game object type over Value, with its Lua type name,
/// e.g. atl::object!(pub Widget = "Widget").
#[macro_export]
macro_rules! object {
    ($(#[$m:meta])* $vis:vis $name:ident = $lua:literal) => {
        $(#[$m])*
        #[derive(Clone, Default, PartialEq)]
        $vis struct $name($crate::Value);
        impl $crate::Object for $name {
            const LUA_TYPE: &'static str = $lua;
            fn value(&self) -> &$crate::Value {
                &self.0
            }
            fn from_value(v: $crate::Value) -> Self {
                $name(v)
            }
        }
        impl $name {
            /// Wraps a value that came from Lua, such as a callback argument, as this type.
            ///
            /// # Arguments
            /// * `v` - the Lua value.
            ///
            /// # Returns
            /// The wrapper.
            pub fn new(v: $crate::Value) -> Self {
                $name(v)
            }

            /// The wrapped Lua value, for passing to functions that take a Value.
            ///
            /// # Returns
            /// The value.
            pub fn value(&self) -> &$crate::Value {
                &self.0
            }

            /// Whether the wrapper holds no object at all. A destroyed object is not nil; use exists() for that.
            ///
            /// # Returns
            /// True if it holds nothing.
            pub fn is_nil(&self) -> bool {
                self.0.is_nil()
            }

            /// Whether the object still exists in the game. A Shape that was destroyed, for example, is still
            /// not nil but no longer exists.
            ///
            /// # Returns
            /// True if it exists.
            pub fn exists(&self) -> bool {
                $crate::Object::exists(self)
            }
        }
        impl $crate::IntoLua for $name {
            fn to_arg(&self) -> $crate::Arg<'_> {
                $crate::Arg::Handle(self.0.handle())
            }
        }
        impl $crate::FromLua for $name {
            fn from_lua(v: &$crate::Value) -> Self {
                $name(v.clone())
            }
            fn from_result(n: i32) -> Self {
                $name(<$crate::Value as $crate::FromLua>::from_result(n))
            }
        }
        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }
        impl ::core::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                write!(f, "{}({})", stringify!($name), self.0)
            }
        }
        impl $crate::wire::Codec for $name {
            fn write(&self, w: &mut $crate::wire::Writer) {
                let i = w.object(self.0.clone());
                w.varint(i as u64);
            }
            fn read(r: &mut $crate::wire::Reader) -> Self {
                $name(r.object())
            }
            fn schema() -> u32 {
                $crate::wire::mix($crate::wire::fnv("object"), $crate::wire::fnv($lua))
            }
        }
    };
}
