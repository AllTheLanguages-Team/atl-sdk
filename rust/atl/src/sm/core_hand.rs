// The core Scrap Mechanic API, continued: plain structs, event structs, multi-result
// methods and the methods that take a callback.
// Copyright (c) 2026 The ATL Team.

use super::*;
use crate::script::FromArgs;

/// A box aligned to the world axes, given by its minimum and maximum corners.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

/// Which faces of a shape or joint other things can be built onto: `positive` for the +x, +y and +z
/// faces and `negative` for the -x, -y and -z faces, with 1 where the face is sticky.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sticky {
    pub positive: Vec3,
    pub negative: Vec3,
}

/// A terrain color as red, green and blue from 0 to 1, as terrain scripts and terrainTile use it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TerrainColor {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// How much of each of the 8 ground materials is at a point of terrain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaterialWeights {
    pub weights: [f64; 8],
}

/// One place to spawn mining loot, as WorldClass::server_on_mining() receives it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MineSpawn {
    pub position: Vec3,
    pub spawn_id: i32,
}

/// How a shape is destroyed: the attack's strength (`attack_level`), and optionally the kind of
/// destruction (an sm.shape.destructionType value) and where it came from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Destruction {
    pub attack_level: i32,
    pub kind: Option<i32>,
    pub position: Option<Vec3>,
    pub normal: Option<Vec3>,
}

/// Facts about an animation: its name, its length in seconds, and whether it loops.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimationInfo {
    pub name: String,
    pub duration: f64,
    pub looping: bool,
}
impl AnimationInfo {
    /// Reads the game's animation info table.
    ///
    /// # Arguments
    /// * `t` - the table with name, duration and looping; nil gives an empty AnimationInfo.
    ///
    /// # Returns
    /// The animation info.
    pub fn from_table(t: &Value) -> AnimationInfo {
        if t.is_nil() {
            return AnimationInfo::default();
        }
        AnimationInfo { name: t.get("name"), duration: t.number("duration"), looping: t.get("looping") }
    }
}

/// An animation that is playing, and how strongly it's blended in (`weight`, from 0 to 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveAnimation {
    pub name: String,
    pub weight: f64,
}

pub(crate) mod detail {
    use super::*;
    /// Reads sticky directions from either two results or one table.
    pub fn to_sticky(r: &[Value]) -> Sticky {
        if r.len() >= 2 {
            return Sticky { positive: r[0].to(), negative: r[1].to() };
        }
        if r.len() == 1 && r[0].is(crate::Type::Table) {
            return Sticky { positive: r[0].get(1), negative: r[0].get(2) };
        }
        Sticky::default()
    }
    /// Reads a bounding box from two results.
    pub fn to_aabb(r: &[Value]) -> Aabb {
        Aabb {
            min: r.first().map(|v| v.to()).unwrap_or_default(),
            max: r.get(1).map(|v| v.to()).unwrap_or_default(),
        }
    }
    /// Result `i` as a number, 0 when missing.
    pub fn num(r: &[Value], i: usize) -> f64 {
        r.get(i).map_or(0.0, |v| v.to_number())
    }
    /// A callback with no arguments, as a method name.
    pub fn unit_callback(mut f: impl FnMut() + 'static) -> String {
        super::bind_callback(move |_: &Value| f())
    }
    /// Binds a cell-loaded callback, or returns nil when none is given.
    pub fn cell_callback(f: Option<CellCallback>) -> Option<String> {
        let mut f = f?;
        Some(super::bind_callback(move |a: &Value| f(a.get(2), a.get(3))))
    }
    /// Binds a voxel callback, or returns nil when none is given.
    pub fn voxel_callback(f: Option<VoxelCallback>) -> Option<String> {
        let mut f = f?;
        Some(super::bind_callback(move |a: &Value| f(a.field(1))))
    }
}

/// Turns a Rust closure into a method name, for game functions that take the name of a method to
/// call later. The method calls the closure with the game's arguments (args.get(1) is the first
/// one). It's
/// freed with the script, like GUI callbacks.
///
/// # Arguments
/// * `f` - the function to call.
///
/// # Returns
/// The method name to pass to the game.
pub fn bind_callback<R: IntoLua>(f: impl FnMut(&Value) -> R + 'static) -> String {
    crate::callback::bind_callback(f).1
}

impl Shape {
    /// Which faces of the shape other things can be built onto.
    ///
    /// # Returns
    /// The sticky faces.
    pub fn sticky(&self) -> Sticky {
        detail::to_sticky(&self.value().method_all("getSticky", ()))
    }

    /// The box the shape covers, in its body's coordinates.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn local_aabb(&self) -> Aabb {
        detail::to_aabb(&self.value().method_all("getLocalAabb", ()))
    }

    /// [server] Destroys the shape, with full details of how.
    ///
    /// # Arguments
    /// * `d` - the attack level, destruction type and where it came from.
    pub fn destroy_with(&self, d: &Destruction) {
        self.method("destroyShape", (d.attack_level, d.kind, d.position, d.normal))
    }
}

impl Body {
    /// The box the body covers, in its own coordinates.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn local_aabb(&self) -> Aabb {
        detail::to_aabb(&self.value().method_all("getLocalAabb", ()))
    }

    /// The box aligned to the world axes that contains the whole body.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn world_aabb(&self) -> Aabb {
        detail::to_aabb(&self.value().method_all("getWorldAabb", ()))
    }
}

impl Joint {
    /// Which faces of the joint other things can be built onto.
    ///
    /// # Returns
    /// The sticky faces.
    pub fn sticky(&self) -> Sticky {
        detail::to_sticky(&self.value().method_all("getSticky", ()))
    }
}

impl Harvestable {
    /// The box aligned to the world axes that contains the harvestable.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn aabb(&self) -> Aabb {
        detail::to_aabb(&self.value().method_all("getAabb", ()))
    }

    /// The box the harvestable covers, in its own coordinates.
    ///
    /// # Returns
    /// The box's minimum and maximum corners.
    pub fn local_aabb(&self) -> Aabb {
        detail::to_aabb(&self.value().method_all("getLocalAabb", ()))
    }
}

