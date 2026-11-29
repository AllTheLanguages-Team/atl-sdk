// Area triggers (sm.areaTrigger): volumes that report what enters, stays in and leaves them.
// Copyright (c) 2026 The ATL Team.

use super::*;


impl AreaTrigger {
    /// The trigger's id, unique while the trigger exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Where the trigger's center is in the world.
    ///
    /// # Returns
    /// The position, in meters.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// How the trigger is rotated in the world.
    ///
    /// # Returns
    /// The rotation.
    pub fn world_rotation(&self) -> Quat {
        self.method("getWorldRotation", ())
    }

    /// Moves the trigger. Has no effect on a trigger attached to a host, which follows the host.
    ///
    /// # Arguments
    /// * `p` - the new center position, in meters.
    pub fn set_world_position(&self, p: Vec3) {
        self.method("setWorldPosition", (p,))
    }

    /// Rotates the trigger. Has no effect on a trigger attached to a host.
    ///
    /// # Arguments
    /// * `q` - the new rotation.
    pub fn set_world_rotation(&self, q: Quat) {
        self.method("setWorldRotation", (q,))
    }

    /// The size of the volume.
    ///
    /// # Returns
    /// For a box, its size along x, y and z; for a sphere, the radius in x; for a cylinder, the radius
    /// in x and the half length in z.
    pub fn size(&self) -> Vec3 {
        self.method("getSize", ())
    }

    /// Resizes the volume.
    ///
    /// # Arguments
    /// * `s` - the new size, in the same layout size() returns.
    pub fn set_size(&self, s: Vec3) {
        self.method("setSize", (s,))
    }

    /// The world the trigger is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }

    /// The user data given when the trigger was created (Options::userData).
    ///
    /// # Returns
    /// The user data, or nil if none was given.
    pub fn user_data(&self) -> Value {
        self.method("getUserData", ())
    }

    /// The interactable of the part this trigger is attached to.
    ///
    /// # Returns
    /// The interactable, or an empty one if the trigger isn't attached to a part.
    pub fn host_interactable(&self) -> Interactable {
        self.method("getHostInteractable", ())
    }

    /// Everything inside the trigger right now: bodies, characters and harvestables, plus single shapes
    /// if set_include_shapes_in_content() is on.
    ///
    /// # Returns
    /// The objects inside. Use Target::is::<T>() to tell them apart.
    pub fn contents(&self) -> Vec<Target> {
        self.method("getContents", ())
    }

    /// The shapes inside the trigger, one per body. Shape detection must be on.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes(&self) -> Vec<Shape> {
        self.method("getShapes", ())
    }

    /// The characters inside the trigger. Character detection must be on.
    ///
    /// # Returns
    /// The characters.
    pub fn characters(&self) -> Vec<Character> {
        self.method("getCharacters", ())
    }

    /// The harvestables inside the trigger. Harvestable detection must be on.
    ///
    /// # Returns
    /// The harvestables.
    pub fn harvestables(&self) -> Vec<Harvestable> {
        self.method("getHarvestables", ())
    }

    /// Turns detection of shapes on or off. Needed for shapes().
    ///
    /// # Arguments
    /// * `on` - true to detect shapes.
    pub fn set_shape_detection(&self, on: bool) {
        self.method("setShapeDetection", (on,))
    }

    /// Turns detection of characters on or off. Needed for characters().
    ///
    /// # Arguments
    /// * `on` - true to detect characters.
    pub fn set_character_detection(&self, on: bool) {
        self.method("setCharacterDetection", (on,))
    }

    /// Turns detection of harvestables on or off. Needed for harvestables().
    ///
    /// # Arguments
    /// * `on` - true to detect harvestables.
    pub fn set_harvestable_detection(&self, on: bool) {
        self.method("setHarvestableDetection", (on,))
    }

    /// Makes contents() list each shape inside the trigger, not just the bodies.
    ///
    /// # Arguments
    /// * `on` - true to include shapes.
    pub fn set_include_shapes_in_content(&self, on: bool) {
        self.method("setIncludeShapesInContent", (on,))
    }

    /// How long a player has to hold the erase tool on the trigger to erase it.
    ///
    /// # Arguments
    /// * `seconds` - the time, in seconds.
    pub fn set_erase_time(&self, seconds: f64) {
        self.method("setEraseTime", (seconds,))
    }

    /// Whether erasing the trigger also destroys it.
    ///
    /// # Arguments
    /// * `destroy` - true to destroy the trigger when it's erased.
    pub fn set_destroy_on_erase(&self, destroy: bool) {
        self.method("setDestroyOnErase", (destroy,))
    }

    /// Sets which liquid a water trigger is. Only works on triggers created with the water proxy type.
    /// Lava occasionally destroys shapes in it, which needs setIncludeShapesInContent(true).
    ///
    /// # Arguments
    /// * `liquid_type` - a value from sm.areaTrigger.liquidType, such as water or lava.
    pub fn set_water_type(&self, liquid_type: i32) {
        self.method("setWaterType", (liquid_type,))
    }

    /// Whether the trigger overlaps voxel terrain (the diggable ground).
    ///
    /// # Returns
    /// True if it touches voxel terrain.
    pub fn has_voxel_terrain_contact(&self) -> bool {
        self.method("hasVoxelTerrainContact", ())
    }

    /// Lets the trigger dig away the voxel terrain it overlaps.
    ///
    /// # Arguments
    /// * `destructible` - true to let it destroy voxel terrain.
    pub fn set_voxel_destructible(&self, destructible: bool) {
        self.method("setVoxelDestructible", (destructible,))
    }
}