/// Connection types between interactables, combinable with |.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Connection(pub i32);
impl Connection {
    pub const NONE: Connection = Connection(0);
    pub const LOGIC: Connection = Connection(1);
    pub const POWER: Connection = Connection(2);
    pub const BEARING: Connection = Connection(4);
    pub const SEATED: Connection = Connection(8);
    pub const PISTON: Connection = Connection(16);
    pub const GASOLINE: Connection = Connection(256);
    pub const ELECTRICITY: Connection = Connection(512);
    pub const WATER: Connection = Connection(1024);
    pub const AMMO: Connection = Connection(2048);

    /// Whether every connection type in `other` is set in this one.
    ///
    /// # Arguments
    /// * `other` - the types to check for, combined with |.
    ///
    /// # Returns
    /// True if all of them are set.
    pub fn contains(self, other: Connection) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for Connection {
    type Output = Connection;
    fn bitor(self, o: Connection) -> Connection {
        Connection(self.0 | o.0)
    }
}
impl IntoLua for Connection {
    fn to_arg(&self) -> crate::Arg<'_> {
        crate::Arg::Number(self.0 as f64)
    }
}
impl FromLua for Connection {
    fn from_lua(v: &Value) -> Self {
        Connection(v.to_number() as i32)
    }
}

/// How a connected bearing steers: its turning speed and angle limit to each side, and whether it's
/// unlocked (free to turn).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SteeringJoint {
    pub left_angle_speed: f64,
    pub right_angle_speed: f64,
    pub left_angle_limit: f64,
    pub right_angle_limit: f64,
    pub unlocked: bool,
}

impl Interactable {
    /// [server] Runs a function when the part is destroyed by damage.
    ///
    /// # Arguments
    /// * `f` - called once, when it's destroyed.
    pub fn on_damage_destruction(&self, f: impl FnMut() + 'static) {
        self.method::<()>("bindDamageDestruction", (detail::unit_callback(f),))
    }

    /// Reads how a connected bearing steers.
    ///
    /// # Arguments
    /// * `joint` - a bearing connected to this part.
    ///
    /// # Returns
    /// Its steering settings.
    pub fn steering_joint(&self, joint: &Joint) -> SteeringJoint {
        let r = self.value().method_all("getSteeringJointSettings", (joint,));
        SteeringJoint {
            left_angle_speed: detail::num(&r, 0),
            right_angle_speed: detail::num(&r, 1),
            left_angle_limit: detail::num(&r, 2),
            right_angle_limit: detail::num(&r, 3),
            unlocked: r.get(4).is_some_and(|v| v.truthy()),
        }
    }
}

impl Character {
    /// The animations playing on the character.
    ///
    /// # Returns
    /// Each animation's name and blend weight.
    pub fn active_animations(&self) -> Vec<ActiveAnimation> {
        let t: Value = self.method("getActiveAnimations", ());
        if !t.is(crate::Type::Table) {
            return Vec::new();
        }
        (1..=t.length())
            .map(|i| {
                let a = t.field(i);
                ActiveAnimation { name: a.get("name"), weight: a.number("weight") }
            })
            .collect()
    }

    /// Facts about one of the character's animations.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// Its name, duration and looping flag.
    pub fn animation_info(&self, name: &str) -> AnimationInfo {
        AnimationInfo::from_table(&self.method("getAnimationInfo", (name,)))
    }

    /// Runs a function when an animation reaches a point.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `time` - the point, in seconds.
    /// * `f` - called when it's reached.
    pub fn on_animation(&self, name: &str, time: f64, f: impl FnMut() + 'static) {
        self.method::<()>("bindAnimationCallback", (name, time, detail::unit_callback(f)))
    }
}

/// A stack of items: which item (`uuid`) and how many (`quantity`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Item {
    pub uuid: Uuid,
    pub quantity: i32,
}
impl Item {
    /// Whether the stack holds nothing.
    ///
    /// # Returns
    /// True for an empty slot.
    pub fn is_empty(&self) -> bool {
        self.quantity <= 0 || self.uuid.is_nil()
    }
}

impl Container {
    /// What's in one slot.
    ///
    /// # Arguments
    /// * `slot` - the slot, starting at 0.
    ///
    /// # Returns
    /// The item and quantity.
    pub fn item(&self, slot: i32) -> Item {
        let t: Value = self.method("getItem", (slot,));
        Item { uuid: t.get("uuid"), quantity: t.number("quantity") as i32 }
    }

    /// Whether several kinds of item would all fit at once.
    ///
    /// # Arguments
    /// * `items` - the items and quantities.
    ///
    /// # Returns
    /// True if they all fit.
    pub fn can_collect_all(&self, items: &[Item]) -> bool {
        let uuids: Vec<Uuid> = items.iter().map(|i| i.uuid).collect();
        let quantities: Vec<i32> = items.iter().map(|i| i.quantity).collect();
        self.method("canCollectAll", (uuids, quantities))
    }

    /// The item in the first slot that isn't empty.
    ///
    /// # Returns
    /// The item and quantity, or an empty stack.
    pub fn first_item(&self) -> Item {
        let t: Value = global!("sm.container.getFirstItem").call((self,));
        if t.is_nil() {
            return Item::default();
        }
        Item { uuid: t.get("uuid"), quantity: t.number("quantity") as i32 }
    }

    /// [server] Runs a function after every transaction that changed this container.
    ///
    /// # Arguments
    /// * `f` - called after each change.
    pub fn on_transaction(&self, f: impl FnMut() + 'static) {
        self.method::<()>("bindOnTransaction", (detail::unit_callback(f),))
    }
}

/// Runs when a cell has loaded.
pub type CellCallback = Box<dyn FnMut(i32, i32)>;
/// Runs when a cell has reloaded, with whether it was active.
pub type ReloadCallback = Box<dyn FnMut(i32, i32, bool)>;
/// Runs when a voxel edit is done, with the engine's result table.
pub type VoxelCallback = Box<dyn FnMut(Value)>;

/// The range of cell coordinates a world covers, from minX to maxX and minY to maxY.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellBounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

/// A voxel terrain material and how dense it is, plus where it was found for the dominantMaterial
/// functions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoxelMaterial {
    pub material: i32,
    pub density: i32,
    pub position: Vec3,
}

/// How dense voxel terrain is at a point, and which way the density increases (`gradient`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeightedDensity {
    pub density: f64,
    pub gradient: Vec3,
}

fn to_voxel_material(r: &[Value]) -> VoxelMaterial {
    VoxelMaterial {
        material: detail::num(r, 0) as i32,
        density: detail::num(r, 1) as i32,
        position: r.get(2).map(|v| v.to()).unwrap_or_default(),
    }
}

impl World {
    /// Which cells the world covers.
    ///
    /// # Returns
    /// The lowest and highest cell coordinates.
    pub fn cell_bounds(&self) -> CellBounds {
        let r = self.value().method_all("getCellBounds", ());
        CellBounds {
            min_x: detail::num(&r, 0) as i32,
            max_x: detail::num(&r, 1) as i32,
            min_y: detail::num(&r, 2) as i32,
            max_y: detail::num(&r, 3) as i32,
        }
    }

    /// [server] Loads a cell, for example before spawning a player there.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `player` - keeps the cell loaded until this player steps into it. Pass &Player::default() for none.
    /// * `on_loaded` - called with the cell's coordinates once it's ready.
    pub fn load_cell(&self, x: i32, y: i32, player: &Player, on_loaded: Option<CellCallback>) {
        self.method("loadCell", (x, y, player, detail::cell_callback(on_loaded)))
    }

    /// Loads a cell and keeps it loaded until the handle is released.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `on_loaded` - called with the cell's coordinates once it's ready.
    ///
    /// # Returns
    /// The handle; release() it to let the cell unload.
    pub fn load_cell_with_handle(&self, x: i32, y: i32, on_loaded: Option<CellCallback>) -> LoadCellHandle {
        self.method("loadCellWithHandle", (x, y, detail::cell_callback(on_loaded)))
    }

    /// [server] Loads a cell's navigation mesh for pathfinding and keeps it loaded until the handle is
    /// released.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `on_loaded` - called with the cell's coordinates once it's ready.
    ///
    /// # Returns
    /// The handle.
    pub fn load_nav_mesh_with_handle(
        &self,
        x: i32,
        y: i32,
        on_loaded: Option<CellCallback>,
    ) -> LoadCellHandle {
        self.method("loadNavMeshWithHandle", (x, y, detail::cell_callback(on_loaded)))
    }

    /// Reloads a cell.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `on_done` - called with the cell's coordinates, and false if the cell wasn't loaded.
    pub fn reload_cell(&self, x: i32, y: i32, on_done: Option<ReloadCallback>) {
        let name = on_done.map(|mut f| {
            bind_callback(move |a: &Value| f(a.get(2), a.get(3), a.field(4).to_number() == 1.0))
        });
        self.method("reloadCell", (x, y, name))
    }

    /// The most common voxel material in a sphere.
    ///
    /// # Arguments
    /// * `position` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    ///
    /// # Returns
    /// The material, its density and a position where it is.
    pub fn dominant_material_in_sphere(&self, position: Vec3, radius: f64) -> VoxelMaterial {
        to_voxel_material(&self.value().method_all("getDominantMaterialInSphere", (position, radius)))
    }

    /// The most common voxel material in a capsule.
    ///
    /// # Arguments
    /// * `position` - the capsule's center.
    /// * `radius` - the capsule's radius, in meters.
    /// * `height` - the capsule's height, in meters.
    ///
    /// # Returns
    /// The material, its density and a position where it is.
    pub fn dominant_material_in_capsule(&self, position: Vec3, radius: f64, height: f64) -> VoxelMaterial {
        to_voxel_material(&self.value().method_all("getDominantMaterialInCapsule", (position, radius, height)))
    }

    /// The voxel material at a point.
    ///
    /// # Arguments
    /// * `world_position` - a point in world space, in meters.
    ///
    /// # Returns
    /// The material and its density.
    pub fn voxel_material_at(&self, world_position: Vec3) -> VoxelMaterial {
        to_voxel_material(&self.value().method_all("getVoxelMaterialFromWorldPosition", (world_position,)))
    }

    /// How dense voxel terrain is at a point, smoothed between voxels.
    ///
    /// # Arguments
    /// * `point` - a point in world space, in meters.
    ///
    /// # Returns
    /// The density and its gradient.
    pub fn weighted_voxel_density_at(&self, point: Vec3) -> WeightedDensity {
        let r = self.value().method_all("getWeightedVoxelDensityInWorldPoint", (point,));
        WeightedDensity { density: detail::num(&r, 0), gradient: r.get(1).map(|v| v.to()).unwrap_or_default() }
    }

    /// [server] Digs out voxel terrain in a sphere.
    ///
    /// # Arguments
    /// * `position` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `filter` - which materials may be removed, from sm.world.voxelFilter. Pass None for all.
    /// * `strength` - how strongly to dig. Pass None for the default.
    /// * `on_done` - called with what was removed: the densities and their average positions.
    pub fn sphere_voxel_density_subtraction(
        &self,
        position: Vec3,
        radius: f64,
        filter: Option<i32>,
        strength: Option<f64>,
        on_done: Option<VoxelCallback>,
    ) {
        self.method(
            "sphereVoxelDensitySubtraction",
            (position, radius, filter, strength, detail::voxel_callback(on_done)),
        )
    }

    /// [server] Digs out voxel terrain along a line.
    ///
    /// # Arguments
    /// * `position` - where the line starts.
    /// * `direction` - the line's direction and length.
    /// * `radius` - how far around the line to dig, in meters.
    /// * `target_density` - the density to dig down to.
    /// * `filter` - which materials may be removed. Pass None for all.
    /// * `destruction_effect` - true to play the digging effect.
    /// * `on_done` - called with what was removed.
    #[allow(clippy::too_many_arguments)]
    pub fn voxel_density_subtraction(
        &self,
        position: Vec3,
        direction: Vec3,
        radius: f64,
        target_density: i32,
        filter: Option<i32>,
        destruction_effect: bool,
        on_done: Option<VoxelCallback>,
    ) {
        self.method(
            "voxelDensitySubtraction",
            (position, direction, radius, target_density, filter, destruction_effect, detail::voxel_callback(on_done)),
        )
    }