/// Bookkeeping for one trigger created by the mod: its owner script and bound callbacks.
struct TriggerRecord {
    trigger: Value,
    owner: crate::sys::Handle,
    callbacks: Vec<i32>,
}

static TRIGGER_RECORDS: crate::value::Global<Vec<Option<TriggerRecord>>> = crate::value::Global::new(Vec::new());

fn trigger_records() -> &'static mut Vec<Option<TriggerRecord>> {
    unsafe { TRIGGER_RECORDS.get() }
}

/// Frees a record's callbacks and, if `destroy_trigger`, destroys the trigger itself.
fn release_trigger_record(index: i32, destroy_trigger: bool) {
    let Some(rec) = trigger_records().get_mut(index as usize).and_then(Option::take) else { return };
    for id in &rec.callbacks {
        crate::callback::unbind_callback(*id);
    }
    if destroy_trigger {
        let destroy = rec.trigger.field("destroy");
        let _ = destroy.try_call((&rec.trigger,));
    }
}

/// Destroys the triggers a script created when it is released.
fn release_triggers_owned_by(self_h: crate::sys::Handle, destroying: bool) {
    if destroying {
        return;
    }
    let owned: Vec<i32> = trigger_records()
        .iter()
        .enumerate()
        .filter(|(_, r)| r.as_ref().is_some_and(|r| r.owner == self_h))
        .map(|(i, _)| i as i32)
        .collect();
    for i in owned {
        release_trigger_record(i, true);
    }
}

/// An invisible volume in the world that reports which objects are inside it.
///
/// Use one to react when a player walks into an area, to find the shapes near a part, or to make a
/// pool of water or lava. Create triggers with the sm::area_trigger functions, then read what is
/// inside with contents() or get told about changes with on_enter(), on_stay() and on_exit().
///
/// A trigger created by a script is destroyed automatically when that script is destroyed, and its
/// callbacks are freed with it. Call destroy() to remove it earlier.
#[derive(Clone, Default)]
pub struct AreaTrigger {
    v: Value,
    record: i32,
}

impl Object for AreaTrigger {
    const LUA_TYPE: &'static str = "AreaTrigger";
    fn value(&self) -> &Value {
        &self.v
    }
    fn from_value(v: Value) -> Self {
        AreaTrigger { v, record: -1 }
    }
}
impl IntoLua for AreaTrigger {
    fn to_arg(&self) -> crate::Arg<'_> {
        crate::Arg::Handle(self.v.handle())
    }
}
impl FromLua for AreaTrigger {
    fn from_lua(v: &Value) -> Self {
        AreaTrigger { v: v.clone(), record: -1 }
    }
}
impl PartialEq for AreaTrigger {
    fn eq(&self, o: &AreaTrigger) -> bool {
        self.v == o.v
    }
}
impl core::fmt::Display for AreaTrigger {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.v, f)
    }
}
impl crate::wire::Codec for AreaTrigger {
    fn write(&self, w: &mut crate::wire::Writer) {
        let i = w.object(self.v.clone());
        w.varint(i as u64);
    }
    fn read(r: &mut crate::wire::Reader) -> Self {
        AreaTrigger { v: r.object(), record: -1 }
    }
    fn schema() -> u32 {
        crate::wire::mix(crate::wire::fnv("object"), crate::wire::fnv("AreaTrigger"))
    }
}