    /// [server] Digs out voxel terrain along a line.
    ///
    /// # Arguments
    /// * `position` - where the line starts.
    /// * `direction` - the line's direction and length.
    /// * `radius` - how far around the line to dig, in meters.
    /// * `target_densities` - the density to dig down to.
    /// * `filter` - which materials may be removed. Pass None for all.
    /// * `destruction_effect` - true to play the digging effect.
    /// * `on_done` - called with what was removed.
    #[allow(clippy::too_many_arguments)]
    pub fn voxel_density_subtraction_per_material(
        &self,
        position: Vec3,
        direction: Vec3,
        radius: f64,
        target_densities: &[i32],
        filter: Option<i32>,
        destruction_effect: bool,
        on_done: Option<VoxelCallback>,
    ) {
        self.method(
            "voxelDensitySubtraction",
            (position, direction, radius, target_densities, filter, destruction_effect, detail::voxel_callback(on_done)),
        )
    }
}

/// The largest single game network send in bytes, counting the method name, the data and
/// its framing. A raw string payload costs its length + the method name's length + 14.
pub const NETWORK_PACKET_LIMIT: usize = crate::sys::NETWORK_PACKET_LIMIT;

impl Network {
    /// The largest single network send (NETWORK_PACKET_LIMIT).
    pub const PACKET_LIMIT: usize = NETWORK_PACKET_LIMIT;

    /// [client] Calls a method on the server side. The method receives the data and the sending player.
    ///
    /// # Arguments
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_server(&self, method: &str, data: impl IntoLua) {
        self.method("sendToServer", (method, data))
    }

    /// [server] Calls a method on every client.
    ///
    /// # Arguments
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_clients(&self, method: &str, data: impl IntoLua) {
        self.method("sendToClients", (method, data))
    }

    /// [server] Calls a method on one player's client.
    ///
    /// # Arguments
    /// * `player` - the player whose client receives the call.
    /// * `method` - the method's name.
    /// * `data` - the value passed to it. Pass Value::nil() for nil.
    pub fn send_to_client(&self, player: &Player, method: &str, data: impl IntoLua) {
        self.method("sendToClient", (player, method, data))
    }

    /// [server] Sends data to every client's client_onClientDataUpdate, including players who join
    /// later.
    ///
    /// # Arguments
    /// * `data` - the value to send: any Lua value, such as a table, number or string.
    /// * `channel` - the channel, 1 or 2; each keeps its latest value.
    pub fn set_client_data(&self, data: impl IntoLua, channel: i32) {
        self.method("setClientData", (data, channel))
    }
}

impl Effect {
    /// Sets one of the effect's parameters, such as an engine sound's "rpm".
    ///
    /// # Arguments
    /// * `name` - the parameter's name.
    /// * `value` - the new value.
    pub fn set_parameter(&self, name: &str, value: impl IntoLua) {
        self.method("setParameter", (name, value))
    }

    /// [client] Attaches the effect to an object so it follows it.
    ///
    /// # Arguments
    /// * `host` - a Shape, Interactable, Character or Harvestable.
    /// * `bone` - a bone of the host to follow. Pass "" to follow the host itself.
    pub fn set_host(&self, host: &impl IntoLua, bone: &str) {
        if bone.is_empty() {
            self.method("setHost", (host,))
        } else {
            self.method("setHost", (host, bone))
        }
    }

    /// [client] Reads the camera the effect controls.
    ///
    /// # Returns
    /// The camera's state.
    pub fn camera_data(&self) -> CameraData {
        let t: Value = self.method("getCameraData", ());
        if t.is_nil() {
            return CameraData::default();
        }
        CameraData {
            active: t.get("active"),
            has_blend_in: t.get("hasBlendIn"),
            has_blend_out: t.get("hasBlendOut"),
            position: t.get("cameraPosition"),
            rotation: t.get("cameraRotation"),
            fov: t.number("cameraFov"),
        }
    }
}

/// The camera a camera effect controls: whether it's active, whether it blends in and out, and its
/// position, rotation and field of view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraData {
    pub active: bool,
    pub has_blend_in: bool,
    pub has_blend_out: bool,
    pub position: Vec3,
    pub rotation: Quat,
    pub fov: f64,
}

/// How far the third person and first person cameras are blended toward the tool's views.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraWeights {
    pub third_person: f64,
    pub first_person: f64,
}

impl Tool {
    /// [client] Facts about a third person animation.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// Its name, duration and looping flag.
    pub fn animation_info(&self, name: &str) -> AnimationInfo {
        AnimationInfo::from_table(&self.method("getAnimationInfo", (name,)))
    }

    /// [client] Facts about a first person animation.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// Its name, duration and looping flag.
    pub fn fp_animation_info(&self, name: &str) -> AnimationInfo {
        AnimationInfo::from_table(&self.method("getFpAnimationInfo", (name,)))
    }

    /// [client] How far the cameras are blended toward the tool's views (update_camera(),
    /// update_fp_camera()).
    ///
    /// # Returns
    /// The third and first person weights.
    pub fn camera_weights(&self) -> CameraWeights {
        let r = self.value().method_all("getCameraWeights", ());
        CameraWeights { third_person: detail::num(&r, 0), first_person: detail::num(&r, 1) }
    }
}

impl Storage {
    /// [server] Saves data, to be read again with load() next time the object loads.
    ///
    /// # Arguments
    /// * `data` - the value to save: any Lua value, such as a table, number or string.
    pub fn save(&self, data: &impl IntoLua) {
        self.method("save", (data,))
    }
}

impl Target {
    /// What kind of object it is.
    ///
    /// # Returns
    /// The type's name, such as "Shape", "Character" or "Player", or "nil".
    pub fn kind(&self) -> String {
        if self.is_nil() {
            return String::from("nil");
        }
        global!("type").call((self,))
    }

    /// Whether the object is of a type: `if t.is::<Character>()`.
    ///
    /// # Returns
    /// True if it is.
    pub fn is<T: Object>(&self) -> bool {
        self.kind() == T::LUA_TYPE
    }

    /// The target as a T, after is() has confirmed its type: target.to::<Character>().
    ///
    /// # Returns
    /// The target as a T.
    pub fn to<T: Object>(&self) -> T {
        T::from_value(self.value().clone())
    }
}

/// Whether an AI state has finished, and why (AiState::is_done).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AiDone {
    pub done: bool,
    pub reason: String,
}

impl AiState {
    /// [server] Whether the behaviour has finished, and why.
    ///
    /// # Returns
    /// Done, and the reason, such as "finished" or "failed".
    pub fn is_done(&self) -> AiDone {
        let r = self.value().method_all("isDone", ());
        AiDone {
            done: r.first().is_some_and(|v| v.truthy()),
            reason: r.get(1).map(|v| v.to_lua_string()).unwrap_or_default(),
        }
    }
}

/// A projectile hit, as *_onProjectile callbacks receive it: where it hit and from which direction
/// (`position`, `normal`, `velocity`), how long it flew (`air_time`), what it was (`projectile`,
/// `uuid`, `mass`), who fired it (`shooter`), its `damage`, and any `custom_data` sent with it.
#[derive(Clone, Debug, Default)]
pub struct ProjectileHit {
    pub position: Vec3,
    pub air_time: f64,
    pub velocity: Vec3,
    pub projectile: String,
    pub shooter: Target,
    pub damage: i32,
    pub custom_data: Value,
    pub normal: Vec3,
    pub uuid: Uuid,
    pub mass: f64,
}
impl FromArgs for ProjectileHit {
    fn from_args(a: &Value, i: &mut i32) -> Self {
        let j = *i;
        *i += 10;
        ProjectileHit {
            position: a.get(j),
            air_time: a.field(j + 1).to_number(),
            velocity: a.get(j + 2),
            projectile: a.field(j + 3).to_lua_string(),
            shooter: a.get(j + 4),
            damage: a.field(j + 5).to_number() as i32,
            custom_data: a.field(j + 6),
            normal: a.get(j + 7),
            uuid: a.get(j + 8),
            mass: a.field(j + 9).to_number(),
        }
    }
}

/// A melee hit, as *_onMelee callbacks receive it: where it hit (`position`, `normal`), who
/// attacked (`attacker`), its `damage`, how hard it pushed (`power`) and its `direction`.
#[derive(Clone, Debug, Default)]
pub struct MeleeHit {
    pub position: Vec3,
    pub attacker: Target,
    pub damage: i32,
    pub power: f64,
    pub direction: Vec3,
    pub normal: Vec3,
}
impl FromArgs for MeleeHit {
    fn from_args(a: &Value, i: &mut i32) -> Self {
        let j = *i;
        *i += 6;
        MeleeHit {
            position: a.get(j),
            attacker: a.get(j + 1),
            damage: a.field(j + 2).to_number() as i32,
            power: a.field(j + 3).to_number(),
            direction: a.get(j + 4),
            normal: a.get(j + 5),
        }
    }
}

/// A collision, as *_onCollision callbacks receive it: what was hit (`other`), where (`position`,
/// `normal`), and how fast each side was moving at that point.
#[derive(Clone, Debug, Default)]
pub struct CollisionHit {
    pub other: Target,
    pub position: Vec3,
    pub self_point_velocity: Vec3,
    pub other_point_velocity: Vec3,
    pub normal: Vec3,
}
impl FromArgs for CollisionHit {
    fn from_args(a: &Value, i: &mut i32) -> Self {
        let j = *i;
        *i += 5;
        CollisionHit {
            other: a.get(j),
            position: a.get(j + 1),
            self_point_velocity: a.get(j + 2),
            other_point_velocity: a.get(j + 3),
            normal: a.get(j + 4),
        }
    }
}

/// A projectile hit as WorldClass callbacks receive it: a ProjectileHit plus the object that was
/// hit (`target`).
#[derive(Clone, Debug, Default)]
pub struct WorldProjectileHit {
    pub position: Vec3,
    pub air_time: f64,
    pub velocity: Vec3,
    pub projectile: String,
    pub shooter: Target,
    pub damage: i32,
    pub custom_data: Value,
    pub normal: Vec3,
    pub target: Target,
    pub uuid: Uuid,
}
impl FromArgs for WorldProjectileHit {
    fn from_args(a: &Value, i: &mut i32) -> Self {
        let j = *i;
        let server = a.number("n") - (j - 1) as f64 >= 10.0;
        let mut h = WorldProjectileHit {
            position: a.get(j),
            air_time: a.field(j + 1).to_number(),
            velocity: a.get(j + 2),
            projectile: a.field(j + 3).to_lua_string(),
            shooter: a.get(j + 4),
            damage: a.field(j + 5).to_number() as i32,
            ..Default::default()
        };
        let mut k = j + 6;
        if server {
            h.custom_data = a.field(k);
            k += 1;
        }
        h.normal = a.get(k);
        h.target = a.get(k + 1);
        h.uuid = a.get(k + 2);
        *i = k + 3;
        h
    }
}

/// A melee hit as WorldClass callbacks receive it: a MeleeHit plus the object that was hit
/// (`target`).
#[derive(Clone, Debug, Default)]
pub struct WorldMeleeHit {
    pub position: Vec3,
    pub attacker: Target,
    pub target: Target,
    pub damage: i32,
    pub power: f64,
    pub direction: Vec3,
    pub normal: Vec3,
}
impl FromArgs for WorldMeleeHit {
    fn from_args(a: &Value, i: &mut i32) -> Self {
        let j = *i;
        *i += 7;
        WorldMeleeHit {
            position: a.get(j),
            attacker: a.get(j + 1),
            target: a.get(j + 2),
            damage: a.field(j + 3).to_number() as i32,
            power: a.field(j + 4).to_number(),
            direction: a.get(j + 5),
            normal: a.get(j + 6),
        }
    }
}