impl AreaTrigger {
    /// The wrapped Lua AreaTrigger, for passing to functions that take a Value.
    ///
    /// # Returns
    /// The value.
    pub fn value(&self) -> &Value {
        &self.v
    }

    /// Whether this holds no trigger at all.
    ///
    /// # Returns
    /// True if it holds nothing.
    pub fn is_nil(&self) -> bool {
        self.v.is_nil()
    }

    /// Whether the trigger still exists in the game.
    ///
    /// # Returns
    /// True if it exists.
    pub fn exists(&self) -> bool {
        Object::exists(self)
    }

    /// Takes over a trigger that was created somewhere else, such as by a Lua mod, so it and its
    /// callbacks are cleaned up with this script.
    ///
    /// # Arguments
    /// * `v` - the Lua AreaTrigger.
    ///
    /// # Returns
    /// The tracked trigger.
    pub fn adopt(v: Value) -> AreaTrigger {
        let mut t = AreaTrigger { v, record: -1 };
        t.track();
        t
    }

    /// The axis-aligned box in world space that contains the whole trigger.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn world_bounds(&self) -> Aabb {
        Aabb { min: self.method("getWorldMin", ()), max: self.method("getWorldMax", ()) }
    }

    /// Removes the trigger from the world now and frees its callbacks.
    pub fn destroy(&mut self) {
        if self.record >= 0 {
            release_trigger_record(self.record, true);
        } else {
            self.method::<()>("destroy", ());
        }
        self.record = -1;
    }

    /// Runs `fn` whenever objects enter the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the objects that entered since the last tick.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_enter(&mut self, f: impl FnMut(Vec<Target>) + 'static) -> &mut Self {
        self.bind_contents("bindOnEnter", f)
    }

    /// Runs `fn` whenever objects leave the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the objects that left since the last tick.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_exit(&mut self, f: impl FnMut(Vec<Target>) + 'static) -> &mut Self {
        self.bind_contents("bindOnExit", f)
    }

    /// Runs `fn` every tick while objects are inside the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the objects inside.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_stay(&mut self, f: impl FnMut(Vec<Target>) + 'static) -> &mut Self {
        self.bind_contents("bindOnStay", f)
    }

    /// Runs `fn` when a projectile hits the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the hit's details: position, damage, shooter and so on.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_projectile(&mut self, mut f: impl FnMut(ProjectileHit) + 'static) -> &mut Self {
        self.bind("bindOnProjectile", move |a: &Value| {
            let mut i = 2;
            f(crate::script::FromArgs::from_args(a, &mut i))
        })
    }

    /// Runs `fn` when a melee attack, such as a sledgehammer swing, hits the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the hit's details.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_melee(&mut self, mut f: impl FnMut(MeleeHit) + 'static) -> &mut Self {
        self.bind("bindOnMelee", move |a: &Value| {
            let mut i = 2;
            f(crate::script::FromArgs::from_args(a, &mut i))
        })
    }

    /// Runs `fn` when a player presses or releases the interact key while looking at the trigger.
    ///
    /// # Arguments
    /// * `f` - called with the player's character, and true on press or false on release.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_interact(&mut self, mut f: impl FnMut(Character, bool) + 'static) -> &mut Self {
        self.bind("bindOnInteract", move |a: &Value| f(a.get(2), a.field(3).truthy()))
    }

    /// Decides whether a player can interact with the trigger. Without it, every player can.
    ///
    /// # Arguments
    /// * `f` - called with the player's character; return true to allow interacting.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn can_interact(&mut self, mut f: impl FnMut(Character) -> bool + 'static) -> &mut Self {
        self.bind("bindCanInteract", move |a: &Value| f(a.get(2)))
    }

    /// Runs `fn` when the trigger is destroyed.
    ///
    /// # Arguments
    /// * `f` - called once, as the trigger goes away.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_destroy(&mut self, mut f: impl FnMut() + 'static) -> &mut Self {
        self.bind("bindOnDestroy", move |_: &Value| f())
    }

    /// Runs `fn` when the object this trigger is attached to is destroyed.
    ///
    /// # Arguments
    /// * `f` - called once, when the host is destroyed.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_host_destroy(&mut self, mut f: impl FnMut() + 'static) -> &mut Self {
        self.bind("bindOnHostDestroy", move |_: &Value| f())
    }

    /// Runs `fn` when the object this trigger is attached to is unloaded, for example because no player
    /// is near it any more.
    ///
    /// # Arguments
    /// * `f` - called once, when the host unloads.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_host_unload(&mut self, mut f: impl FnMut() + 'static) -> &mut Self {
        self.bind("bindOnHostUnload", move |_: &Value| f())
    }

    /// [client] Decides whether a player may erase the trigger with the lift's erase tool.
    ///
    /// # Arguments
    /// * `f` - called when a player tries to erase; return true to allow it.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn can_erase(&mut self, mut f: impl FnMut() -> bool + 'static) -> &mut Self {
        self.bind("bindCanErase", move |_: &Value| f())
    }

    /// [client] Runs `fn` when a player erases the trigger.
    ///
    /// # Arguments
    /// * `f` - called once the erase finishes.
    ///
    /// # Returns
    /// This trigger, so calls can be chained.
    pub fn on_erase(&mut self, mut f: impl FnMut() + 'static) -> &mut Self {
        self.bind("bindOnErase", move |_: &Value| f())
    }

    fn record(&mut self) -> &'static mut TriggerRecord {
        if self.record < 0 {
            self.track();
        }
        trigger_records()[self.record as usize].as_mut().expect("atl: trigger record released")
    }
    fn track(&mut self) {
        crate::callback::register_cleanup(release_triggers_owned_by);
        let records = trigger_records();
        records.push(Some(TriggerRecord {
            trigger: self.v.clone(),
            owner: crate::callback::current_self(),
            callbacks: Vec::new(),
        }));
        self.record = records.len() as i32 - 1;
    }
    fn bind<R: IntoLua>(&mut self, binder: &str, f: impl FnMut(&Value) -> R + 'static) -> &mut Self {
        let (id, name) = crate::callback::bind_callback(f);
        self.record().callbacks.push(id);
        self.v.method::<()>(binder, (name,));
        self
    }
    fn bind_contents(&mut self, binder: &str, mut f: impl FnMut(Vec<Target>) + 'static) -> &mut Self {
        self.bind(binder, move |a: &Value| f(a.get(2)))
    }
}