/// A collision between two objects as WorldClass callbacks receive it: the two objects (`a`, `b`),
/// where, how fast each was moving at that point, and the contact normal.
#[derive(Clone, Debug, Default)]
pub struct WorldCollision {
    pub a: Target,
    pub b: Target,
    pub position: Vec3,
    pub point_velocity_a: Vec3,
    pub point_velocity_b: Vec3,
    pub normal: Vec3,
}
impl FromArgs for WorldCollision {
    fn from_args(v: &Value, i: &mut i32) -> Self {
        let j = *i;
        *i += 6;
        WorldCollision {
            a: v.get(j),
            b: v.get(j + 1),
            position: v.get(j + 2),
            point_velocity_a: v.get(j + 3),
            point_velocity_b: v.get(j + 4),
            normal: v.get(j + 5),
        }
    }
}

/// Writing to the game log. The info!, warn! and error! macros take format! arguments.
pub mod log {
    use super::*;
    pub use crate::{error, info, warn};

    /// Writes an info line to the log. The info! macro takes format! arguments instead.
    ///
    /// # Arguments
    /// * `message` - the text.
    pub fn info(message: &str) {
        global!("sm.log.info").call::<()>((message,))
    }

    /// Writes a warning to the log. The warn! macro takes format! arguments instead.
    ///
    /// # Arguments
    /// * `message` - the text.
    pub fn warn(message: &str) {
        global!("sm.log.warning").call::<()>((message,))
    }

    /// Writes an error to the log. It doesn't stop the mod. The error! macro takes format! arguments
    /// instead.
    ///
    /// # Arguments
    /// * `message` - the text.
    pub fn error(message: &str) {
        global!("sm.log.error").call::<()>((message,))
    }
}

pub mod gui_core {
    use super::*;

    /// Sets the interaction text shown when looking at something: `gui::interaction("Use", "Toggle")`
    /// shows "[E] Toggle". Call it from client_can_interact().
    ///
    /// # Arguments
    /// * `action` - the input action whose key to show.
    /// * `label` - what pressing it does.
    pub fn interaction(action: &str, label: &str) {
        global!("sm.gui.setInteractionText").call::<()>(("", crate::sm::gui::key_binding(action, true), label))
    }
}

pub mod effect_hand {
    use super::*;

    /// Options for effect::play(): the effect's velocity, rotation, scale and parameters.
    #[derive(Clone, Debug, Default)]
    pub struct PlayOptions {
        pub velocity: Option<Vec3>,
        pub rotation: Option<Quat>,
        pub scale: Option<Vec3>,
        pub parameters: Value,
    }

    /// Creates an effect that follows an object.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    /// * `host` - the Shape, Interactable, Character or Harvestable to follow.
    /// * `bone` - a bone of the host to follow. Pass "" for the host itself.
    ///
    /// # Returns
    /// The effect, not yet playing.
    pub fn create_on(name: &str, host: &impl IntoLua, bone: &str) -> Effect {
        if bone.is_empty() {
            global!("sm.effect.createEffect").call((name, host))
        } else {
            global!("sm.effect.createEffect").call((name, host, bone))
        }
    }

    /// Options for effect::play_hosted(): which bone to follow, the effect's parameters, an axis to
    /// ignore, a start time, an offset and a scale.
    #[derive(Clone, Debug, Default)]
    pub struct HostedOptions {
        pub bone: String,
        pub parameters: Value,
        pub axis: Option<i32>,
        pub start_time: Option<f64>,
        pub offset_position: Option<Vec3>,
        pub offset_rotation: Option<Quat>,
        pub scale: Option<Vec3>,
    }

    /// [client] Plays an effect once that follows an object while it plays.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    /// * `host` - the Shape, Interactable, Character or Harvestable to follow.
    /// * `o` - which bone to follow, parameters, offset and scale.
    pub fn play_hosted(name: &str, host: &impl IntoLua, o: &HostedOptions) {
        let bone = if o.bone.is_empty() { None } else { Some(o.bone.as_str()) };
        global!("sm.effect.playHostedEffect").call::<()>((
            name,
            host,
            bone,
            &o.parameters,
            o.axis,
            o.start_time,
            o.offset_position,
            o.offset_rotation,
            o.scale,
        ))
    }
}

pub mod physics_hand {
    use super::*;

    /// What a raycast hit. `type` says what kind of thing it was ("body", "character",
    /// "terrainSurface", "areaTrigger", ...); `point` and `normal` are in world space, `point_local` and
    /// `normal_local` relative to the thing hit; `fraction` is how far along the ray the hit was, from 0
    /// to 1.
    #[derive(Clone, Debug, Default)]
    pub struct RaycastHit {
        pub kind: String,
        pub point: Vec3,
        pub normal: Vec3,
        pub point_local: Vec3,
        pub normal_local: Vec3,
        pub origin: Vec3,
        pub direction: Vec3,
        pub fraction: f64,
        pub raw: Value,
    }

    /// A lift that was hit, and whether its top was hit.
    #[derive(Clone, Debug, Default)]
    pub struct LiftHit {
        pub lift: Lift,
        pub is_top: bool,
    }
    impl RaycastHit {
        /// Whether the ray hit a kind of thing.
        ///
        /// # Arguments
        /// * `t` - the type, such as "body".
        ///
        /// # Returns
        /// True if the hit is of that type.
        pub fn is(&self, t: &str) -> bool {
            self.kind == t
        }

        /// The shape that was hit.
        ///
        /// # Returns
        /// The shape, or an empty one if the ray hit something else.
        pub fn shape(&self) -> Shape {
            self.raw.method("getShape", ())
        }

        /// The body that was hit.
        ///
        /// # Returns
        /// The body, or an empty one if the ray hit something else.
        pub fn body(&self) -> Body {
            self.raw.method("getBody", ())
        }

        /// The character that was hit.
        ///
        /// # Returns
        /// The character, or an empty one if the ray hit something else.
        pub fn character(&self) -> Character {
            self.raw.method("getCharacter", ())
        }

        /// The harvestable that was hit.
        ///
        /// # Returns
        /// The harvestable, or an empty one if the ray hit something else.
        pub fn harvestable(&self) -> Harvestable {
            self.raw.method("getHarvestable", ())
        }

        /// The joint that was hit.
        ///
        /// # Returns
        /// The joint, or an empty one if the ray hit something else.
        pub fn joint(&self) -> Joint {
            self.raw.method("getJoint", ())
        }

        /// The joint that was hit.
        ///
        /// # Returns
        /// The joint, or an empty one if the ray hit something else.
        pub fn area_trigger(&self) -> AreaTrigger {
            self.raw.method("getAreaTrigger", ())
        }

        /// The lift that was hit.
        ///
        /// # Returns
        /// The lift and whether its top was hit.
        pub fn lift(&self) -> LiftHit {
            let r = self.raw.method_all("getLiftData", ());
            LiftHit {
                lift: r.first().map(|v| v.to()).unwrap_or_default(),
                is_top: r.get(1).is_some_and(|v| v.truthy()),
            }
        }

        /// The material of the terrain asset that was hit, such as a rock.
        ///
        /// # Returns
        /// The material's name.
        pub fn terrain_asset_material(&self) -> String {
            self.raw.method("getTerrainAssetMaterialName", ())
        }
    }

    /// Options for a raycast: a body to ignore (`ignore`) and which kinds of thing to hit (`mask`, from
    /// sm.physics.filter).
    #[derive(Clone, Debug, Default)]
    pub struct RaycastOptions {
        pub ignore: Body,
        pub mask: Option<i32>,
    }

    /// Turns the game's raycast results into a RaycastHit.
    ///
    /// # Arguments
    /// * `r` - the raycast function's results.
    ///
    /// # Returns
    /// The hit, or None on a miss.
    pub fn to_hit(r: &[Value]) -> Option<RaycastHit> {
        if r.len() < 2 || !r[0].truthy() {
            return None;
        }
        let res = &r[1];
        Some(RaycastHit {
            kind: res.get("type"),
            point: res.get("pointWorld"),
            normal: res.get("normalWorld"),
            point_local: res.get("pointLocal"),
            normal_local: res.get("normalLocal"),
            origin: res.get("originWorld"),
            direction: res.get("directionWorld"),
            fraction: res.number("fraction"),
            raw: res.clone(),
        })
    }

    /// Casts a ray between two points and reports the first thing it hits.
    ///
    /// # Arguments
    /// * `from` - where the ray starts.
    /// * `to` - where it ends.
    /// * `o` - a body to ignore and which kinds of thing to hit.
    ///
    /// # Returns
    /// The hit, or None if the ray hit nothing.
    pub fn raycast(from: Vec3, to: Vec3, o: &RaycastOptions) -> Option<RaycastHit> {
        to_hit(&global!("sm.physics.raycast").call_all((from, to, &o.ignore, o.mask)))
    }

    /// Casts a ray that can only hit one body.
    ///
    /// # Arguments
    /// * `from` - where the ray starts.
    /// * `to` - where it ends.
    /// * `target` - the body it can hit.
    ///
    /// # Returns
    /// The hit, or None on a miss.
    pub fn raycast_target(from: Vec3, to: Vec3, target: &Body) -> Option<RaycastHit> {
        to_hit(&global!("sm.physics.raycastTarget").call_all((from, to, target)))
    }

    /// Moves a sphere along a line and reports the first thing it touches.
    ///
    /// # Arguments
    /// * `from` - where the sphere starts.
    /// * `to` - where it ends.
    /// * `radius` - the sphere's radius, in meters.
    /// * `o` - a body to ignore and which kinds of thing to hit.
    ///
    /// # Returns
    /// The hit, or None on a miss.
    pub fn spherecast(from: Vec3, to: Vec3, radius: f64, o: &RaycastOptions) -> Option<RaycastHit> {
        to_hit(&global!("sm.physics.spherecast").call_all((from, to, radius, &o.ignore, o.mask)))
    }

    /// Moves a capsule along a line and reports the first thing it touches.
    ///
    /// # Arguments
    /// * `from` - where the capsule starts.
    /// * `to` - where it ends.
    /// * `radius` - the capsule's radius, in meters.
    /// * `height` - the capsule's height, in meters.
    /// * `o` - a body to ignore and which kinds of thing to hit.
    ///
    /// # Returns
    /// The hit, or None on a miss.
    pub fn capsulecast(from: Vec3, to: Vec3, radius: f64, height: f64, o: &RaycastOptions) -> Option<RaycastHit> {
        to_hit(&global!("sm.physics.capsulecast").call_all((from, to, radius, height, &o.ignore, o.mask)))
    }

    /// What overlaps a volume: the bodies, characters and harvestables in it.
    #[derive(Clone, Debug, Default)]
    pub struct Contacts {
        pub bodies: Vec<Body>,
        pub characters: Vec<Character>,
        pub harvestables: Vec<Harvestable>,
        pub raw: Value,
    }
    fn to_contacts(t: Value) -> Contacts {
        Contacts {
            bodies: t.get("bodies"),
            characters: t.get("characters"),
            harvestables: t.get("harvestables"),
            raw: t,
        }
    }

    /// Finds everything inside a sphere.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `mask` - which kinds of thing to find, from sm.physics.filter. Pass None for all.
    ///
    /// # Returns
    /// The bodies, characters and harvestables inside.
    pub fn sphere_contacts(center: Vec3, radius: f64, mask: Option<i32>) -> Contacts {
        to_contacts(global!("sm.physics.getSphereContacts").call((center, radius, Nil, mask)))
    }

    /// Finds everything inside a box.
    ///
    /// # Arguments
    /// * `center` - the box's center.
    /// * `rotation` - how the box is rotated.
    /// * `half_extents` - half the box's size along x, y and z.
    /// * `world` - the world to search.
    /// * `mask` - which kinds of thing to find. Pass None for all.
    ///
    /// # Returns
    /// The bodies, characters and harvestables inside.
    pub fn box_contacts(center: Vec3, rotation: Quat, half_extents: Vec3, world: &World, mask: Option<i32>) -> Contacts {
        to_contacts(global!("sm.physics.getBoxContacts").call((center, rotation, half_extents, world, mask)))
    }