/// Creating trigger volumes.
pub mod area_trigger {
    use super::*;

    /// Looks up a detection filter by name, for Options::filter. Filters can be combined with |.
    ///
    /// # Arguments
    /// * `name` - a key of sm.areaTrigger.filter, such as "character", "dynamicBody" or "all".
    ///
    /// # Returns
    /// The filter's bit value.
    pub fn filter(name: &str) -> i32 {
        global!("sm.areaTrigger.filter").get(name)
    }

    /// Options for creating a trigger. Options::default() gives an unrotated trigger that detects
    /// characters, shapes and harvestables.
    ///
    /// - `rotation`: how the trigger is rotated.
    /// - `filter`: which object types it can detect, from filter(); None for all.
    /// - `user_data`: any value to keep with the trigger, read back with AreaTrigger::user_data().
    /// - `detect_characters`, `detect_shapes`, `detect_harvestables`: which kinds of object it reports.
    #[derive(Clone, Debug)]
    pub struct Options {
        pub rotation: Quat,
        pub filter: Option<i32>,
        pub user_data: Value,
        pub detect_characters: bool,
        pub detect_shapes: bool,
        pub detect_harvestables: bool,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                rotation: Quat::IDENTITY,
                filter: None,
                user_data: Value::nil(),
                detect_characters: true,
                detect_shapes: true,
                detect_harvestables: true,
            }
        }
    }

    fn created(v: Value, o: &Options) -> AreaTrigger {
        let t = AreaTrigger::adopt(v);
        t.set_character_detection(o.detect_characters);
        t.set_shape_detection(o.detect_shapes);
        t.set_harvestable_detection(o.detect_harvestables);
        t
    }

    /// Creates a box-shaped trigger that stays where it's put.
    ///
    /// # Arguments
    /// * `size` - the box's size along x, y and z, in meters.
    /// * `position` - where its center goes in the world.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn create_box(size: Vec3, position: Vec3, o: &Options) -> AreaTrigger {
        created(global!("sm.areaTrigger.createBox").call((size, position, o.rotation, o.filter, &o.user_data)), o)
    }

    /// Creates a sphere-shaped trigger that stays where it's put.
    ///
    /// # Arguments
    /// * `radius` - the sphere's radius, in meters.
    /// * `position` - where its center goes in the world.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn create_sphere(radius: f64, position: Vec3, o: &Options) -> AreaTrigger {
        created(global!("sm.areaTrigger.createSphere").call((radius, position, o.rotation, o.filter, &o.user_data)), o)
    }

    /// Creates a cylinder-shaped trigger that stays where it's put. The cylinder runs along its local z
    /// axis.
    ///
    /// # Arguments
    /// * `radius` - the cylinder's radius, in meters.
    /// * `half_length` - half the cylinder's length, in meters.
    /// * `position` - where its center goes in the world.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn create_cylinder(radius: f64, half_length: f64, position: Vec3, o: &Options) -> AreaTrigger {
        created(
            global!("sm.areaTrigger.createCylinder").call((radius, half_length, position, o.rotation, o.filter, &o.user_data)),
            o,
        )
    }

    /// Creates a box-shaped trigger that moves with a shape, character or harvestable.
    ///
    /// # Arguments
    /// * `host` - the object to attach it to.
    /// * `size` - the box's size along x, y and z, in meters.
    /// * `offset` - the box's center relative to the host.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn attached_box(host: &impl IntoLua, size: Vec3, offset: Vec3, o: &Options) -> AreaTrigger {
        created(
            global!("sm.areaTrigger.createAttachedBox").call((host, size, offset, o.rotation, o.filter, &o.user_data)),
            o,
        )
    }

    /// Creates a sphere-shaped trigger that moves with a shape, character or harvestable.
    ///
    /// # Arguments
    /// * `host` - the object to attach it to.
    /// * `radius` - the sphere's radius, in meters.
    /// * `offset` - the sphere's center relative to the host.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn attached_sphere(host: &impl IntoLua, radius: f64, offset: Vec3, o: &Options) -> AreaTrigger {
        created(
            global!("sm.areaTrigger.createAttachedSphere").call((host, radius, offset, o.rotation, o.filter, &o.user_data)),
            o,
        )
    }

    /// Creates a cylinder-shaped trigger that moves with a shape, character or harvestable.
    ///
    /// # Arguments
    /// * `host` - the object to attach it to.
    /// * `radius` - the cylinder's radius, in meters.
    /// * `half_length` - half the cylinder's length, in meters.
    /// * `offset` - the cylinder's center relative to the host.
    /// * `o` - rotation, filter, user data and detection options.
    ///
    /// # Returns
    /// The new trigger.
    pub fn attached_cylinder(host: &impl IntoLua, radius: f64, half_length: f64, offset: Vec3, o: &Options) -> AreaTrigger {
        created(
            global!("sm.areaTrigger.createAttachedCylinder")
                .call((host, radius, half_length, offset, o.rotation, o.filter, &o.user_data)),
            o,
        )
    }

    /// Creates a trigger shaped like a mesh, such as a pool of water with an uneven bottom.
    ///
    /// # Arguments
    /// * `hull` - the path of the mesh that gives the shape.
    /// * `position` - where the mesh's origin goes in the world.
    /// * `o` - rotation, filter, user data and detection options.
    /// * `world` - the world to create it in. Pass &World::default() for the current world.
    /// * `proxy_type` - what the trigger acts as, from sm.areaTrigger.areaTriggerProxyType, for example
    ///   water. Pass None for a plain trigger.
    ///
    /// # Returns
    /// The new trigger.
    pub fn create_hull(hull: &str, position: Vec3, o: &Options, world: &World, proxy_type: Option<i32>) -> AreaTrigger {
        created(
            global!("sm.areaTrigger.createHull")
                .call((hull, position, o.rotation, o.filter, &o.user_data, world, proxy_type)),
            o,
        )
    }

    /// Creates a mesh-shaped trigger that moves with a shape, character or harvestable.
    ///
    /// # Arguments
    /// * `host` - the object to attach it to.
    /// * `hull` - the path of the mesh that gives the shape.
    /// * `offset` - the mesh's origin relative to the host.
    /// * `o` - rotation, filter, user data and detection options.
    /// * `proxy_type` - what the trigger acts as, from sm.areaTrigger.areaTriggerProxyType.
    /// * `bone` - the name of the host's bone to follow, for animated characters. Pass "" to
    ///   follow the host itself.
    ///
    /// # Returns
    /// The new trigger.
    pub fn attached_hull(
        host: &impl IntoLua,
        hull: &str,
        offset: Vec3,
        o: &Options,
        proxy_type: Option<i32>,
        bone: &str,
    ) -> AreaTrigger {
        let bone = if bone.is_empty() { None } else { Some(bone) };
        created(
            global!("sm.areaTrigger.createAttachedHull")
                .call((host, hull, offset, o.rotation, o.filter, &o.user_data, proxy_type, bone)),
            o,
        )
    }
}