    /// A cheap raycast that only reports how far the ray got.
    ///
    /// # Arguments
    /// * `start` - where the ray starts.
    /// * `direction` - the ray's direction and full length.
    ///
    /// # Returns
    /// How far it got before a hit, as a fraction of `direction` from 0 to 1, or None on a miss.
    pub fn distance_raycast(start: Vec3, direction: Vec3) -> Option<f64> {
        let r = global!("sm.physics.distanceRaycast").call_all((start, direction));
        if r.len() < 2 || !r[0].truthy() {
            return None;
        }
        Some(r[1].to_number())
    }

    /// The shape of one cast in a multicast batch.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum CastKind {
        #[default]
        Ray,
        Sphere,
    }

    /// One cast in a multicast() batch: a ray or a sphere moved from `from` to `to`, which kinds of
    /// thing it hits (`mask`), and item uuids to ignore.
    #[derive(Clone, Debug, Default)]
    pub struct Cast {
        pub kind: CastKind,
        pub from: Vec3,
        pub to: Vec3,
        pub radius: f64,
        pub mask: Option<i32>,
        pub ignore_uuids: Vec<Uuid>,
    }
    impl Cast {
        /// A ray cast for multicast().
        ///
        /// # Arguments
        /// * `from` - where the ray starts.
        /// * `to` - where it ends.
        /// * `mask` - which kinds of thing to hit. Pass None for all.
        ///
        /// # Returns
        /// The cast.
        pub fn ray(from: Vec3, to: Vec3, mask: Option<i32>) -> Cast {
            Cast { kind: CastKind::Ray, from, to, radius: 0.0, mask, ignore_uuids: Vec::new() }
        }

        /// A sphere cast for multicast().
        ///
        /// # Arguments
        /// * `from` - where the sphere starts.
        /// * `to` - where it ends.
        /// * `radius` - the sphere's radius, in meters.
        /// * `mask` - which kinds of thing to hit. Pass None for all.
        ///
        /// # Returns
        /// The cast.
        pub fn sphere(from: Vec3, to: Vec3, radius: f64, mask: Option<i32>) -> Cast {
            Cast { kind: CastKind::Sphere, from, to, radius, mask, ignore_uuids: Vec::new() }
        }
    }

    /// Runs many ray and sphere casts in one go, which is much faster than casting them one by one.
    ///
    /// # Arguments
    /// * `casts` - the casts to run, made with physics::Cast.
    /// * `world` - the world to cast in. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// One result per cast, in the same order; nothing for a miss.
    pub fn multicast(casts: &[Cast], world: &World) -> Vec<Option<RaycastHit>> {
        let list = Value::table();
        for c in casts {
            let t = Value::table();
            t.set("type", if c.kind == CastKind::Sphere { "sphere" } else { "ray" });
            t.set("startPoint", &c.from).set("endPoint", &c.to);
            if c.kind == CastKind::Sphere {
                t.set("radius", &c.radius);
            }
            if let Some(m) = c.mask {
                t.set("mask", &m);
            }
            if !c.ignore_uuids.is_empty() {
                t.set("ignoreUuids", &c.ignore_uuids);
            }
            list.append(&t);
        }
        let results: Value = global!("sm.physics.multicast").call((&list, world));
        if !results.is(crate::Type::Table) {
            return Vec::new();
        }
        (1..=results.length())
            .map(|i| {
                let pair = results.field(i);
                to_hit(&[pair.field(1), pair.field(2)])
            })
            .collect()
    }

    /// Looks up a raycast filter by name, for a raycast's `mask`. Filters can be combined with |.
    ///
    /// # Arguments
    /// * `name` - a key of sm.physics.filter, such as "dynamicBody", "character" or "all".
    ///
    /// # Returns
    /// The filter's bit value.
    pub fn filter(name: &str) -> i32 {
        global!("sm.physics.filter").get(name)
    }

    /// Settings for an explosion: its destruction `level`, how far it destroys things
    /// (`destruction_radius`) and pushes them (`impulse_radius`), how hard it pushes (`magnitude`), and
    /// which `effect` to play.
    #[derive(Clone, Debug)]
    pub struct ExplosionOptions {
        pub level: i32,
        pub destruction_radius: f64,
        pub impulse_radius: f64,
        pub magnitude: f64,
        pub effect: Option<String>,
    }
    impl Default for ExplosionOptions {
        fn default() -> Self {
            ExplosionOptions { level: 5, destruction_radius: 0.5, impulse_radius: 2.0, magnitude: 20.0, effect: None }
        }
    }

    /// [server] Makes an explosion that damages and pushes what's around it.
    ///
    /// # Arguments
    /// * `position` - where it happens.
    /// * `o` - its strength, reach and effect.
    pub fn explode(position: Vec3, o: &ExplosionOptions) {
        global!("sm.physics.explode").call::<()>((
            position,
            o.level,
            o.destruction_radius,
            o.impulse_radius,
            o.magnitude,
            &o.effect,
        ))
    }
}

pub mod container_hand {
    use super::*;

    /// [server] Runs a function as one container transaction: the Container::collect() and
    /// Container::spend() calls inside it apply together, or not at all.
    ///
    /// # Arguments
    /// * `body` - the function that makes the changes.
    ///
    /// # Returns
    /// False if the transaction couldn't start or didn't apply.
    pub fn transaction(body: impl FnOnce()) -> bool {
        if !global!("sm.container.beginTransaction").call::<bool>(()) {
            return false;
        }
        body();
        global!("sm.container.endTransaction").call(())
    }
}

pub mod storage_hand {
    use super::*;

    /// Saves a value under a key.
    ///
    /// # Arguments
    /// * `key` - the name to save it under. Keys belong to this mod, so they can't clash with other mods.
    /// * `value` - the value to save: any Lua value, such as a table, number or string.
    pub fn save(key: &str, value: &impl IntoLua) {
        global!("sm.storage.save").call::<()>((key, value))
    }

    /// Saves a value under a key and sends it to every client.
    ///
    /// # Arguments
    /// * `key` - the name to save it under. Keys belong to this mod, so they can't clash with other mods.
    /// * `value` - the value to save: any Lua value, such as a table, number or string.
    pub fn save_and_sync(key: &str, value: &impl IntoLua) {
        global!("sm.storage.saveAndSync").call::<()>((key, value))
    }
}
