// The core Scrap Mechanic API: game object types (Shape, Body, Interactable, Character,
// Player, World, ...) and the sm.* namespaces that operate on them.
// Copyright (c) 2026 The ATL Team.

#![allow(clippy::too_many_arguments, clippy::new_ret_no_self)]

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

pub use crate::math::*;
pub use crate::script::{CullingZoneTree, InputBlock};
use crate::value::{FromLua, IntoLua, Nil, Object, Value};
use crate::{global, object};

mod core_hand;
pub use core_hand::*;
mod ai_api;
pub use ai_api::*;
mod client_api;
pub use client_api::*;
mod debug_draw_api;
pub use debug_draw_api::*;
mod gui_api;
pub use gui_api::*;
mod item_api;
pub use item_api::*;
mod render_api;
pub use render_api::*;
mod terrain_api;
pub use terrain_api::*;
mod trigger_api;
pub use trigger_api::*;
mod util_api;
pub use util_api::*;
mod world_api;
pub use world_api::*;

object!(
/// A block or part in the world (Lua's Shape). Every placed thing is a shape; shapes that do
/// something (seats, engines, lights) also have an Interactable, and shapes stuck together form a
/// Body.
pub Shape = "Shape"
);
impl Shape {
    /// The shape's id, unique while the shape exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Which item the shape is.
    ///
    /// # Returns
    /// The item's uuid.
    pub fn uuid(&self) -> Uuid {
        self.method("getShapeUuid", ())
    }

    /// Where the shape is in the world.
    ///
    /// # Returns
    /// The position, in meters.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// How the shape is rotated in the world.
    ///
    /// # Returns
    /// The rotation.
    pub fn world_rotation(&self) -> Quat {
        self.method("getWorldRotation", ())
    }

    /// Where the shape is on its body, in blocks from the body's origin.
    ///
    /// # Returns
    /// The position.
    pub fn local_position(&self) -> Vec3 {
        self.method("getLocalPosition", ())
    }

    /// How the shape is rotated relative to its body.
    ///
    /// # Returns
    /// The rotation.
    pub fn local_rotation(&self) -> Quat {
        self.method("getLocalRotation", ())
    }

    /// How fast the shape is moving.
    ///
    /// # Returns
    /// The velocity, in meters per second.
    pub fn velocity(&self) -> Vec3 {
        self.method("getVelocity", ())
    }

    /// The direction the shape's front faces, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn at(&self) -> Vec3 {
        self.method("getAt", ())
    }

    /// The direction the shape's top faces, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn up(&self) -> Vec3 {
        self.method("getUp", ())
    }

    /// The direction the shape's right side faces, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn right(&self) -> Vec3 {
        self.method("getRight", ())
    }

    /// The shape's local x axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn x_axis(&self) -> Vec3 {
        self.method("getXAxis", ())
    }

    /// The shape's local y axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn y_axis(&self) -> Vec3 {
        self.method("getYAxis", ())
    }

    /// The shape's local z axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn z_axis(&self) -> Vec3 {
        self.method("getZAxis", ())
    }

    /// The shape's size.
    ///
    /// # Returns
    /// Its size along x, y and z, in blocks.
    pub fn bounding_box(&self) -> Vec3 {
        self.method("getBoundingBox", ())
    }

    /// The shape's mass.
    ///
    /// # Returns
    /// The mass, in kilograms.
    pub fn mass(&self) -> f64 {
        self.method("getMass", ())
    }

    /// The shape's physics material, which sets its sounds and effects.
    ///
    /// # Returns
    /// The material's name, such as "Wood" or "Metal".
    pub fn material(&self) -> String {
        self.method("getMaterial", ())
    }

    /// The shape's paint color.
    ///
    /// # Returns
    /// The color.
    pub fn color(&self) -> Color {
        self.method("getColor", ())
    }

    /// [server] Paints the shape.
    ///
    /// # Arguments
    /// * `c` - the new color.
    pub fn set_color(&self, c: Color) {
        self.method("setColor", (c,))
    }

    /// Whether the shape is on fire.
    ///
    /// # Returns
    /// True while it burns.
    pub fn burning(&self) -> bool {
        self.method("getBurning", ())
    }

    /// [server] Sets the shape on fire or puts it out.
    ///
    /// # Arguments
    /// * `b` - true to set it on fire.
    pub fn set_burning(&self, b: bool) {
        self.method("setBurning", (b,))
    }

    /// Converts a point in the world to the shape's own coordinates.
    ///
    /// # Arguments
    /// * `world_point` - the point, in world space.
    ///
    /// # Returns
    /// The point, relative to the shape.
    pub fn transform_point(&self, world_point: Vec3) -> Vec3 {
        self.method("transformPoint", (world_point,))
    }

    /// Converts a direction in the world to the shape's own coordinates.
    ///
    /// # Arguments
    /// * `world_dir` - the direction, in world space.
    ///
    /// # Returns
    /// The direction, relative to the shape.
    pub fn transform_direction(&self, world_dir: Vec3) -> Vec3 {
        self.method("transformDirection", (world_dir,))
    }

    /// Converts a point in the shape's coordinates to the world.
    ///
    /// # Arguments
    /// * `local_point` - the point, relative to the shape.
    ///
    /// # Returns
    /// The point, in world space.
    pub fn transform_local_point(&self, local_point: Vec3) -> Vec3 {
        self.method("transformLocalPoint", (local_point,))
    }

    /// Converts a direction in the shape's coordinates to the world.
    ///
    /// # Arguments
    /// * `local_dir` - the direction, relative to the shape.
    ///
    /// # Returns
    /// The direction, in world space.
    pub fn transform_local_direction(&self, local_dir: Vec3) -> Vec3 {
        self.method("transformLocalDirection", (local_dir,))
    }

    /// [server] The shapes touching this one.
    ///
    /// # Returns
    /// The shapes.
    pub fn neighbours(&self) -> Vec<Shape> {
        self.method("getNeighbours", ())
    }

    /// The shape's position smoothed between physics ticks, for drawing effects that follow it.
    ///
    /// # Returns
    /// The position.
    pub fn interpolated_world_position(&self) -> Vec3 {
        self.method("getInterpolatedWorldPosition", ())
    }

    /// The shape's front direction smoothed between physics ticks.
    ///
    /// # Returns
    /// A unit vector.
    pub fn interpolated_at(&self) -> Vec3 {
        self.method("getInterpolatedAt", ())
    }

    /// The shape's top direction smoothed between physics ticks.
    ///
    /// # Returns
    /// A unit vector.
    pub fn interpolated_up(&self) -> Vec3 {
        self.method("getInterpolatedUp", ())
    }

    /// The shape's right direction smoothed between physics ticks.
    ///
    /// # Returns
    /// A unit vector.
    pub fn interpolated_right(&self) -> Vec3 {
        self.method("getInterpolatedRight", ())
    }

    /// Converts a rotation in the world to one relative to the shape.
    ///
    /// # Arguments
    /// * `world_rotation` - the rotation, in world space.
    ///
    /// # Returns
    /// The rotation, relative to the shape.
    pub fn transform_rotation(&self, world_rotation: Quat) -> Quat {
        self.method("transformRotation", (world_rotation,))
    }

    /// For a block shape: the block nearest to a point in the world.
    ///
    /// # Arguments
    /// * `world_position` - a point in world space, in meters.
    ///
    /// # Returns
    /// The block's position, relative to the shape.
    pub fn closest_block_local_position(&self, world_position: Vec3) -> Vec3 {
        self.method("getClosestBlockLocalPosition", (world_position,))
    }

    /// How well the shape's material floats.
    ///
    /// # Returns
    /// The buoyancy.
    pub fn buoyancy(&self) -> f64 {
        self.method("getBuoyancy", ())
    }

    /// The id of the shape's physics material.
    ///
    /// # Returns
    /// The material id.
    pub fn material_id(&self) -> i32 {
        self.method("getMaterialId", ())
    }

    /// [client] Overrides the shape's physics material.
    ///
    /// # Arguments
    /// * `material` - the material's id.
    pub fn set_physics_material(&self, material: i32) {
        self.method("setPhysicsMaterial", (material,))
    }

    /// Turns the sounds the shape makes when it hits things on or off.
    ///
    /// # Arguments
    /// * `on` - true to play them.
    pub fn set_collision_sound_enabled(&self, on: bool) {
        self.method("setCollisionSoundEnabled", (on,))
    }

    /// Whether the shape is a harvested item, such as a picked crop.
    ///
    /// # Returns
    /// True for a harvested item.
    pub fn is_harvest(&self) -> bool {
        self.method("getIsHarvest", ())
    }

    /// Whether the shape's item stacks in the inventory.
    ///
    /// # Returns
    /// True if it stacks.
    pub fn is_stackable(&self) -> bool {
        self.method("getIsStackable", ())
    }

    /// Whether the shape is weakened and breaks more easily.
    ///
    /// # Returns
    /// True when weakened.
    pub fn compromised(&self) -> bool {
        self.method("getCompromised", ())
    }

    /// [server] Weakens the shape or makes it whole again.
    ///
    /// # Arguments
    /// * `on` - true to weaken it.
    pub fn set_compromised(&self, on: bool) {
        self.method("setCompromised", (on,))
    }

    /// [server] Gives the shape back its default color.
    pub fn remove_color(&self) {
        self.method("removeColor", ())
    }

    /// [client] Makes the shape shake, for visual effect only.
    ///
    /// # Arguments
    /// * `shake` - how strongly it shakes.
    pub fn apply_shake_impulse(&self, shake: f64) {
        self.method("applyShakeImpulse", (shake,))
    }

    /// The shapes of the multi-shape item this shape belongs to.
    ///
    /// # Returns
    /// The shapes.
    pub fn multi_shape_shapes(&self) -> Vec<Shape> {
        self.method("getMultiShapeShapes", ())
    }

    /// Whether the shape is a pipe.
    ///
    /// # Returns
    /// True for a pipe.
    pub fn is_pipe(&self) -> bool {
        self.method("isPipe", ())
    }

    /// Where the pipe connects to other pipes.
    ///
    /// # Arguments
    /// * `direction` - only list the connections in one direction. Pass None for all.
    ///
    /// # Returns
    /// The connection offsets, relative to the shape.
    pub fn pipe_offsets(&self, direction: Option<i32>) -> Vec<Vec3> {
        self.method("getPipeOffsets", (direction,))
    }

    /// [server] The pipes connected to this one.
    ///
    /// # Returns
    /// The pipe shapes.
    pub fn piped_neighbours(&self) -> Vec<Shape> {
        self.method("getPipedNeighbours", ())
    }

    /// Which of the part's containers pipes take items out of, from its shapeset definition.
    ///
    /// # Returns
    /// The container index.
    pub fn output_container_index(&self) -> i32 {
        self.method("getShapeOutputContainerIndex", ())
    }

    /// [server] Destroys the shape.
    ///
    /// # Arguments
    /// * `attack_level` - how strong the attack is; tougher materials need a higher level.
    pub fn destroy(&self, attack_level: i32) {
        self.method("destroyShape", (attack_level,))
    }

    /// [server] Removes some of a block shape's blocks.
    ///
    /// # Arguments
    /// * `local_position` - the corner of the box of blocks to remove, relative to the shape.
    /// * `size` - the box's size, in blocks.
    /// * `d` - how the blocks are destroyed.
    pub fn destroy_block(&self, local_position: Vec3, size: Vec3, d: &Destruction) {
        self.method("destroyBlock", (local_position, size, d.attack_level, d.kind, d.position, d.normal))
    }

    /// [server] Swaps the shape for another item in the same place.
    ///
    /// # Arguments
    /// * `uuid` - the new item's uuid.
    pub fn replace(&self, uuid: Uuid) {
        self.method("replaceShape", (uuid,))
    }
}

object!(
/// A rigid body: shapes stuck directly to each other that move as one (Lua's Body). Bodies joined
/// by joints (bearings, pistons) together make a creation.
pub Body = "Body"
);
impl Body {
    /// The body's id, unique while it exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// [server] The id of the creation the body belongs to: all bodies connected to it by joints.
    ///
    /// # Returns
    /// The creation's id.
    pub fn creation_id(&self) -> i32 {
        self.method("getCreationId", ())
    }

    /// Where the body's origin is in the world.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// The body's center of mass.
    ///
    /// # Returns
    /// The position, in world space.
    pub fn center_of_mass(&self) -> Vec3 {
        self.method("getCenterOfMassPosition", ())
    }

    /// How fast the body is moving.
    ///
    /// # Returns
    /// The velocity, in meters per second.
    pub fn velocity(&self) -> Vec3 {
        self.method("getVelocity", ())
    }

    /// How fast the body is spinning.
    ///
    /// # Returns
    /// The angular velocity, in radians per second around each axis.
    pub fn angular_velocity(&self) -> Vec3 {
        self.method("getAngularVelocity", ())
    }

    /// The body's total mass.
    ///
    /// # Returns
    /// The mass, in kilograms.
    pub fn mass(&self) -> f64 {
        self.method("getMass", ())
    }

    /// The body's shapes.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes(&self) -> Vec<Shape> {
        self.method("getShapes", ())
    }

    /// Every body in the creation this body belongs to.
    ///
    /// # Returns
    /// The bodies.
    pub fn creation_bodies(&self) -> Vec<Body> {
        self.method("getCreationBodies", ())
    }

    /// Every shape in the creation this body belongs to.
    ///
    /// # Returns
    /// The shapes.
    pub fn creation_shapes(&self) -> Vec<Shape> {
        self.method("getCreationShapes", ())
    }

    /// How many shapes the body has.
    ///
    /// # Returns
    /// The count.
    pub fn shape_count(&self) -> i32 {
        self.method("getShapeCount", ())
    }

    /// One of the body's shapes, by position in its list.
    ///
    /// # Arguments
    /// * `index` - its position in the body's list of shapes (see shape_count()).
    ///
    /// # Returns
    /// The shape.
    pub fn shape(&self, index: i32) -> Shape {
        self.method("getShape", (index,))
    }

    /// The body's shapes of one kind.
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes_by_uuid(&self, uuid: Uuid) -> Vec<Shape> {
        self.method("getShapesByUuid", (uuid,))
    }

    /// Whether the body changed (shapes added, removed or painted) after a tick. Compare with
    /// game::current_tick().
    ///
    /// # Arguments
    /// * `tick` - the tick to compare with.
    ///
    /// # Returns
    /// True if it changed since then.
    pub fn has_changed(&self, tick: i32) -> bool {
        self.method("hasChanged", (tick,))
    }

    /// Whether the body is a ghost that nothing collides with.
    ///
    /// # Returns
    /// True for a ghost body.
    pub fn is_ghost(&self) -> bool {
        self.method("isGhost", ())
    }

    /// Whether the body is held by an invisible lift (lifts::create_virtual()).
    ///
    /// # Returns
    /// True while held.
    pub fn is_on_virtual_lift(&self) -> bool {
        self.method("isOnVirtualLift", ())
    }

    /// Whether players may connect things to the body with the connect tool.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_connectable(&self) -> bool {
        self.method("isConnectable", ())
    }

    /// Whether players may pick the body up with a lift.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_liftable(&self) -> bool {
        self.method("isLiftable", ())
    }

    /// Whether the body may become movable when it's knocked loose.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_convertible_to_dynamic(&self) -> bool {
        self.method("isConvertibleToDynamic", ())
    }

    /// [server] Allows or forbids connecting things to the body.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_connectable(&self, v: bool) {
        self.method("setConnectable", (v,))
    }

    /// [server] Allows or forbids lifting the body.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_liftable(&self, v: bool) {
        self.method("setLiftable", (v,))
    }

    /// [server] Allows or forbids the body becoming movable.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_convertible_to_dynamic(&self, v: bool) {
        self.method("setConvertibleToDynamic", (v,))
    }

    /// Whether the body is fixed in place, like a building.
    ///
    /// # Returns
    /// True for a static body.
    pub fn is_static(&self) -> bool {
        self.method("isStatic", ())
    }

    /// Whether the body moves with physics.
    ///
    /// # Returns
    /// True for a dynamic body.
    pub fn is_dynamic(&self) -> bool {
        self.method("isDynamic", ())
    }

    /// Whether the body is on a lift.
    ///
    /// # Returns
    /// True while on a lift.
    pub fn is_on_lift(&self) -> bool {
        self.method("isOnLift", ())
    }

    /// Whether players may build onto the body.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_buildable(&self) -> bool {
        self.method("isBuildable", ())
    }

    /// Whether the body can be damaged and destroyed.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_destructable(&self) -> bool {
        self.method("isDestructable", ())
    }

    /// Whether players may remove the body's shapes.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_erasable(&self) -> bool {
        self.method("isErasable", ())
    }

    /// Whether players may paint the body.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_paintable(&self) -> bool {
        self.method("isPaintable", ())
    }

    /// Whether players may use the body's parts, such as seats and switches.
    ///
    /// # Returns
    /// True if allowed.
    pub fn is_usable(&self) -> bool {
        self.method("isUsable", ())
    }

    /// [server] Allows or forbids building onto the body.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_buildable(&self, v: bool) {
        self.method("setBuildable", (v,))
    }

    /// [server] Allows or forbids damaging the body.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_destructable(&self, v: bool) {
        self.method("setDestructable", (v,))
    }

    /// [server] Allows or forbids removing the body's shapes.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_erasable(&self, v: bool) {
        self.method("setErasable", (v,))
    }

    /// [server] Allows or forbids painting the body.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_paintable(&self, v: bool) {
        self.method("setPaintable", (v,))
    }

    /// [server] Allows or forbids using the body's parts.
    ///
    /// # Arguments
    /// * `v` - true to allow it.
    pub fn set_usable(&self, v: bool) {
        self.method("setUsable", (v,))
    }

    /// Converts a point in the world to the body's coordinates.
    ///
    /// # Arguments
    /// * `world_point` - the point, in world space.
    ///
    /// # Returns
    /// The point, relative to the body.
    pub fn transform_point(&self, world_point: Vec3) -> Vec3 {
        self.method("transformPoint", (world_point,))
    }

    /// Converts a point in the body's coordinates to the world.
    ///
    /// # Arguments
    /// * `local_point` - the point, relative to the body.
    ///
    /// # Returns
    /// The point, in world space.
    pub fn transform_local_point(&self, local_point: Vec3) -> Vec3 {
        self.method("transformLocalPoint", (local_point,))
    }

    /// Converts a point in the world to the body's coordinates.
    ///
    /// # Arguments
    /// * `world_point` - the point, in world space.
    ///
    /// # Returns
    /// The point, relative to the body.
    pub fn transform_world_point(&self, world_point: Vec3) -> Vec3 {
        self.method("transformWorldPoint", (world_point,))
    }

    /// [server] Adds a block to the body.
    ///
    /// # Arguments
    /// * `uuid` - the block's uuid.
    /// * `size` - the block's size, in blocks.
    /// * `local_position` - where its corner goes, relative to the body.
    /// * `force_accept` - true to place it even if it overlaps something.
    ///
    /// # Returns
    /// The new shape.
    pub fn create_block(&self, uuid: Uuid, size: Vec3, local_position: Vec3, force_accept: bool) -> Shape {
        self.method("createBlock", (uuid, size, local_position, force_accept))
    }

    /// [server] Adds a part to the body.
    ///
    /// # Arguments
    /// * `uuid` - the part's uuid.
    /// * `local_position` - where it goes, relative to the body.
    /// * `z_axis` - the direction the part's z axis points.
    /// * `x_axis` - the direction the part's x axis points.
    /// * `force_accept` - true to place it even if it overlaps something.
    ///
    /// # Returns
    /// The new shape.
    pub fn create_part(&self, uuid: Uuid, local_position: Vec3, z_axis: Vec3, x_axis: Vec3, force_accept: bool) -> Shape {
        self.method("createPart", (uuid, local_position, z_axis, x_axis, force_accept))
    }

    /// [server] Adds a wedge to the body.
    ///
    /// # Arguments
    /// * `uuid` - the wedge's uuid.
    /// * `size` - the wedge's size, in blocks.
    /// * `local_position` - where it goes, relative to the body.
    /// * `z_axis` - the direction the wedge's z axis points.
    /// * `x_axis` - the direction the wedge's x axis points.
    /// * `force_accept` - true to place it even if it overlaps something.
    pub fn create_wedge(&self, uuid: Uuid, size: Vec3, local_position: Vec3, z_axis: Vec3, x_axis: Vec3, force_accept: bool) {
        self.method("createWedge", (uuid, size, local_position, z_axis, x_axis, force_accept))
    }

    /// [server] Destroys the whole creation the body belongs to.
    pub fn destroy_creation(&self) {
        self.method("destroyCreation", ())
    }
}

object!(
/// The working side of a part (Lua's Interactable): its connections to other parts, its on/off
/// state and power, its containers, and its seat. Every part that does something has one.
pub Interactable = "Interactable"
);
impl Interactable {
    /// The interactable's id, unique while it exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// The shape the interactable belongs to.
    ///
    /// # Returns
    /// The shape.
    pub fn shape(&self) -> Shape {
        self.method("getShape", ())
    }

    /// The body the interactable's shape is part of.
    ///
    /// # Returns
    /// The body.
    pub fn body(&self) -> Body {
        self.method("getBody", ())
    }

    /// What kind of interactable it is, from its shapeset.
    ///
    /// # Returns
    /// The type, such as "engine", "seat" or "button".
    pub fn kind(&self) -> String {
        self.method("getType", ())
    }

    /// Whether the part is switched on: the value it outputs on logic connections.
    ///
    /// # Returns
    /// True when on.
    pub fn is_active(&self) -> bool {
        self.method("isActive", ())
    }

    /// [server] Switches the part on or off, which connected parts see as its logic output.
    ///
    /// # Arguments
    /// * `on` - true to switch it on.
    pub fn set_active(&self, on: bool) {
        self.method("setActive", (on,))
    }

    /// The power the part outputs, such as a seat's throttle.
    ///
    /// # Returns
    /// The power value.
    pub fn power(&self) -> f64 {
        self.method("getPower", ())
    }

    /// [server] Sets the power the part outputs.
    ///
    /// # Arguments
    /// * `p` - the power value.
    pub fn set_power(&self, p: f64) {
        self.method("setPower", (p,))
    }

    /// The parts connected into this one: its inputs.
    ///
    /// # Arguments
    /// * `filter` - only connections of these kinds. Pass None for all.
    ///
    /// # Returns
    /// The parent interactables.
    pub fn parents(&self, filter: Option<Connection>) -> Vec<Interactable> {
        self.method("getParents", (filter,))
    }

    /// The parts this one is connected to: its outputs.
    ///
    /// # Arguments
    /// * `filter` - only connections of these kinds. Pass None for all.
    ///
    /// # Returns
    /// The child interactables.
    pub fn children(&self, filter: Option<Connection>) -> Vec<Interactable> {
        self.method("getChildren", (filter,))
    }

    /// The one part connected into this one, for parts that accept a single input.
    ///
    /// # Returns
    /// The parent, or an empty one if there isn't exactly one.
    pub fn single_parent(&self) -> Interactable {
        self.method("getSingleParent", ())
    }

    /// [server] Connects this part's output to another part.
    ///
    /// # Arguments
    /// * `child` - the part to connect to.
    ///
    /// # Returns
    /// True if the connection was made.
    pub fn connect(&self, child: &Interactable) -> bool {
        self.method("connect", (child,))
    }

    /// [server] Removes a connection to another part.
    ///
    /// # Arguments
    /// * `child` - the connected part.
    ///
    /// # Returns
    /// True if there was a connection to remove.
    pub fn disconnect(&self, child: &Interactable) -> bool {
        self.method("disconnect", (child,))
    }

    /// [server] Data the part shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the part shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// Whether the part is a seat.
    ///
    /// # Returns
    /// True for a seat.
    pub fn has_seat(&self) -> bool {
        self.method("hasSeat", ())
    }

    /// [client] Shows another frame of the part's animated texture, such as a lit button.
    ///
    /// # Arguments
    /// * `index` - the frame to show, counting from 0 in the texture's frame strip.
    pub fn set_uv_frame_index(&self, index: i32) {
        self.method("setUvFrameIndex", (index,))
    }

    /// [client] Sets how brightly the part's glowing areas glow.
    ///
    /// # Arguments
    /// * `v` - the multiplier; 0 is off, 1 is full.
    pub fn set_glow_multiplier(&self, v: f64) {
        self.method("setGlowMultiplier", (v,))
    }

    /// [client] Turns one of the part's animations on or off.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `on` - true to play it.
    pub fn set_anim_enabled(&self, name: &str, on: bool) {
        self.method("setAnimEnabled", (name, on))
    }

    /// [client] Shows a point in one of the part's animations.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `progress` - how far through it, from 0 to 1.
    pub fn set_anim_progress(&self, name: &str, progress: f64) {
        self.method("setAnimProgress", (name, progress))
    }

    /// [client] Shows or hides part of the part's model.
    ///
    /// # Arguments
    /// * `name` - the sub-mesh's name.
    /// * `visible` - true to show it.
    pub fn set_sub_mesh_visible(&self, name: &str, visible: bool) {
        self.method("setSubMeshVisible", (name, visible))
    }

    /// [server] Removes one of the part's containers.
    ///
    /// # Arguments
    /// * `index` - which container.
    pub fn remove_container(&self, index: i32) {
        self.method("removeContainer", (index,))
    }

    /// How many parts can connect into this one.
    ///
    /// # Returns
    /// The maximum number of inputs.
    pub fn max_parent_count(&self) -> i32 {
        self.method("getMaxParentCount", ())
    }

    /// How many parts this one can connect to.
    ///
    /// # Returns
    /// The maximum number of outputs.
    pub fn max_child_count(&self) -> i32 {
        self.method("getMaxChildCount", ())
    }

    /// Which kinds of connection the part accepts as inputs.
    ///
    /// # Returns
    /// The connection kinds.
    pub fn input_type(&self) -> Connection {
        self.method("getConnectionInputType", ())
    }

    /// Which kinds of connection the part makes as outputs.
    ///
    /// # Returns
    /// The connection kinds.
    pub fn output_type(&self) -> Connection {
        self.method("getConnectionOutputType", ())
    }

    /// Whether the part makes all of some kinds of output connection.
    ///
    /// # Arguments
    /// * `flags` - the connection kinds.
    ///
    /// # Returns
    /// True if it makes all of them.
    pub fn has_output_type(&self, flags: Connection) -> bool {
        self.method("hasOutputType", (flags,))
    }

    /// The color of the part's connection dot.
    ///
    /// # Returns
    /// The color.
    pub fn connection_color(&self) -> Color {
        self.method("getColorNormal", ())
    }

    /// The color of the part's connection dot when highlighted.
    ///
    /// # Returns
    /// The color.
    pub fn connection_highlight_color(&self) -> Color {
        self.method("getColorHighlight", ())
    }

    /// Whether the part changed after a tick. Compare with game::current_tick().
    ///
    /// # Arguments
    /// * `tick` - the tick to compare with.
    ///
    /// # Returns
    /// True if it changed since then.
    pub fn has_changed(&self, tick: i32) -> bool {
        self.method("hasChanged", (tick,))
    }

    /// [client] Data the part shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// [client] Sets the data the part shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// Sets the params of an interactable created from a script.
    ///
    /// # Arguments
    /// * `data` - any Lua value; the interactable's script reads it as its params.
    pub fn set_params(&self, data: &Value) {
        self.method("setParams", (data,))
    }

    /// [server] Data the part keeps while a player carries it.
    ///
    /// # Returns
    /// The data.
    pub fn carry_data(&self) -> Value {
        self.method("getCarryData", ())
    }

    /// [server] Sets the data the part keeps while a player carries it.
    ///
    /// # Arguments
    /// * `data` - any Lua value; it's given back when the part is placed again.
    pub fn set_carry_data(&self, data: &Value) {
        self.method("setCarryData", (data,))
    }

    /// The parts a seat controls from its hotbar.
    ///
    /// # Returns
    /// The parts, in hotbar order.
    pub fn seat_interactables(&self) -> Vec<Interactable> {
        self.method("getSeatInteractables", ())
    }

    /// Presses one of a seat's hotbar slots.
    ///
    /// # Arguments
    /// * `index` - which slot to press, from 0 to 9, as on the seat's hotbar.
    ///
    /// # Returns
    /// True if a part was pressed.
    pub fn press_seat_interactable(&self, index: i32) -> bool {
        self.method("pressSeatInteractable", (index,))
    }

    /// Releases one of a seat's hotbar slots.
    ///
    /// # Arguments
    /// * `index` - which slot to release, from 0 to 9, as on the seat's hotbar.
    ///
    /// # Returns
    /// True if a part was released.
    pub fn release_seat_interactable(&self, index: i32) -> bool {
        self.method("releaseSeatInteractable", (index,))
    }

    /// Whether the seat is a driver's seat that steers.
    ///
    /// # Returns
    /// True for a driver's seat.
    pub fn has_steering(&self) -> bool {
        self.method("hasSteering", ())
    }

    /// The driver's steering input.
    ///
    /// # Returns
    /// -1 for left (A), 1 for right (D), 0 for none.
    pub fn steering_angle(&self) -> f64 {
        self.method("getSteeringAngle", ())
    }

    /// The driver's throttle input.
    ///
    /// # Returns
    /// 1 for forward (W), -1 for back (S), 0 for none.
    pub fn steering_power(&self) -> f64 {
        self.method("getSteeringPower", ())
    }

    /// Whether the driver holds the sprint key.
    ///
    /// # Returns
    /// True while sprint is held.
    pub fn steering_sprint(&self) -> bool {
        self.method("getSteeringSprint", ())
    }

    /// Sets steering flags of the seat.
    ///
    /// # Arguments
    /// * `flags` - the flags to set.
    pub fn set_steering_flag(&self, flags: i32) {
        self.method("setSteeringFlag", (flags,))
    }

    /// Clears steering flags of the seat.
    ///
    /// # Arguments
    /// * `flags` - the flags to clear.
    pub fn unset_steering_flag(&self, flags: i32) {
        self.method("unsetSteeringFlag", (flags,))
    }

    /// [client] For gyro and turret seats: the direction to aim.
    ///
    /// # Arguments
    /// * `direction` - the direction to aim at, in world space.
    pub fn set_gyro_direction(&self, direction: Vec3) {
        self.method("setGyroDirection", (direction,))
    }

    /// [client] For gyro and turret seats: how hard it turns toward the aim.
    ///
    /// # Arguments
    /// * `force` - how hard it turns; higher turns faster.
    pub fn set_gyro_force(&self, force: f64) {
        self.method("setGyroForce", (force,))
    }

    /// [client] For gyro and turret seats: how fast it may turn.
    ///
    /// # Arguments
    /// * `speed` - the maximum speed.
    pub fn set_gyro_max_speed(&self, speed: f64) {
        self.method("setGyroMaxSpeed", (speed,))
    }

    /// [server] Overrides the color of a light part.
    ///
    /// # Arguments
    /// * `c` - the light's new color, used instead of the part's paint color.
    pub fn set_light_override_color(&self, c: Color) {
        self.method("setLightOverrideColor", (c,))
    }

    /// [server] Gives a light part back its own color.
    pub fn clear_light_override_color(&self) {
        self.method("clearLightOverrideColor", ())
    }

    /// How brightly the part's glowing areas glow.
    ///
    /// # Returns
    /// The multiplier.
    pub fn glow_multiplier(&self) -> f64 {
        self.method("getGlowMultiplier", ())
    }

    /// [client] Which frame of its animated texture the part shows.
    ///
    /// # Returns
    /// The frame.
    pub fn uv_frame_index(&self) -> i32 {
        self.method("getUvFrameIndex", ())
    }

    /// [client] How strongly one of the part's poses is applied.
    ///
    /// # Arguments
    /// * `index` - which pose, counting from 0 as in the part's animation file.
    ///
    /// # Returns
    /// The weight, from 0 to 1.
    pub fn pose_weight(&self, index: i32) -> f64 {
        self.method("getPoseWeight", (index,))
    }

    /// [client] Sets how strongly one of the part's poses is applied, such as how far a lever is
    /// pulled.
    ///
    /// # Arguments
    /// * `index` - which pose, counting from 0 as in the part's animation file.
    /// * `weight` - the weight, from 0 to 1.
    pub fn set_pose_weight(&self, index: i32, weight: f64) {
        self.method("setPoseWeight", (index, weight))
    }

    /// [client] Whether the part's model has an animation.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// True if it exists.
    pub fn has_anim(&self, name: &str) -> bool {
        self.method("hasAnim", (name,))
    }

    /// [client] How long one of the part's animations is.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// The length, in seconds.
    pub fn anim_duration(&self, name: &str) -> f64 {
        self.method("getAnimDuration", (name,))
    }

    /// [client] Whether one of the part's animations repeats.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// True if it loops.
    pub fn is_anim_looping(&self, name: &str) -> bool {
        self.method("isAnimLooping", (name,))
    }

    /// Where a bone of the part's model is, relative to the part.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position.
    pub fn local_bone_position(&self, bone: &str) -> Vec3 {
        self.method("getLocalBonePosition", (bone,))
    }

    /// Where a bone of the part's model is in the world.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position.
    pub fn world_bone_position(&self, bone: &str) -> Vec3 {
        self.method("getWorldBonePosition", (bone,))
    }
}

object!(
/// A joint that connects two bodies and lets them move against each other (Lua's Joint): a bearing
/// that turns, a piston that extends, a suspension and so on.
pub Joint = "Joint"
);
impl Joint {
    /// The joint's id, unique while it exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// What kind of joint it is.
    ///
    /// # Returns
    /// The type, such as "bearing" or "piston".
    pub fn kind(&self) -> String {
        self.method("getType", ())
    }

    /// The shape the joint is placed on.
    ///
    /// # Returns
    /// The shape.
    pub fn shape_a(&self) -> Shape {
        self.method("getShapeA", ())
    }

    /// The shape attached to the joint's other side.
    ///
    /// # Returns
    /// The shape, or an empty one if nothing is attached.
    pub fn shape_b(&self) -> Shape {
        self.method("getShapeB", ())
    }

    /// Which item the joint is.
    ///
    /// # Returns
    /// The item's uuid.
    pub fn uuid(&self) -> Uuid {
        self.method("getShapeUuid", ())
    }

    /// Where the joint is in the world.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// How the joint is rotated in the world.
    ///
    /// # Returns
    /// The rotation.
    pub fn world_rotation(&self) -> Quat {
        self.method("getWorldRotation", ())
    }

    /// Where the joint is on its body.
    ///
    /// # Returns
    /// The position.
    pub fn local_position(&self) -> Vec3 {
        self.method("getLocalPosition", ())
    }

    /// How the joint is rotated relative to its body.
    ///
    /// # Returns
    /// The rotation.
    pub fn local_rotation(&self) -> Quat {
        self.method("getLocalRotation", ())
    }

    /// The joint's local x axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn x_axis(&self) -> Vec3 {
        self.method("getXAxis", ())
    }

    /// The joint's local y axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn y_axis(&self) -> Vec3 {
        self.method("getYAxis", ())
    }

    /// The joint's local z axis, in the world.
    ///
    /// # Returns
    /// A unit vector.
    pub fn z_axis(&self) -> Vec3 {
        self.method("getZAxis", ())
    }

    /// The joint's size.
    ///
    /// # Returns
    /// Its size along x, y and z, in blocks.
    pub fn bounding_box(&self) -> Vec3 {
        self.method("getBoundingBox", ())
    }

    /// The joint's paint color.
    ///
    /// # Returns
    /// The color.
    pub fn color(&self) -> Color {
        self.method("getColor", ())
    }

    /// [server] Paints the joint.
    ///
    /// # Arguments
    /// * `c` - the new color.
    pub fn set_color(&self, c: Color) {
        self.method("setColor", (c,))
    }

    /// The shapes of the multi-shape item the joint belongs to.
    ///
    /// # Returns
    /// The shapes.
    pub fn multi_shape_shapes(&self) -> Vec<Shape> {
        self.method("getMultiShapeShapes", ())
    }

    /// The joints of the multi-shape item the joint belongs to.
    ///
    /// # Returns
    /// The joints.
    pub fn multi_shape_joints(&self) -> Vec<Joint> {
        self.method("getMultiShapeJoints", ())
    }

    /// For a bearing: how far it has turned.
    ///
    /// # Returns
    /// The angle, in radians.
    pub fn angle(&self) -> f64 {
        self.method("getAngle", ())
    }

    /// For a bearing: how fast it turns.
    ///
    /// # Returns
    /// The speed, in radians per second.
    pub fn angular_velocity(&self) -> f64 {
        self.method("getAngularVelocity", ())
    }

    /// How fast the joint turns, as a vector along its axis.
    ///
    /// # Returns
    /// The angular velocity.
    pub fn angular_velocity_vector(&self) -> Vec3 {
        self.method("getAngularVelocityVector", ())
    }

    /// How hard the joint's motor pushed during the last tick.
    ///
    /// # Returns
    /// The impulse.
    pub fn applied_impulse(&self) -> f64 {
        self.method("getAppliedImpulse", ())
    }

    /// For a bearing: whether it turns freely.
    ///
    /// # Returns
    /// True if it turns freely.
    pub fn bearing_enabled(&self) -> bool {
        self.method("getBearingEnabled", ())
    }

    /// For a piston: how far it's extended.
    ///
    /// # Returns
    /// The length, in blocks.
    pub fn length(&self) -> f64 {
        self.method("getLength", ())
    }

    /// Whether the joint is reversed, turning or extending the other way.
    ///
    /// # Returns
    /// True if reversed.
    pub fn is_reversed(&self) -> bool {
        self.method("isReversed", ())
    }

    /// [server] Adds a block on the joint's far side.
    ///
    /// # Arguments
    /// * `uuid` - the block's uuid.
    /// * `size` - the block's size, in blocks.
    /// * `local_position` - where its corner goes, relative to the joint.
    /// * `force_create` - true to place it even if it overlaps something.
    pub fn create_block(&self, uuid: Uuid, size: Vec3, local_position: Vec3, force_create: bool) {
        self.method("createBlock", (uuid, size, local_position, force_create))
    }

    /// [server] Adds a part on the joint's far side.
    ///
    /// # Arguments
    /// * `uuid` - the part's uuid.
    /// * `local_position` - where it goes, relative to the joint.
    /// * `z_axis` - the direction the part's z axis points.
    /// * `x_axis` - the direction the part's x axis points.
    /// * `force_create` - true to place it even if it overlaps something.
    pub fn create_part(&self, uuid: Uuid, local_position: Vec3, z_axis: Vec3, x_axis: Vec3, force_create: bool) {
        self.method("createPart", (uuid, local_position, z_axis, x_axis, force_create))
    }

    /// For a bearing: turns it at a steady speed.
    ///
    /// # Arguments
    /// * `velocity` - the speed, in radians per second.
    /// * `max_impulse` - the most force the motor may use.
    pub fn set_motor_velocity(&self, velocity: f64, max_impulse: f64) {
        self.method("setMotorVelocity", (velocity, max_impulse))
    }

    /// For a bearing: turns it to an angle and holds it there.
    ///
    /// # Arguments
    /// * `angle` - the angle, in radians.
    /// * `velocity` - how fast to turn, in radians per second.
    /// * `max_impulse` - the most force the motor may use.
    pub fn set_target_angle(&self, angle: f64, velocity: f64, max_impulse: f64) {
        self.method("setTargetAngle", (angle, velocity, max_impulse))
    }

    /// [server] For a piston: extends or retracts it to a length.
    ///
    /// # Arguments
    /// * `length` - the length, in blocks.
    /// * `velocity` - how fast to move.
    /// * `max_impulse` - the most force it may use.
    pub fn set_target_length(&self, length: f64, velocity: f64, max_impulse: f64) {
        self.method("setTargetLength", (length, velocity, max_impulse))
    }
}

object!(
/// A character in the world (Lua's Character): a player's body, or a creature such as a farmbot.
pub Character = "Character"
);
impl Character {
    /// The character's id, unique while it exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Whether a player controls the character.
    ///
    /// # Returns
    /// True for a player's character.
    pub fn is_player(&self) -> bool {
        self.method("isPlayer", ())
    }

    /// Where the character is.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// [server] Teleports the character.
    ///
    /// # Arguments
    /// * `p` - the new position.
    pub fn set_world_position(&self, p: Vec3) {
        self.method("setWorldPosition", (p,))
    }

    /// How fast the character is moving.
    ///
    /// # Returns
    /// The velocity, in meters per second.
    pub fn velocity(&self) -> Vec3 {
        self.method("getVelocity", ())
    }

    /// The direction the character is looking.
    ///
    /// # Returns
    /// A unit vector.
    pub fn direction(&self) -> Vec3 {
        self.method("getDirection", ())
    }

    /// The character's mass.
    ///
    /// # Returns
    /// The mass, in kilograms.
    pub fn mass(&self) -> f64 {
        self.method("getMass", ())
    }

    /// How tall the character is.
    ///
    /// # Returns
    /// The height, in meters.
    pub fn height(&self) -> f64 {
        self.method("getHeight", ())
    }

    /// How wide the character is.
    ///
    /// # Returns
    /// The radius, in meters.
    pub fn radius(&self) -> f64 {
        self.method("getRadius", ())
    }

    /// The character's color.
    ///
    /// # Returns
    /// The color.
    pub fn color(&self) -> Color {
        self.method("getColor", ())
    }

    /// [server] Paints the character.
    ///
    /// # Arguments
    /// * `c` - the new color.
    pub fn set_color(&self, c: Color) {
        self.method("setColor", (c,))
    }

    /// Whether the character stands on something.
    ///
    /// # Returns
    /// True when on the ground.
    pub fn is_on_ground(&self) -> bool {
        self.method("isOnGround", ())
    }

    /// Whether the character is crouching.
    ///
    /// # Returns
    /// True while crouching.
    pub fn is_crouching(&self) -> bool {
        self.method("isCrouching", ())
    }

    /// Whether the character is sprinting.
    ///
    /// # Returns
    /// True while sprinting.
    pub fn is_sprinting(&self) -> bool {
        self.method("isSprinting", ())
    }

    /// Whether the character is swimming.
    ///
    /// # Returns
    /// True while swimming.
    pub fn is_swimming(&self) -> bool {
        self.method("isSwimming", ())
    }

    /// Whether the character sits in a seat.
    ///
    /// # Returns
    /// True while seated.
    pub fn is_seated(&self) -> bool {
        self.method("isSeated", ())
    }

    /// Whether the character is knocked over, ragdolling.
    ///
    /// # Returns
    /// True while tumbling.
    pub fn is_tumbling(&self) -> bool {
        self.method("isTumbling", ())
    }

    /// Whether the character is downed and needs reviving.
    ///
    /// # Returns
    /// True while downed.
    pub fn is_downed(&self) -> bool {
        self.method("isDowned", ())
    }

    /// [server] Knocks the character over, or lets it get up.
    ///
    /// # Arguments
    /// * `v` - true to knock it over.
    pub fn set_tumbling(&self, v: bool) {
        self.method("setTumbling", (v,))
    }

    /// [server] Downs the character, or revives it.
    ///
    /// # Arguments
    /// * `v` - true to down it.
    pub fn set_downed(&self, v: bool) {
        self.method("setDowned", (v,))
    }

    /// Scales how fast the character moves.
    ///
    /// # Arguments
    /// * `f` - the scale; 1 is normal speed.
    pub fn set_movement_speed_fraction(&self, f: f64) {
        self.method("setMovementSpeedFraction", (f,))
    }

    /// Shows a name above the character's head.
    ///
    /// # Arguments
    /// * `name` - the text to show above the head.
    /// * `color` - the name's color. Pass None for the default.
    pub fn set_name_tag(&self, name: &str, color: Option<Color>) {
        self.method("setNameTag", (name, color))
    }

    /// Which kind of character it is.
    ///
    /// # Returns
    /// The character type's uuid.
    pub fn character_type(&self) -> Uuid {
        self.method("getCharacterType", ())
    }

    /// The direction the character looks, smoothed for drawing.
    ///
    /// # Returns
    /// A unit vector.
    pub fn smooth_view_direction(&self) -> Vec3 {
        self.method("getSmoothViewDirection", ())
    }

    /// Which way the ground under the character faces.
    ///
    /// # Returns
    /// The surface's normal.
    pub fn surface_normal(&self) -> Vec3 {
        self.method("getSurfaceNormal", ())
    }

    /// Whether the character has its default color.
    ///
    /// # Returns
    /// True if it hasn't been painted.
    pub fn is_default_color(&self) -> bool {
        self.method("isDefaultColor", ())
    }

    /// Whether the character is moving.
    ///
    /// # Returns
    /// True while moving.
    pub fn is_moving(&self) -> bool {
        self.method("isMoving", ())
    }

    /// Whether the character is aiming, such as down a gun's sights.
    ///
    /// # Returns
    /// True while aiming.
    pub fn is_aiming(&self) -> bool {
        self.method("isAiming", ())
    }

    /// Whether the character is climbing.
    ///
    /// # Returns
    /// True while climbing.
    pub fn is_climbing(&self) -> bool {
        self.method("isClimbing", ())
    }

    /// Whether the character is climbing a ladder.
    ///
    /// # Returns
    /// True while on a ladder.
    pub fn is_ladder_climbing(&self) -> bool {
        self.method("isLadderClimbing", ())
    }

    /// Whether the character is diving under water.
    ///
    /// # Returns
    /// True while diving.
    pub fn is_diving(&self) -> bool {
        self.method("isDiving", ())
    }

    /// Whether the character is flying.
    ///
    /// # Returns
    /// True while flying.
    pub fn is_flying(&self) -> bool {
        self.method("isFlying", ())
    }

    /// Whether the character is hovering.
    ///
    /// # Returns
    /// True while hovering.
    pub fn is_hovering(&self) -> bool {
        self.method("isHovering", ())
    }

    /// Whether this kind of character can swim.
    ///
    /// # Returns
    /// True if it can swim.
    pub fn can_swim(&self) -> bool {
        self.method("getCanSwim", ())
    }

    /// [server] Makes the character swim or stop swimming.
    ///
    /// # Arguments
    /// * `v` - true to swim.
    pub fn set_swimming(&self, v: bool) {
        self.method("setSwimming", (v,))
    }

    /// [server] Makes the character dive or stop diving.
    ///
    /// # Arguments
    /// * `v` - true to dive.
    pub fn set_diving(&self, v: bool) {
        self.method("setDiving", (v,))
    }

    /// [server] Makes the character climb or stop climbing.
    ///
    /// # Arguments
    /// * `v` - true to climb.
    pub fn set_climbing(&self, v: bool) {
        self.method("setClimbing", (v,))
    }

    /// [server] Makes the character fly or stop flying.
    ///
    /// # Arguments
    /// * `v` - true to fly.
    pub fn set_flying(&self, v: bool) {
        self.method("setFlying", (v,))
    }

    /// [server] Makes the character hover or stop hovering.
    ///
    /// # Arguments
    /// * `v` - true to hover.
    pub fn set_hovering(&self, v: bool) {
        self.method("setHovering", (v,))
    }

    /// [server] Whether the character can't be pushed.
    ///
    /// # Returns
    /// True if it can't be pushed.
    pub fn immovable(&self) -> bool {
        self.method("getImmovable", ())
    }

    /// [server] Stops the character from being pushed, or allows it again.
    ///
    /// # Arguments
    /// * `v` - true to make it immovable.
    pub fn set_immovable(&self, v: bool) {
        self.method("setImmovable", (v,))
    }

    /// How fast the character walks.
    ///
    /// # Returns
    /// The speed, in meters per second.
    pub fn move_speed(&self) -> f64 {
        self.method("getMoveSpeed", ())
    }

    /// How fast the character sprints.
    ///
    /// # Returns
    /// The speed, in meters per second.
    pub fn sprint_speed(&self) -> f64 {
        self.method("getSprintSpeed", ())
    }

    /// How fast the character is moving right now.
    ///
    /// # Returns
    /// The speed, in meters per second.
    pub fn current_movement_speed(&self) -> f64 {
        self.method("getCurrentMovementSpeed", ())
    }

    /// The scale set_movement_speed_fraction() set.
    ///
    /// # Returns
    /// The scale; 1 is normal speed.
    pub fn movement_speed_fraction(&self) -> f64 {
        self.method("getMovementSpeedFraction", ())
    }

    /// How high the character jumps, as a scale.
    ///
    /// # Returns
    /// The scale; 1 is normal.
    pub fn jump_speed_fraction(&self) -> f64 {
        self.method("getJumpSpeedFraction", ())
    }

    /// Scales how high the character jumps.
    ///
    /// # Arguments
    /// * `f` - the scale; 1 is normal.
    pub fn set_jump_speed_fraction(&self, f: f64) {
        self.method("setJumpSpeedFraction", (f,))
    }

    /// How far away AI units can hear the character moving.
    ///
    /// # Returns
    /// The distance, in meters.
    pub fn movement_noise_radius(&self) -> f64 {
        self.method("getCurrentMovementNoiseRadius", ())
    }

    /// Sets the sounds and effects the character makes when it moves, such as footsteps.
    ///
    /// # Arguments
    /// * `effect_set_path` - the effect set file's path.
    pub fn set_movement_effects(&self, effect_set_path: &str) {
        self.method("setMovementEffects", (effect_set_path,))
    }

    /// While tumbling: where the ragdoll body is.
    ///
    /// # Returns
    /// The position.
    pub fn tumbling_world_position(&self) -> Vec3 {
        self.method("getTumblingWorldPosition", ())
    }

    /// While tumbling: how the ragdoll body is rotated.
    ///
    /// # Returns
    /// The rotation.
    pub fn tumbling_world_rotation(&self) -> Quat {
        self.method("getTumblingWorldRotation", ())
    }

    /// While tumbling: how fast the ragdoll body moves.
    ///
    /// # Returns
    /// The velocity.
    pub fn tumbling_linear_velocity(&self) -> Vec3 {
        self.method("getTumblingLinearVelocity", ())
    }

    /// While tumbling: how fast the ragdoll body spins.
    ///
    /// # Returns
    /// The angular velocity.
    pub fn tumbling_angular_velocity(&self) -> Vec3 {
        self.method("getTumblingAngularVelocity", ())
    }

    /// While tumbling: the size of the ragdoll body.
    ///
    /// # Returns
    /// Its size along x, y and z.
    pub fn tumbling_extent(&self) -> Vec3 {
        self.method("getTumblingExtent", ())
    }

    /// Pushes the character's ragdoll body while it's tumbling.
    ///
    /// # Arguments
    /// * `impulse` - the push's direction and strength.
    /// * `offset` - where on the body to push. Pass None for its center.
    pub fn apply_tumbling_impulse(&self, impulse: Vec3, offset: Option<Vec3>) {
        self.method("applyTumblingImpulse", (impulse, offset))
    }

    /// Whether the character plays animations while tumbling.
    ///
    /// # Arguments
    /// * `allow` - true to allow them.
    pub fn set_allow_tumble_animations(&self, allow: bool) {
        self.method("setAllowTumbleAnimations", (allow,))
    }

    /// [server] Data the character shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the character shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// [client] Data the character shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// [client] Sets the data the character shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// Where a bone of the character's third person model is.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position, in world space.
    pub fn tp_bone_position(&self, bone: &str) -> Vec3 {
        self.method("getTpBonePos", (bone,))
    }

    /// How a bone of the character's third person model is rotated.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The rotation.
    pub fn tp_bone_rotation(&self, bone: &str) -> Quat {
        self.method("getTpBoneRot", (bone,))
    }

    /// Shows a frame of one of the character's animations. Call it every frame to play it.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `time` - how far into it, in seconds.
    /// * `weight` - how strongly it's blended in, from 0 to 1. Pass None for full strength.
    /// * `additive` - true to add it on top of other animations instead of blending.
    pub fn update_animation(&self, name: &str, time: f64, weight: Option<f64>, additive: bool) {
        self.method("updateAnimation", (name, time, weight, additive))
    }

    /// Whether an override animation is playing.
    ///
    /// # Returns
    /// True while one plays.
    pub fn has_active_override_animation(&self) -> bool {
        self.method("hasActiveOverrideAnimation", ())
    }

    /// Sets how strongly the walking animations show on the lower and upper body.
    ///
    /// # Arguments
    /// * `lower` - the lower body's weight, from 0 to 1.
    /// * `upper` - the upper body's weight, from 0 to 1.
    pub fn set_movement_weights(&self, lower: f64, upper: f64) {
        self.method("setMovementWeights", (lower, upper))
    }

    /// Removes every function on_animation() added.
    pub fn remove_animation_callbacks(&self) {
        self.method("removeAnimationCallbacks", ())
    }

    /// Whether the character's model has loaded.
    ///
    /// # Returns
    /// True once it's loaded.
    pub fn has_graphics(&self) -> bool {
        self.method("hasGraphics", ())
    }

    /// Whether the character is drawn.
    ///
    /// # Returns
    /// True if visible.
    pub fn is_visible(&self) -> bool {
        self.method("isVisible", ())
    }

    /// Shows or hides the character.
    ///
    /// # Arguments
    /// * `visible` - true to show it.
    pub fn set_visible(&self, visible: bool) {
        self.method("setVisible", (visible,))
    }

    /// Adds a model to the character, such as a held item.
    ///
    /// # Arguments
    /// * `rend` - the renderable's path.
    pub fn add_renderable(&self, rend: &str) {
        self.method("addRenderable", (rend,))
    }

    /// Removes a model add_renderable() added.
    ///
    /// # Arguments
    /// * `rend` - the renderable's path.
    pub fn remove_renderable(&self, rend: &str) {
        self.method("removeRenderable", (rend,))
    }

    /// Replaces all of the character's models.
    ///
    /// # Arguments
    /// * `rends` - the renderable paths.
    pub fn override_renderables(&self, rends: &[String]) {
        self.method("overrideRenderableList", (rends,))
    }

    /// How brightly the character's glowing areas glow.
    ///
    /// # Returns
    /// The multiplier.
    pub fn glow_multiplier(&self) -> f64 {
        self.method("getGlowMultiplier", ())
    }

    /// Sets how brightly the character's glowing areas glow.
    ///
    /// # Arguments
    /// * `v` - the multiplier; 0 is off, 1 is full.
    pub fn set_glow_multiplier(&self, v: f64) {
        self.method("setGlowMultiplier", (v,))
    }

    /// Sets which way is up for the character, for walking on walls or in odd gravity.
    ///
    /// # Arguments
    /// * `up` - the up direction.
    pub fn set_up_direction(&self, up: Vec3) {
        self.method("setUpDirection", (up,))
    }
}

object!(
/// A player in the game (Lua's Player). The player stays the same while their Character can change,
/// for example when they respawn.
pub Player = "Player"
);
impl Player {
    /// The player's id, unique in this game session.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// The player's name, as shown to others.
    ///
    /// # Returns
    /// The name.
    pub fn name(&self) -> String {
        self.method("getName", ())
    }

    /// The player's current character.
    ///
    /// # Returns
    /// The character, or an empty one while they have none, such as while respawning.
    pub fn character(&self) -> Character {
        self.method("getCharacter", ())
    }

    /// Whether the player's character uses the male body.
    ///
    /// # Returns
    /// True for the male body.
    pub fn is_male(&self) -> bool {
        self.method("isMale", ())
    }

    /// Whether the player's character uses the female body.
    ///
    /// # Returns
    /// True for the female body.
    pub fn is_female(&self) -> bool {
        self.method("isFemale", ())
    }

    /// [server] Data the player's script shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the player's script shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// [client] Data the player's script shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// [client] Sets the data the player's script shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// Whether the player is still in the game.
    ///
    /// # Returns
    /// False once they've left.
    pub fn is_active(&self) -> bool {
        self.method("isActive", ())
    }

    /// The tool the player is holding.
    ///
    /// # Returns
    /// The tool's uuid.
    pub fn current_tool_uuid(&self) -> Uuid {
        self.method("getCurrentToolUuid", ())
    }

    /// [server] The clothing item in one of the player's outfit slots.
    ///
    /// # Arguments
    /// * `index` - the outfit slot.
    ///
    /// # Returns
    /// The item's uuid.
    pub fn customization_uuid(&self, index: i32) -> Uuid {
        self.method("getCustomizationUuid", (index,))
    }

    /// [server] Gives the player a character to control, for example after spawning one with
    /// characters::create().
    ///
    /// # Arguments
    /// * `c` - the character to control; usually one made with characters::create().
    pub fn set_character(&self, c: &Character) {
        self.method("setCharacter", (c,))
    }

    /// [server] Sends an event to the player's character script's client_onEvent.
    ///
    /// # Arguments
    /// * `event` - the event's name.
    pub fn send_character_event(&self, event: &str) {
        self.method("sendCharacterEvent", (event,))
    }

    /// [server] The paint color of what the player carries.
    ///
    /// # Returns
    /// The color.
    pub fn carry_color(&self) -> Color {
        self.method("getCarryColor", ())
    }

    /// [server] The data kept with what the player carries.
    ///
    /// # Returns
    /// The data.
    pub fn carry_data(&self) -> Value {
        self.method("getCarryData", ())
    }

    /// [server] Sets the data kept with what the player carries.
    ///
    /// # Arguments
    /// * `t` - any Lua value describing what the player carries.
    pub fn set_carry_data(&self, t: &Value) {
        self.method("setCarryData", (t,))
    }

    /// [server] Places the player's lift, carrying a creation.
    ///
    /// # Arguments
    /// * `creation` - the creation's bodies.
    /// * `position` - where the lift goes.
    /// * `level` - the lift's height.
    /// * `rotation` - the lift's rotation step, from 0 to 3.
    pub fn place_lift(&self, creation: &[Body], position: Vec3, level: i32, rotation: i32) {
        self.method("placeLift", (creation, position, level, rotation))
    }

    /// [server] Removes the player's lift.
    pub fn remove_lift(&self) {
        self.method("removeLift", ())
    }
}

object!(
/// A set of item slots (Lua's Container): an inventory, a chest, a hotbar. Changes on the server go
/// inside container::transaction().
pub Container = "Container"
);
impl Container {
    /// How many slots the container has.
    ///
    /// # Returns
    /// The slot count.
    pub fn size(&self) -> i32 {
        self.method("getSize", ())
    }

    /// Whether every slot is empty.
    ///
    /// # Returns
    /// True when empty.
    pub fn is_empty(&self) -> bool {
        self.method("isEmpty", ())
    }

    /// Whether every slot is in use.
    ///
    /// # Returns
    /// True when full.
    pub fn is_full(&self) -> bool {
        self.method("isFull", ())
    }

    /// Whether some items would fit.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    ///
    /// # Returns
    /// True if they fit.
    pub fn can_collect(&self, item: Uuid, quantity: i32) -> bool {
        self.method("canCollect", (item, quantity))
    }

    /// Whether the container holds enough of an item to take some out.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    ///
    /// # Returns
    /// True if there are enough.
    pub fn can_spend(&self, item: Uuid, quantity: i32) -> bool {
        self.method("canSpend", (item, quantity))
    }

    /// How many of an item the container holds, across all slots.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    ///
    /// # Returns
    /// The total quantity.
    pub fn count(&self, item: Uuid) -> i32 {
        global!("sm.container.totalQuantity").call((self, item))
    }

    /// The most items one slot can hold.
    ///
    /// # Returns
    /// The stack size.
    pub fn max_stack_size(&self) -> i32 {
        self.method("getMaxStackSize", ())
    }

    /// Each kind of item in the container, once.
    ///
    /// # Returns
    /// The item uuids.
    pub fn unique_items(&self) -> Vec<Uuid> {
        global!("sm.container.uniqueItemUuids").call((self,))
    }

    /// The item in each slot, in slot order.
    ///
    /// # Returns
    /// One uuid per slot; nil uuids for empty slots.
    pub fn item_uuids(&self) -> Vec<Uuid> {
        global!("sm.container.itemUuid").call((self,))
    }

    /// How many items each slot holds, in slot order.
    ///
    /// # Returns
    /// One quantity per slot.
    pub fn quantities(&self) -> Vec<i32> {
        global!("sm.container.quantity").call((self,))
    }

    /// A number that goes up every time the container changes, for noticing changes.
    ///
    /// # Returns
    /// The revision.
    pub fn revision(&self) -> i32 {
        self.method("getRevision", ())
    }

    /// [server] Whether the container changed after a tick. Compare with game::current_tick().
    ///
    /// # Arguments
    /// * `tick` - the tick to compare with.
    ///
    /// # Returns
    /// True if it changed since then.
    pub fn has_changed(&self, tick: i32) -> bool {
        self.method("hasChanged", (tick,))
    }

    /// [server] Whether items can be put in.
    ///
    /// # Returns
    /// True if allowed.
    pub fn allow_collect(&self) -> bool {
        self.method("getAllowCollect", ())
    }

    /// [server] Whether items can be taken out.
    ///
    /// # Returns
    /// True if allowed.
    pub fn allow_spend(&self) -> bool {
        self.method("getAllowSpend", ())
    }

    /// [server] Moves everything in the container into a player's hands.
    ///
    /// # Arguments
    /// * `player` - the player whose hands the items go into.
    /// * `color` - the paint color of what they carry.
    pub fn move_all_to_carry(&self, player: &Player, color: Color) {
        global!("sm.container.moveAllToCarryContainer").call((self, player, color))
    }

    /// [server] Puts items in. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    /// * `must_collect_all` - true to put in nothing unless all of them fit.
    ///
    /// # Returns
    /// How many were put in.
    pub fn collect(&self, item: Uuid, quantity: i32, must_collect_all: bool) -> i32 {
        self.method("collect", (item, quantity, must_collect_all))
    }

    /// [server] Takes items out. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    /// * `must_spend_all` - true to take nothing unless there are enough.
    ///
    /// # Returns
    /// How many were taken.
    pub fn spend(&self, item: Uuid, quantity: i32, must_spend_all: bool) -> i32 {
        global!("sm.container.spend").call((self, item, quantity, must_spend_all))
    }

    /// [server] Puts items into one slot. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `slot` - the slot, counting from 0.
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    /// * `must_collect_all` - true to put in nothing unless all of them fit.
    ///
    /// # Returns
    /// How many were put in.
    pub fn collect_to_slot(&self, slot: i32, item: Uuid, quantity: i32, must_collect_all: bool) -> i32 {
        global!("sm.container.collectToSlot").call((self, slot, item, quantity, must_collect_all))
    }

    /// [server] Takes items out of one slot. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `slot` - the slot, counting from 0.
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    /// * `must_spend_all` - true to take nothing unless there are enough.
    ///
    /// # Returns
    /// How many were taken.
    pub fn spend_from_slot(&self, slot: i32, item: Uuid, quantity: i32, must_spend_all: bool) -> i32 {
        global!("sm.container.spendFromSlot").call((self, slot, item, quantity, must_spend_all))
    }

    /// [server] Swaps a slot with a slot of another container. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `other` - the other container.
    /// * `from_slot` - the slot in this container.
    /// * `to_slot` - the slot in the other container.
    ///
    /// # Returns
    /// True if the swap happened.
    pub fn swap(&self, other: &Container, from_slot: i32, to_slot: i32) -> bool {
        global!("sm.container.swap").call((self, other, from_slot, to_slot))
    }

    /// [server] Moves everything to another container. Call it inside container::transaction().
    ///
    /// # Arguments
    /// * `other` - the container to move to.
    pub fn move_all_to(&self, other: &Container) {
        global!("sm.container.moveAll").call((self, other))
    }

    /// [server] Sets one slot directly, outside a transaction.
    ///
    /// # Arguments
    /// * `slot` - the slot, counting from 0.
    /// * `item` - the item's uuid.
    /// * `quantity` - how many.
    ///
    /// # Returns
    /// True if it worked.
    pub fn set_item(&self, slot: i32, item: Uuid, quantity: i32) -> bool {
        self.method("setItem", (slot, item, quantity))
    }

    /// [server] Empties every slot.
    pub fn clear(&self) {
        self.method("clear", ())
    }

    /// [server] Changes how many slots the container has.
    ///
    /// # Arguments
    /// * `size` - the new slot count.
    /// * `stack_size` - the new most items per slot. Pass None to keep it.
    pub fn resize(&self, size: i32, stack_size: Option<i32>) {
        self.method("resize", (size, stack_size))
    }

    /// [server] Allows or forbids putting items in.
    ///
    /// # Arguments
    /// * `allow` - true to allow it.
    pub fn set_allow_collect(&self, allow: bool) {
        self.method("setAllowCollect", (allow,))
    }

    /// [server] Allows or forbids taking items out.
    ///
    /// # Arguments
    /// * `allow` - true to allow it.
    pub fn set_allow_spend(&self, allow: bool) {
        self.method("setAllowSpend", (allow,))
    }

    /// [server] Only lets some items be put in.
    ///
    /// # Arguments
    /// * `allowed` - the items allowed; empty to allow anything.
    pub fn set_filters(&self, allowed: &[Uuid]) {
        self.method("setFilters", (allowed,))
    }
}

object!(
/// A world: its terrain, its cells and everything in them (Lua's World). A game can have several,
/// each run by its own WorldClass script.
pub World = "World"
);
impl World {
    /// The world's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Whether the world is indoors, such as a building interior with no sky.
    ///
    /// # Returns
    /// True for an indoor world.
    pub fn is_indoor(&self) -> bool {
        self.method("isIndoor", ())
    }

    /// [server] Destroys the world.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }

    /// Whether a cell is inside the world.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    ///
    /// # Returns
    /// True if it's inside.
    pub fn is_cell_in_bounds(&self, x: i32, y: i32) -> bool {
        self.method("isCellInBounds", (x, y))
    }

    /// [server] Whether a cell is loaded on the server.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    ///
    /// # Returns
    /// True if loaded.
    pub fn is_cell_loaded_server(&self, x: i32, y: i32) -> bool {
        self.method("isCellLoadedServer", (x, y))
    }

    /// [client] Whether a cell is loaded on this client.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    ///
    /// # Returns
    /// True if loaded.
    pub fn is_cell_loaded_client(&self, x: i32, y: i32) -> bool {
        self.method("isCellLoadedClient", (x, y))
    }

    /// Sets the data the terrain script's create() receives.
    ///
    /// # Arguments
    /// * `data` - any Lua value; the terrain script's create() receives it as its data.
    pub fn set_terrain_script_data(&self, data: &Value) {
        self.method("setTerrainScriptData", (data,))
    }

    /// Which zone a position is in.
    ///
    /// # Arguments
    /// * `position` - a point in world space, in meters.
    ///
    /// # Returns
    /// The zone's id, or nil if none.
    pub fn zone_id(&self, position: Vec3) -> Value {
        self.method("getZoneId", (position,))
    }

    /// [server] Overrides the color of every light in the world.
    ///
    /// # Arguments
    /// * `c` - the color every light uses instead of its own.
    pub fn set_light_color_override(&self, c: Color) {
        self.method("setLightColorOverride", (c,))
    }

    /// [server] Gives every light in the world back its own color.
    pub fn clear_light_color_override(&self) {
        self.method("clearLightColorOverride", ())
    }

    /// Whether a point is free of voxel terrain, seen from another point.
    ///
    /// # Arguments
    /// * `reference_position` - the point to look from.
    /// * `test_position` - the point to check.
    ///
    /// # Returns
    /// True if it's clear.
    pub fn is_voxel_terrain_point_clear(&self, reference_position: Vec3, test_position: Vec3) -> bool {
        self.method("isVoxelTerrainPointClear", (reference_position, test_position))
    }

    /// [server] Adds voxel terrain in a sphere.
    ///
    /// # Arguments
    /// * `position` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `material` - the material to add.
    /// * `player` - the player doing it, if any.
    pub fn sphere_voxel_density_addition(&self, position: Vec3, radius: f64, material: i32, player: &Player) {
        self.method("sphereVoxelDensityAddition", (position, radius, material, player))
    }

    /// [server] Adds voxel terrain out from a surface.
    ///
    /// # Arguments
    /// * `position` - where to add it.
    /// * `surface_normal` - the direction the surface faces.
    /// * `max_distance` - how far out to add it, in meters.
    /// * `target_density` - the density to fill up to.
    /// * `material` - the material to add.
    /// * `filter` - which materials may be changed. Pass None for all.
    /// * `player` - the player doing it, if any.
    pub fn voxel_density_addition(&self, position: Vec3, surface_normal: Vec3, max_distance: f64, target_density: i32, material: i32, filter: Option<i32>, player: &Player) {
        self.method("voxelDensityAddition", (position, surface_normal, max_distance, target_density, material, filter, player))
    }

    /// [server] Sets what loot mining drops in this world (see WorldClass::server_on_mining()).
    ///
    /// # Arguments
    /// * `config` - the mining config table.
    pub fn set_mining_config(&self, config: &Value) {
        self.method("setMiningConfig", (config,))
    }
}

object!(
/// Something placed by the world rather than built by players (Lua's Harvestable): trees, rocks,
/// plants, and kinematics, which are harvestables a script can move.
pub Harvestable = "Harvestable"
);
impl Harvestable {
    /// The harvestable's id, unique while it exists.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Which kind of harvestable it is.
    ///
    /// # Returns
    /// Its uuid.
    pub fn uuid(&self) -> Uuid {
        self.method("getUuid", ())
    }

    /// The harvestable's name, from its definition.
    ///
    /// # Returns
    /// The name.
    pub fn name(&self) -> String {
        self.method("getName", ())
    }

    /// The harvestable's type, from its definition.
    ///
    /// # Returns
    /// The type.
    pub fn kind(&self) -> String {
        self.method("getType", ())
    }

    /// Where the harvestable is.
    ///
    /// # Returns
    /// The position.
    pub fn position(&self) -> Vec3 {
        self.method("getPosition", ())
    }

    /// How the harvestable is rotated.
    ///
    /// # Returns
    /// The rotation.
    pub fn rotation(&self) -> Quat {
        self.method("getRotation", ())
    }

    /// How the harvestable is scaled.
    ///
    /// # Returns
    /// The scale along x, y and z.
    pub fn scale(&self) -> Vec3 {
        self.method("getScale", ())
    }

    /// The harvestable's color.
    ///
    /// # Returns
    /// The color.
    pub fn color(&self) -> Color {
        self.method("getColor", ())
    }

    /// Paints the harvestable.
    ///
    /// # Arguments
    /// * `c` - the new color.
    pub fn set_color(&self, c: Color) {
        self.method("setColor", (c,))
    }

    /// [server] Destroys the harvestable.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }

    /// The world the harvestable is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }

    /// Moves a kinematic harvestable.
    ///
    /// # Arguments
    /// * `p` - the new position.
    pub fn set_position(&self, p: Vec3) {
        self.method("setPosition", (p,))
    }

    /// Rotates a kinematic harvestable.
    ///
    /// # Arguments
    /// * `q` - the new rotation.
    pub fn set_rotation(&self, q: Quat) {
        self.method("setRotation", (q,))
    }

    /// How fast the harvestable is moving.
    ///
    /// # Returns
    /// The velocity.
    pub fn velocity(&self) -> Vec3 {
        self.method("getVelocity", ())
    }

    /// How fast the harvestable is spinning.
    ///
    /// # Returns
    /// The angular velocity.
    pub fn angular_velocity(&self) -> Vec3 {
        self.method("getAngularVelocity", ())
    }

    /// The harvestable's mass.
    ///
    /// # Returns
    /// The mass, in kilograms.
    pub fn mass(&self) -> f64 {
        self.method("getMass", ())
    }

    /// The harvestable's physics material.
    ///
    /// # Returns
    /// The material's name.
    pub fn material(&self) -> String {
        self.method("getMaterial", ())
    }

    /// The id of the harvestable's physics material.
    ///
    /// # Returns
    /// The material id.
    pub fn material_id(&self) -> i32 {
        self.method("getMaterialId", ())
    }

    /// Converts a point in the world to the harvestable's coordinates.
    ///
    /// # Arguments
    /// * `world_point` - the point, in world space.
    ///
    /// # Returns
    /// The point, relative to the harvestable.
    pub fn transform_point(&self, world_point: Vec3) -> Vec3 {
        self.method("transformPoint", (world_point,))
    }

    /// Converts a point in the harvestable's coordinates to the world.
    ///
    /// # Arguments
    /// * `local_point` - the point, relative to the harvestable.
    ///
    /// # Returns
    /// The point, in world space.
    pub fn transform_local_point(&self, local_point: Vec3) -> Vec3 {
        self.method("transformLocalPoint", (local_point,))
    }

    /// Converts a direction in the world to the harvestable's coordinates.
    ///
    /// # Arguments
    /// * `world_dir` - the direction, in world space.
    ///
    /// # Returns
    /// The direction, relative to the harvestable.
    pub fn transform_direction(&self, world_dir: Vec3) -> Vec3 {
        self.method("transformDirection", (world_dir,))
    }

    /// Whether the harvestable is a kinematic, one a script can move.
    ///
    /// # Returns
    /// True for a kinematic.
    pub fn is_kinematic(&self) -> bool {
        self.method("isKinematic", ())
    }

    /// Whether a kinematic was placed by its cell, rather than created by a script.
    ///
    /// # Returns
    /// True if the cell placed it.
    pub fn is_cell_kinematic(&self) -> bool {
        self.method("isCellKinematic", ())
    }

    /// A number that identifies a kinematic across reloads, for finding it again with
    /// harvestables::by_initial_hash().
    ///
    /// # Returns
    /// The hash.
    pub fn initial_hash(&self) -> f64 {
        self.method("getInitialHash", ())
    }

    /// The script data from the harvestable's definition.
    ///
    /// # Returns
    /// The data table.
    pub fn data(&self) -> Value {
        self.method("getData", ())
    }

    /// [server] Sets the params of a harvestable created from a script.
    ///
    /// # Arguments
    /// * `data` - any Lua value; the harvestable's script reads it as its params.
    pub fn set_params(&self, data: &Value) {
        self.method("setParams", (data,))
    }

    /// [server] Data the harvestable shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the harvestable shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// [client] Data the harvestable shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// [client] Sets the data the harvestable shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// Whether the harvestable has a seat.
    ///
    /// # Returns
    /// True if it has one.
    pub fn has_seat(&self) -> bool {
        self.method("hasSeat", ())
    }

    /// [client] Makes the harvestable shake, for visual effect only, such as a tree being hit.
    ///
    /// # Arguments
    /// * `shake` - how strongly it shakes.
    pub fn apply_shake_impulse(&self, shake: f64) {
        self.method("applyShakeImpulse", (shake,))
    }

    /// [client] Which frame of its animated texture the harvestable shows.
    ///
    /// # Returns
    /// The frame.
    pub fn uv_frame_index(&self) -> i32 {
        self.method("getUvFrameIndex", ())
    }

    /// [client] Shows another frame of the harvestable's animated texture.
    ///
    /// # Arguments
    /// * `index` - the frame to show, counting from 0 in the texture's frame strip.
    pub fn set_uv_frame_index(&self, index: i32) {
        self.method("setUvFrameIndex", (index,))
    }

    /// [client] How strongly one of the harvestable's poses is applied.
    ///
    /// # Arguments
    /// * `index` - which pose, counting from 0 as in the harvestable's animation file.
    ///
    /// # Returns
    /// The weight, from 0 to 1.
    pub fn pose_weight(&self, index: i32) -> f64 {
        self.method("getPoseWeight", (index,))
    }

    /// [client] Sets how strongly one of the harvestable's poses is applied, such as how grown a crop
    /// looks.
    ///
    /// # Arguments
    /// * `index` - which pose, counting from 0 as in the harvestable's animation file.
    /// * `weight` - the weight, from 0 to 1.
    pub fn set_pose_weight(&self, index: i32, weight: f64) {
        self.method("setPoseWeight", (index, weight))
    }

    /// [client] Shows or hides part of the harvestable's model.
    ///
    /// # Arguments
    /// * `name` - the sub-mesh's name.
    /// * `visible` - true to show it.
    pub fn set_sub_mesh_visible(&self, name: &str, visible: bool) {
        self.method("setSubMeshVisible", (name, visible))
    }

    /// [client] Shows or hides the harvestable's whole model.
    ///
    /// # Arguments
    /// * `visible` - true to show it.
    pub fn set_all_sub_mesh_visible(&self, visible: bool) {
        self.method("setAllSubMeshVisible", (visible,))
    }
}

object!(
/// A script's link between its server and client sides (`self.network`): call methods on the other
/// side, and keep data synced to clients.
pub Network = "Network"
);
impl Network {
}

object!(
/// A visual or sound effect (Lua's Effect), such as sparks, smoke or an engine sound. Create one
/// with sm::effect, then start() it.
pub Effect = "Effect"
);
impl Effect {
    /// Starts playing the effect.
    pub fn start(&self) {
        self.method("start", ())
    }

    /// Stops the effect, letting it fade out.
    pub fn stop(&self) {
        self.method("stop", ())
    }

    /// Stops the effect at once.
    pub fn stop_immediate(&self) {
        self.method("stopImmediate", ())
    }

    /// Destroys the effect.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }

    /// Whether the effect is playing.
    ///
    /// # Returns
    /// True while it plays.
    pub fn is_playing(&self) -> bool {
        self.method("isPlaying", ())
    }

    /// Whether the effect has finished.
    ///
    /// # Returns
    /// True once it's done.
    pub fn is_done(&self) -> bool {
        self.method("isDone", ())
    }

    /// Moves the effect.
    ///
    /// # Arguments
    /// * `p` - the new position.
    pub fn set_position(&self, p: Vec3) {
        self.method("setPosition", (p,))
    }

    /// Rotates the effect.
    ///
    /// # Arguments
    /// * `q` - the new rotation.
    pub fn set_rotation(&self, q: Quat) {
        self.method("setRotation", (q,))
    }

    /// Sets how fast the effect moves, for sounds that should sound like they're moving.
    ///
    /// # Arguments
    /// * `v` - its velocity, in meters per second.
    pub fn set_velocity(&self, v: Vec3) {
        self.method("setVelocity", (v,))
    }

    /// Scales the effect.
    ///
    /// # Arguments
    /// * `s` - the scale along x, y and z.
    pub fn set_scale(&self, s: Vec3) {
        self.method("setScale", (s,))
    }

    /// Moves the effect relative to the object it's attached to.
    ///
    /// # Arguments
    /// * `p` - the offset from the host, in the host's local space.
    pub fn set_offset_position(&self, p: Vec3) {
        self.method("setOffsetPosition", (p,))
    }

    /// Rotates the effect relative to the object it's attached to.
    ///
    /// # Arguments
    /// * `q` - the rotation offset.
    pub fn set_offset_rotation(&self, q: Quat) {
        self.method("setOffsetRotation", (q,))
    }

    /// Whether the effect starts again by itself when it finishes.
    ///
    /// # Arguments
    /// * `on` - true to repeat it.
    pub fn set_auto_play(&self, on: bool) {
        self.method("setAutoPlay", (on,))
    }

    /// The effect's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// [client] Where the effect is in the world.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// Plays the effect only when the camera is near enough.
    ///
    /// # Arguments
    /// * `start_distance` - it starts when the camera comes within this distance, in meters.
    /// * `stop_distance` - it stops when the camera goes beyond this distance, in meters.
    pub fn set_start_stop_distance(&self, start_distance: f64, stop_distance: f64) {
        self.method("setStartStopDistance", (start_distance, stop_distance))
    }

    /// [client] Whether the effect is attached to an object.
    ///
    /// # Returns
    /// True if attached.
    pub fn has_host(&self) -> bool {
        self.method("hasHost", ())
    }

    /// [client] Detaches the effect from its object.
    pub fn detach(&self) {
        self.method("detach", ())
    }

    /// [client] Whether the effect keeps playing when its object is destroyed, instead of being
    /// destroyed with it.
    ///
    /// # Arguments
    /// * `detach` - true to keep it playing.
    pub fn set_detach_on_host_destroy(&self, detach: bool) {
        self.method("setDetachOnHostDestroy", (detach,))
    }

    /// [client] Makes an attached effect ignore one axis of its object's rotation.
    ///
    /// # Arguments
    /// * `axis` - the axis, from sm.effect.axis.
    pub fn set_host_axis_ignore(&self, axis: i32) {
        self.method("setHostAxisIgnore", (axis,))
    }

    /// [client] Sets which world the effect plays in.
    ///
    /// # Arguments
    /// * `w` - the world to play it in.
    pub fn set_world(&self, w: &World) {
        self.method("setWorld", (w,))
    }

    /// [client] Plays the effect in every world, for sounds that should be heard everywhere.
    pub fn set_world_any(&self) {
        self.method("setWorldAny", ())
    }

    /// [client] Plays the effect only at some times of day.
    ///
    /// # Arguments
    /// * `enabled` - true to use the time window.
    /// * `start_time` - when it starts, as a fraction of the day from 0 to 1.
    /// * `end_time` - when it stops, as a fraction of the day from 0 to 1.
    /// * `inverse` - true to play outside the window instead.
    pub fn set_time_of_day(&self, enabled: bool, start_time: f64, end_time: f64, inverse: bool) {
        self.method("setTimeOfDay", (enabled, start_time, end_time, inverse))
    }

    /// [client] For held sounds: whether the sound is playing its ending.
    ///
    /// # Returns
    /// True while it's ending.
    pub fn is_break_sustaining(&self) -> bool {
        self.method("isBreakSustaining", ())
    }

    /// [client] For held sounds: lets the sound play its ending before it stops.
    pub fn stop_break_sustain(&self) {
        self.method("stopBreakSustain", ())
    }

    /// [client] Whether the effect controls the camera right now.
    ///
    /// # Returns
    /// True while it does.
    pub fn has_active_camera(&self) -> bool {
        self.method("hasActiveCamera", ())
    }

    /// [client] Makes the effect's events call a client script.
    ///
    /// # Arguments
    /// * `params` - a value passed to each call. Pass &Value::nil() for none.
    /// * `reference` - the script table that receives the events. Pass &Value::nil() for the running script.
    pub fn bind_event_client_callback(&self, params: &Value, reference: &Value) {
        self.method("bindEventClientCallback", (params, reference))
    }

    /// Makes the effect's events call a server script.
    ///
    /// # Arguments
    /// * `params` - a value passed to each call. Pass &Value::nil() for none.
    /// * `reference` - the script table that receives the events. Pass &Value::nil() for the running script.
    pub fn bind_event_server_callback(&self, params: &Value, reference: &Value) {
        self.method("bindEventServerCallback", (params, reference))
    }

    /// Removes the client event callback.
    pub fn clear_client_event_callback(&self) {
        self.method("clearClientEventCallback", ())
    }

    /// Removes the server event callback.
    pub fn clear_server_event_callback(&self) {
        self.method("clearServerEventCallback", ())
    }
}
object!(
/// A tool a player holds (Lua Tool).
pub Tool = "Tool"
);
impl Tool {
    /// The tool's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Which tool it is.
    ///
    /// # Returns
    /// The tool's uuid.
    pub fn uuid(&self) -> Uuid {
        self.method("getUuid", ())
    }

    /// The player holding the tool.
    ///
    /// # Returns
    /// The player.
    pub fn owner(&self) -> Player {
        self.method("getOwner", ())
    }

    /// Whether this client's player owns the tool.
    ///
    /// # Returns
    /// True on the owner's client.
    pub fn is_local(&self) -> bool {
        self.method("isLocal", ())
    }

    /// Whether the tool is in the player's hands.
    ///
    /// # Returns
    /// True while equipped.
    pub fn is_equipped(&self) -> bool {
        self.method("isEquipped", ())
    }

    /// Whether the owner sees in first person.
    ///
    /// # Returns
    /// True in first person.
    pub fn is_in_first_person_view(&self) -> bool {
        self.method("isInFirstPersonView", ())
    }

    /// Whether the owner is crouching.
    ///
    /// # Returns
    /// True while crouching.
    pub fn is_crouching(&self) -> bool {
        self.method("isCrouching", ())
    }

    /// Whether the owner is sprinting.
    ///
    /// # Returns
    /// True while sprinting.
    pub fn is_sprinting(&self) -> bool {
        self.method("isSprinting", ())
    }

    /// Whether the owner is on the ground.
    ///
    /// # Returns
    /// True when on the ground.
    pub fn is_on_ground(&self) -> bool {
        self.method("isOnGround", ())
    }

    /// Where the tool is.
    ///
    /// # Returns
    /// The position.
    pub fn position(&self) -> Vec3 {
        self.method("getPosition", ())
    }

    /// The direction the tool aims.
    ///
    /// # Returns
    /// A unit vector.
    pub fn direction(&self) -> Vec3 {
        self.method("getDirection", ())
    }

    /// The direction the tool aims, smoothed for drawing.
    ///
    /// # Returns
    /// A unit vector.
    pub fn smooth_direction(&self) -> Vec3 {
        self.method("getSmoothDirection", ())
    }

    /// How fast the owner is moving.
    ///
    /// # Returns
    /// The velocity.
    pub fn movement_velocity(&self) -> Vec3 {
        self.method("getMovementVelocity", ())
    }

    /// The scale on the owner's movement speed.
    ///
    /// # Returns
    /// The scale; 1 is normal.
    pub fn movement_speed_fraction(&self) -> f64 {
        self.method("getMovementSpeedFraction", ())
    }

    /// [client] Sets the tool's first person models.
    ///
    /// # Arguments
    /// * `rends` - the .rend file paths.
    pub fn set_fp_renderables(&self, rends: &[String]) {
        self.method("setFpRenderables", (rends,))
    }

    /// [client] Sets the tool's third person models.
    ///
    /// # Arguments
    /// * `rends` - the .rend file paths.
    pub fn set_tp_renderables(&self, rends: &[String]) {
        self.method("setTpRenderables", (rends,))
    }

    /// [client] Colors the first person models.
    ///
    /// # Arguments
    /// * `c` - the color.
    pub fn set_fp_color(&self, c: Color) {
        self.method("setFpColor", (c,))
    }

    /// [client] Colors the third person models.
    ///
    /// # Arguments
    /// * `c` - the color.
    pub fn set_tp_color(&self, c: Color) {
        self.method("setTpColor", (c,))
    }

    /// [client] Shows a frame of a third person animation. Call it every frame to play it.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `time` - how far into it, in seconds.
    /// * `weight` - how strongly it's blended in, from 0 to 1. Pass None for full strength.
    pub fn update_animation(&self, name: &str, time: f64, weight: Option<f64>) {
        self.method("updateAnimation", (name, time, weight))
    }

    /// [client] Shows a frame of a first person animation. Call it every frame to play it.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `time` - how far into it, in seconds.
    /// * `weight` - how strongly it's blended in, from 0 to 1. Pass None for full strength.
    /// * `looping` - true if the animation repeats.
    pub fn update_fp_animation(&self, name: &str, time: f64, weight: Option<f64>, looping: bool) {
        self.method("updateFpAnimation", (name, time, weight, looping))
    }

    /// [client] Replaces one of the owner's movement animations with one of the tool's.
    ///
    /// # Arguments
    /// * `movement` - the movement, such as "idle" or "sprint".
    /// * `animation` - the tool's animation to use.
    pub fn set_movement_animation(&self, movement: &str, animation: &str) {
        self.method("setMovementAnimation", (movement, animation))
    }

    /// [client] Slows the owner down while the tool is held, as with heavy tools.
    ///
    /// # Arguments
    /// * `slow_down` - true to slow them down.
    pub fn set_movement_slow_down(&self, slow_down: bool) {
        self.method("setMovementSlowDown", (slow_down,))
    }

    /// [client] Stops the owner from sprinting while the tool is held.
    ///
    /// # Arguments
    /// * `block` - true to stop sprinting.
    pub fn set_block_sprint(&self, block: bool) {
        self.method("setBlockSprint", (block,))
    }

    /// [client] Sets how visible the crosshair is.
    ///
    /// # Arguments
    /// * `alpha` - the opacity, from 0 to 1.
    pub fn set_cross_hair_alpha(&self, alpha: f64) {
        self.method("setCrossHairAlpha", (alpha,))
    }

    /// [client] Sets the crosshair's color.
    ///
    /// # Arguments
    /// * `c` - the color.
    pub fn set_cross_hair_color(&self, c: Color) {
        self.method("setCrossHairColor", (c,))
    }

    /// [client] Sets the crosshair's shape.
    ///
    /// # Arguments
    /// * `kind` - the crosshair type.
    pub fn set_cross_hair_type(&self, kind: i32) {
        self.method("setCrossHairType", (kind,))
    }

    /// [client] Sets how spread out the crosshair is, to show a gun's accuracy.
    ///
    /// # Arguments
    /// * `dispersion` - the spread, from 0 to 1.
    pub fn set_dispersion_fraction(&self, dispersion: f64) {
        self.method("setDispersionFraction", (dispersion,))
    }

    /// [client] Blends the third person camera toward the tool's own view, such as aiming over the
    /// shoulder.
    ///
    /// # Arguments
    /// * `distance` - the camera's distance.
    /// * `fov` - the field of view, in degrees.
    /// * `offset` - the camera's offset.
    /// * `weight` - how far to blend, from 0 to 1.
    pub fn update_camera(&self, distance: f64, fov: f64, offset: Vec3, weight: f64) {
        self.method("updateCamera", (distance, fov, offset, weight))
    }

    /// [client] Where a bone of the first person model is.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position.
    pub fn fp_bone_position(&self, bone: &str) -> Vec3 {
        self.method("getFpBonePos", (bone,))
    }

    /// [client] Where a bone of the third person model is.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position.
    pub fn tp_bone_position(&self, bone: &str) -> Vec3 {
        self.method("getTpBonePos", (bone,))
    }

    /// [client] The direction a bone of the first person model points.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    /// * `world_space` - true for world space, false for the model's own space.
    ///
    /// # Returns
    /// The direction.
    pub fn fp_bone_direction(&self, bone: &str, world_space: bool) -> Vec3 {
        self.method("getFpBoneDir", (bone, world_space))
    }

    /// [client] How a bone of the first person model is rotated.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    /// * `world_space` - true for world space, false for the model's own space.
    ///
    /// # Returns
    /// The rotation.
    pub fn fp_bone_rotation(&self, bone: &str, world_space: bool) -> Quat {
        self.method("getFpBoneRot", (bone, world_space))
    }

    /// [client] The direction a bone of the third person model points, in world space.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The direction.
    pub fn tp_bone_direction(&self, bone: &str) -> Vec3 {
        self.method("getTpBoneDir", (bone,))
    }

    /// [client] How a bone of the third person model is rotated, in world space.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The rotation.
    pub fn tp_bone_rotation(&self, bone: &str) -> Quat {
        self.method("getTpBoneRot", (bone,))
    }

    /// [client] Rotates a bone of the animation skeleton.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    /// * `rotation` - the rotation, as angles around x, y and z.
    /// * `weight` - how strongly to apply it, from 0 to 1. Pass None for full strength.
    pub fn update_joint(&self, bone: &str, rotation: Vec3, weight: Option<f64>) {
        self.method("updateJoint", (bone, rotation, weight))
    }

    /// [client] Moves the movement animation set with set_movement_animation() forward.
    ///
    /// # Arguments
    /// * `time` - how far into it, in seconds.
    /// * `weight` - how strongly it's blended in. Pass None for full strength.
    pub fn update_movement_animation(&self, time: f64, weight: Option<f64>) {
        self.method("updateMovementAnimation", (time, weight))
    }

    /// [client] Which way the owner moves, relative to where they look.
    ///
    /// # Returns
    /// The direction.
    pub fn relative_move_direction(&self) -> Vec3 {
        self.method("getRelativeMoveDirection", ())
    }

    /// [client] Blends the first person camera toward the tool's own view, such as aiming down sights.
    ///
    /// # Arguments
    /// * `fov` - the field of view, in degrees.
    /// * `offset` - the camera's offset.
    /// * `weight` - how far to blend, from 0 to 1.
    /// * `bobbing` - how much the view bobs while walking.
    pub fn update_fp_camera(&self, fov: f64, offset: Vec3, weight: f64, bobbing: f64) {
        self.method("updateFpCamera", (fov, offset, weight, bobbing))
    }
}
impl Shape {
    /// The body the shape is part of: all the shapes stuck together with it.
    ///
    /// # Returns
    /// The body.
    pub fn body(&self) -> Body {
        self.method("getBody", ())
    }
}
impl Shape {
    /// The shape's interactable, for parts that do something.
    ///
    /// # Returns
    /// The interactable, or an empty one for a plain block.
    pub fn interactable(&self) -> Interactable {
        self.method("getInteractable", ())
    }
}
impl Shape {
    /// The joints attached to the shape.
    ///
    /// # Arguments
    /// * `only_child_joints` - true to list only the joints placed on this shape, not the ones it's
    ///   attached to.
    ///
    /// # Returns
    /// The joints.
    pub fn joints(&self, only_child_joints: bool) -> Vec<Joint> {
        self.method("getJoints", (only_child_joints,))
    }
}
impl Shape {
    /// [server] Pushes the shape.
    ///
    /// # Arguments
    /// * `impulse` - the push's direction and strength.
    /// * `world_space` - true if `impulse` is in world space; false for the shape's own space.
    /// * `offset` - where on the shape to push, relative to its center.
    pub fn apply_impulse(&self, impulse: Vec3, world_space: bool, offset: Vec3) {
        global!("sm.physics.applyImpulse").call((self, impulse, world_space, offset))
    }
}
impl Body {
    /// The world the body is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }
}
impl Body {
    /// The interactables of the body's parts.
    ///
    /// # Returns
    /// The interactables.
    pub fn interactables(&self) -> Vec<Interactable> {
        self.method("getInteractables", ())
    }
}
impl Body {
    /// The joints on the body.
    ///
    /// # Returns
    /// The joints.
    pub fn joints(&self) -> Vec<Joint> {
        self.method("getJoints", ())
    }
}
impl Body {
    /// [server] The characters sitting in the body's seats.
    ///
    /// # Returns
    /// The characters.
    pub fn seated_characters(&self) -> Vec<Character> {
        self.method("getAllSeatedCharacter", ())
    }
}
impl Body {
    /// [server] Pushes the shape.
    ///
    /// # Arguments
    /// * `impulse` - the push's direction and strength.
    /// * `world_space` - true if `impulse` is in world space; false for the shape's own space.
    /// * `offset` - where on the shape to push, relative to its center.
    pub fn apply_impulse(&self, impulse: Vec3, world_space: bool, offset: Vec3) {
        global!("sm.physics.applyImpulse").call((self, impulse, world_space, offset))
    }
}
impl Body {
    /// [server] Spins the body.
    ///
    /// # Arguments
    /// * `torque` - the spin's axis and strength.
    /// * `world_space` - true if `torque` is in world space; false for the body's own space.
    pub fn apply_torque(&self, torque: Vec3, world_space: bool) {
        global!("sm.physics.applyTorque").call((self, torque, world_space))
    }
}
impl Interactable {
    /// The character sitting in the seat.
    ///
    /// # Returns
    /// The character, or an empty one if the seat is empty.
    pub fn seat_character(&self) -> Character {
        self.method("getSeatCharacter", ())
    }
}
impl Interactable {
    /// One of the part's containers, such as a chest's storage.
    ///
    /// # Arguments
    /// * `index` - which container.
    ///
    /// # Returns
    /// The container, or an empty one if there is none at that index.
    pub fn container(&self, index: i32) -> Container {
        self.method("getContainer", (index,))
    }
}
impl Interactable {
    /// [server] Gives the part a container.
    ///
    /// # Arguments
    /// * `index` - which container slot to fill.
    /// * `size` - how many item slots it has.
    /// * `stack_size` - the most items per slot. Pass None for each item's own stack size.
    ///
    /// # Returns
    /// The new container.
    pub fn add_container(&self, index: i32, size: i32, stack_size: Option<i32>) -> Container {
        self.method("addContainer", (index, size, stack_size))
    }
}
impl Interactable {
    /// The joints the part controls.
    ///
    /// # Returns
    /// The joints.
    pub fn joints(&self) -> Vec<Joint> {
        self.method("getJoints", ())
    }
}
impl Interactable {
    /// The bearings the part controls.
    ///
    /// # Returns
    /// The bearings.
    pub fn bearings(&self) -> Vec<Joint> {
        self.method("getBearings", ())
    }
}
impl Interactable {
    /// The pistons the part controls.
    ///
    /// # Returns
    /// The pistons.
    pub fn pistons(&self) -> Vec<Joint> {
        self.method("getPistons", ())
    }
}
impl Interactable {
    /// [server] Makes the part control a joint, such as a bearing for steering.
    ///
    /// # Arguments
    /// * `child` - the joint to control: a bearing or piston connected to this part.
    pub fn connect_to_joint(&self, child: &Joint) {
        self.method("connectToJoint", (child,))
    }
}
impl Interactable {
    /// Data stored with a connected joint.
    ///
    /// # Arguments
    /// * `joint` - a joint this part is connected to.
    ///
    /// # Returns
    /// The data.
    pub fn joint_custom_data(&self, joint: &Joint) -> Value {
        self.method("getJointCustomData", (joint,))
    }
}
impl Interactable {
    /// [server] Stores data with a connected joint.
    ///
    /// # Arguments
    /// * `joint` - a joint this part is connected to.
    /// * `data` - any Lua value to keep with the joint, such as a table of settings.
    pub fn set_joint_custom_data(&self, joint: &Joint, data: &Value) {
        self.method("setJointCustomData", (joint, data))
    }
}
impl Interactable {
    /// Asks for a character to sit in the seat.
    ///
    /// # Arguments
    /// * `character` - the character, or an empty one to empty the seat.
    pub fn set_seat_character(&self, character: &Character) {
        self.method("setSeatCharacter", (character,))
    }
}
impl Interactable {
    /// [client] Changes how a connected bearing steers.
    ///
    /// # Arguments
    /// * `joint` - a bearing connected to this part.
    /// * `s` - the new settings.
    pub fn set_steering_joint(&self, joint: &Joint, s: &SteeringJoint) {
        self.method("setSteeringJointSettings", (joint, s.left_angle_speed, s.right_angle_speed, s.left_angle_limit, s.right_angle_limit, s.unlocked))
    }
}
impl Interactable {
    /// How far a connected bearing turns to the left.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    ///
    /// # Returns
    /// The angle limit.
    pub fn steering_joint_left_angle_limit(&self, j: &Joint) -> f64 {
        self.method("getSteeringJointLeftAngleLimit", (j,))
    }
}
impl Interactable {
    /// How far a connected bearing turns to the right.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    ///
    /// # Returns
    /// The angle limit.
    pub fn steering_joint_right_angle_limit(&self, j: &Joint) -> f64 {
        self.method("getSteeringJointRightAngleLimit", (j,))
    }
}
impl Interactable {
    /// How fast a connected bearing turns to the left.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    ///
    /// # Returns
    /// The speed.
    pub fn steering_joint_left_angle_speed(&self, j: &Joint) -> f64 {
        self.method("getSteeringJointLeftAngleSpeed", (j,))
    }
}
impl Interactable {
    /// How fast a connected bearing turns to the right.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    ///
    /// # Returns
    /// The speed.
    pub fn steering_joint_right_angle_speed(&self, j: &Joint) -> f64 {
        self.method("getSteeringJointRightAngleSpeed", (j,))
    }
}
impl Interactable {
    /// Whether a connected bearing is unlocked, free to turn.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    ///
    /// # Returns
    /// True if unlocked.
    pub fn steering_joint_unlocked(&self, j: &Joint) -> bool {
        self.method("getSteeringJointUnlocked", (j,))
    }
}
impl Interactable {
    /// [client] Sets how far a connected bearing turns to the left.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    /// * `v` - the angle limit.
    pub fn set_steering_joint_left_angle_limit(&self, j: &Joint, v: f64) {
        self.method("setSteeringJointLeftAngleLimit", (j, v))
    }
}
impl Interactable {
    /// [client] Sets how far a connected bearing turns to the right.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    /// * `v` - the angle limit.
    pub fn set_steering_joint_right_angle_limit(&self, j: &Joint, v: f64) {
        self.method("setSteeringJointRightAngleLimit", (j, v))
    }
}
impl Interactable {
    /// [client] Sets how fast a connected bearing turns to the left.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    /// * `v` - the turning speed.
    pub fn set_steering_joint_left_angle_speed(&self, j: &Joint, v: f64) {
        self.method("setSteeringJointLeftAngleSpeed", (j, v))
    }
}
impl Interactable {
    /// [client] Sets how fast a connected bearing turns to the right.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    /// * `v` - the turning speed.
    pub fn set_steering_joint_right_angle_speed(&self, j: &Joint, v: f64) {
        self.method("setSteeringJointRightAngleSpeed", (j, v))
    }
}
impl Interactable {
    /// [client] Locks or unlocks a connected bearing.
    ///
    /// # Arguments
    /// * `j` - a bearing connected to this part.
    /// * `unlocked` - true to let it turn freely.
    pub fn set_steering_joint_unlocked(&self, j: &Joint, unlocked: bool) {
        self.method("setSteeringJointUnlocked", (j, unlocked))
    }
}
impl Shape {
    /// The joints of the multi-shape item this shape belongs to.
    ///
    /// # Returns
    /// The joints.
    pub fn multi_shape_joints(&self) -> Vec<Joint> {
        self.method("getMultiShapeJoints", ())
    }
}
impl Shape {
    /// [server] Places a joint on the shape.
    ///
    /// # Arguments
    /// * `uuid` - the joint's uuid.
    /// * `local_position` - where to place it, on the shape's grid.
    /// * `direction` - which way it faces.
    ///
    /// # Returns
    /// The new joint.
    pub fn create_joint(&self, uuid: Uuid, local_position: Vec3, direction: Vec3) -> Joint {
        self.method("createJoint", (uuid, local_position, direction))
    }
}
impl Body {
    /// Every joint in the creation this body belongs to.
    ///
    /// # Returns
    /// The joints.
    pub fn creation_joints(&self) -> Vec<Joint> {
        self.method("getCreationJoints", ())
    }
}
impl Character {
    /// The player controlling the character.
    ///
    /// # Returns
    /// The player, or an empty one for a creature.
    pub fn player(&self) -> Player {
        self.method("getPlayer", ())
    }
}
impl Character {
    /// The world the character is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }
}
impl Character {
    /// Pushes the character.
    ///
    /// # Arguments
    /// * `impulse` - the push's direction and strength.
    pub fn apply_impulse(&self, impulse: Vec3) {
        global!("sm.physics.applyImpulse").call((self, impulse))
    }
}
impl Character {
    /// The part the character is locked to, such as the seat it sits in.
    ///
    /// # Returns
    /// The interactable, or an empty one.
    pub fn locking_interactable(&self) -> Interactable {
        self.method("getLockingInteractable", ())
    }
}
impl Character {
    /// Locks the character to a part, such as seating it.
    ///
    /// # Arguments
    /// * `i` - the interactable, or an empty one to unlock.
    ///
    /// # Returns
    /// True if it worked.
    pub fn set_locking_interactable(&self, i: &Interactable) -> bool {
        self.method("setLockingInteractable", (i,))
    }
}
impl Character {
    /// The harvestable the character is locked to.
    ///
    /// # Returns
    /// The harvestable, or an empty one.
    pub fn locking_harvestable(&self) -> Harvestable {
        self.method("getLockingHarvestable", ())
    }
}
impl Character {
    /// Locks the character to a harvestable.
    ///
    /// # Arguments
    /// * `h` - the harvestable, or an empty one to unlock.
    ///
    /// # Returns
    /// True if it worked.
    pub fn set_locking_harvestable(&self, h: &Harvestable) -> bool {
        self.method("setLockingHarvestable", (h,))
    }
}
impl Harvestable {
    /// The character sitting in the harvestable's seat.
    ///
    /// # Returns
    /// The character, or an empty one.
    pub fn seat_character(&self) -> Character {
        self.method("getSeatCharacter", ())
    }
}
impl Harvestable {
    /// Seats a character in the harvestable's seat.
    ///
    /// # Arguments
    /// * `c` - the character, or an empty one to empty the seat.
    pub fn set_seat_character(&self, c: &Character) {
        self.method("setSeatCharacter", (c,))
    }
}
impl Player {
    /// The player's inventory.
    ///
    /// # Returns
    /// The inventory container.
    pub fn inventory(&self) -> Container {
        self.method("getInventory", ())
    }
}
impl Player {
    /// The player's hotbar.
    ///
    /// # Returns
    /// The hotbar container.
    pub fn hotbar(&self) -> Container {
        self.method("getHotbar", ())
    }
}
impl Player {
    /// The container holding what the player carries in their hands.
    ///
    /// # Returns
    /// The carry container.
    pub fn carry(&self) -> Container {
        self.method("getCarry", ())
    }
}

object!(
/// Keeps a cell loaded for as long as it's held. Returned by World::load_cell_with_handle().
pub LoadCellHandle = "LoadCellHandle"
);
impl LoadCellHandle {
    /// [server] Lets the cell unload again.
    ///
    /// # Returns
    /// True if the handle was still holding the cell.
    pub fn release(&self) -> bool {
        self.method("release", ())
    }
}

object!(
/// A lift that holds creations up for building (Lua's Lift), a player's own or one nobody owns.
pub Lift = "Lift"
);
impl Lift {
    /// The lift's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// How high the lift is raised.
    ///
    /// # Returns
    /// The level.
    pub fn level(&self) -> i32 {
        self.method("getLevel", ())
    }

    /// Where the lift is.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// Whether the lift carries a creation.
    ///
    /// # Returns
    /// True if it carries something.
    pub fn has_bodies(&self) -> bool {
        self.method("hasBodies", ())
    }

    /// [server] Removes the lift.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}
impl Body {
    /// The lift the body is on.
    ///
    /// # Returns
    /// The lift, or an empty one if it isn't on a lift.
    pub fn lift(&self) -> Lift {
        global!("sm.body.getLift").call((self,))
    }
}

object!(
/// A portal with two openings, A and B, that moves characters and creations between them, within a
/// world or between worlds (Lua's Portal). Server only.
pub Portal = "Portal"
);
impl Portal {
    /// The portal's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// [server] Whether opening A has been placed.
    ///
    /// # Returns
    /// True if it's placed.
    pub fn has_opening_a(&self) -> bool {
        self.method("hasOpeningA", ())
    }

    /// [server] Whether opening B has been placed.
    ///
    /// # Returns
    /// True if it's placed.
    pub fn has_opening_b(&self) -> bool {
        self.method("hasOpeningB", ())
    }

    /// [server] Places opening A.
    ///
    /// # Arguments
    /// * `position` - where it goes.
    /// * `rotation` - how it's rotated.
    /// * `world` - the world it's in. Pass &World::default() for the current world.
    pub fn set_opening_a(&self, position: Vec3, rotation: Quat, world: &World) {
        self.method("setOpeningA", (position, rotation, world))
    }

    /// [server] Places opening B.
    ///
    /// # Arguments
    /// * `position` - where it goes.
    /// * `rotation` - how it's rotated.
    /// * `world` - the world it's in. Pass &World::default() for the current world.
    pub fn set_opening_b(&self, position: Vec3, rotation: Quat, world: &World) {
        self.method("setOpeningB", (position, rotation, world))
    }

    /// [server] Where opening A is.
    ///
    /// # Returns
    /// The position.
    pub fn position_a(&self) -> Vec3 {
        self.method("getPositionA", ())
    }

    /// [server] Where opening B is.
    ///
    /// # Returns
    /// The position.
    pub fn position_b(&self) -> Vec3 {
        self.method("getPositionB", ())
    }

    /// [server] How opening A is rotated.
    ///
    /// # Returns
    /// The rotation.
    pub fn rotation_a(&self) -> Quat {
        self.method("getRotationA", ())
    }

    /// [server] How opening B is rotated.
    ///
    /// # Returns
    /// The rotation.
    pub fn rotation_b(&self) -> Quat {
        self.method("getRotationB", ())
    }

    /// [server] The world opening A is in.
    ///
    /// # Returns
    /// The world.
    pub fn world_a(&self) -> World {
        self.method("getWorldA", ())
    }

    /// [server] The world opening B is in.
    ///
    /// # Returns
    /// The world.
    pub fn world_b(&self) -> World {
        self.method("getWorldB", ())
    }

    /// [server] Moves what's in opening A to opening B.
    ///
    /// # Arguments
    /// * `filter` - which kinds of object to move, from sm.areaTrigger.filter. Pass None for all.
    ///
    /// # Returns
    /// True if the transfer happened.
    pub fn transfer_a_to_b(&self, filter: Option<i32>) -> bool {
        self.method("transferAToB", (filter,))
    }

    /// [server] Moves what's in opening B to opening A.
    ///
    /// # Arguments
    /// * `filter` - which kinds of object to move, from sm.areaTrigger.filter. Pass None for all.
    ///
    /// # Returns
    /// True if the transfer happened.
    pub fn transfer_b_to_a(&self, filter: Option<i32>) -> bool {
        self.method("transferBToA", (filter,))
    }

    /// [server] Moves opening A's map marker.
    ///
    /// # Arguments
    /// * `offset` - the marker's offset from the opening.
    pub fn set_a_marker_offset(&self, offset: Vec3) {
        self.method("setAMarkerOffset", (offset,))
    }

    /// [server] Moves opening B's map marker.
    ///
    /// # Arguments
    /// * `offset` - the marker's offset from the opening.
    pub fn set_b_marker_offset(&self, offset: Vec3) {
        self.method("setBMarkerOffset", (offset,))
    }

    /// [server] Whether the map shows a marker for the way from A to B.
    ///
    /// # Arguments
    /// * `allowed` - true to show it.
    pub fn set_a_to_b_marker_allowed(&self, allowed: bool) {
        self.method("setAToBMarkerAllowed", (allowed,))
    }

    /// [server] Whether the map shows a marker for the way from B to A.
    ///
    /// # Arguments
    /// * `allowed` - true to show it.
    pub fn set_b_to_a_marker_allowed(&self, allowed: bool) {
        self.method("setBToAMarkerAllowed", (allowed,))
    }
}

object!(
/// Data a script keeps with its object between loads (ScriptClass::storage()). Server only.
pub Storage = "Storage"
);
impl Storage {
    /// [server] Reads the saved data.
    ///
    /// # Returns
    /// The data, or nil if nothing was saved.
    pub fn load(&self) -> Value {
        self.method("load", ())
    }
}

object!(
/// A value that can be one of several kinds of object, such as a collision's other object or a
/// projectile's shooter. Test the kind with is::<T>() and convert with to::<T>().
pub Target = "Target"
);
impl Target {
}

object!(
/// The AI that controls a creature's character (Lua's Unit). A UnitClass script drives it. Most
/// calls are server only.
pub Unit = "Unit"
);
impl Unit {
    /// [server] The unit's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// [server] The character the unit controls.
    ///
    /// # Returns
    /// The character.
    pub fn character(&self) -> Character {
        self.method("getCharacter", ())
    }

    /// [server] The direction the unit faces.
    ///
    /// # Returns
    /// The direction.
    pub fn facing_direction(&self) -> Vec3 {
        self.method("getCurrentFacingDirection", ())
    }

    /// [server] The direction the unit moves.
    ///
    /// # Returns
    /// The direction.
    pub fn movement_direction(&self) -> Vec3 {
        self.method("getCurrentMovementDirection", ())
    }

    /// [server] Turns the unit to face a direction.
    ///
    /// # Arguments
    /// * `d` - the direction to face, in world space.
    pub fn set_facing_direction(&self, d: Vec3) {
        self.method("setFacingDirection", (d,))
    }

    /// [server] Makes the unit move in a direction.
    ///
    /// # Arguments
    /// * `d` - the direction to move in, in world space.
    pub fn set_movement_direction(&self, d: Vec3) {
        self.method("setMovementDirection", (d,))
    }

    /// [server] Sets how the unit moves.
    ///
    /// # Arguments
    /// * `kind` - "stand", "walk", "sprint", "crouch" and so on.
    pub fn set_movement_type(&self, kind: &str) {
        self.method("setMovementType", (kind,))
    }

    /// [server] Makes the unit jump.
    ///
    /// # Arguments
    /// * `jump` - true to jump.
    pub fn set_wants_jump(&self, jump: bool) {
        self.method("setWantsJump", (jump,))
    }

    /// [server] Makes the unit crouch.
    ///
    /// # Arguments
    /// * `crouch` - true to crouch.
    pub fn set_wants_crouch(&self, crouch: bool) {
        self.method("setWantsCrouch", (crouch,))
    }

    /// [server] Sets up the rays the unit uses to feel for obstacles while moving.
    ///
    /// # Arguments
    /// * `count` - how many rays.
    /// * `max_angle` - how far apart they spread.
    /// * `start_length` - how long they are when standing still.
    /// * `end_length` - how long they are at full speed.
    pub fn set_whisker_data(&self, count: i32, max_angle: f64, start_length: f64, end_length: f64) {
        self.method("setWhiskerData", (count, max_angle, start_length, end_length))
    }

    /// [server] Scales how well the unit hears noise.
    ///
    /// # Arguments
    /// * `noise_scale` - the scale; 1 is normal.
    pub fn set_hearing_data(&self, noise_scale: f64) {
        self.method("setHearingData", (noise_scale,))
    }

    /// [server] Sends an event to the character script's client_onEvent.
    ///
    /// # Arguments
    /// * `event` - the event's name.
    pub fn send_character_event(&self, event: &str) {
        self.method("sendCharacterEvent", (event,))
    }

    /// [server] Data the unit shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the unit shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// One of the unit's containers.
    ///
    /// # Arguments
    /// * `index` - which container.
    ///
    /// # Returns
    /// The container, or an empty one.
    pub fn container(&self, index: i32) -> Container {
        self.method("getContainer", (index,))
    }

    /// [server] Gives the unit a container.
    ///
    /// # Arguments
    /// * `index` - which container slot to fill.
    /// * `size` - how many item slots it has.
    /// * `stack_size` - the most items per slot. Pass None for each item's own stack size.
    ///
    /// # Returns
    /// The new container.
    pub fn add_container(&self, index: i32, size: i32, stack_size: Option<i32>) -> Container {
        self.method("addContainer", (index, size, stack_size))
    }

    /// [server] Removes one of the unit's containers.
    ///
    /// # Arguments
    /// * `index` - which container.
    pub fn remove_container(&self, index: i32) {
        self.method("removeContainer", (index,))
    }

    /// [server] Destroys the unit.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}

object!(
/// One of the game's built-in AI behaviours, made with Unit::create_state(). Drive it from
/// server_onUnitUpdate and copy what it wants into the unit with the Unit setters. Server only.
pub AiState = "AiState"
);
impl AiState {
    /// [server] Starts the behaviour.
    pub fn start(&self) {
        self.method("start", ())
    }

    /// [server] Stops the behaviour.
    pub fn stop(&self) {
        self.method("stop", ())
    }

    /// [server] Moves the behaviour forward; call it from the unit's server_onFixedUpdate.
    ///
    /// # Arguments
    /// * `dt` - the time since the last tick, in seconds.
    pub fn on_fixed_update(&self, dt: f64) {
        self.method("onFixedUpdate", (dt,))
    }

    /// [server] Moves the behaviour forward; call it from the unit's server_onUnitUpdate.
    ///
    /// # Arguments
    /// * `dt` - the time since the last update, in seconds.
    pub fn on_unit_update(&self, dt: f64) {
        self.method("onUnitUpdate", (dt,))
    }

    /// [server] The direction the behaviour wants the unit to face.
    ///
    /// # Returns
    /// The direction.
    pub fn facing_direction(&self) -> Vec3 {
        self.method("getFacingDirection", ())
    }

    /// [server] The direction the behaviour wants the unit to move.
    ///
    /// # Returns
    /// The direction.
    pub fn movement_direction(&self) -> Vec3 {
        self.method("getMovementDirection", ())
    }

    /// [server] How the behaviour wants the unit to move.
    ///
    /// # Returns
    /// The movement type, such as "walk".
    pub fn movement_type(&self) -> String {
        self.method("getMovementType", ())
    }

    /// [server] Whether the behaviour wants the unit to jump.
    ///
    /// # Returns
    /// True to jump.
    pub fn wants_jump(&self) -> bool {
        self.method("getWantsJump", ())
    }

    /// [server] Whether the behaviour wants the unit to crouch.
    ///
    /// # Returns
    /// True to crouch.
    pub fn wants_crouch(&self) -> bool {
        self.method("getWantsCrouch", ())
    }
}
impl Unit {
    /// [server] Creates one of the game's built-in AI behaviours, such as walking a path.
    ///
    /// # Arguments
    /// * `name` - the behaviour's name.
    ///
    /// # Returns
    /// The behaviour.
    pub fn create_state(&self, name: &str) -> AiState {
        self.method("createState", (name,))
    }
}
impl Character {
    /// The AI unit controlling the character.
    ///
    /// # Returns
    /// The unit, or an empty one for a player's character.
    pub fn unit(&self) -> Unit {
        self.method("getUnit", ())
    }
}

object!(
/// A point that units travel between when pathfinding (path_nodes::create()). Server only.
pub PathNode = "PathNode"
);
impl PathNode {
    /// [server] Where the node is.
    ///
    /// # Returns
    /// The position.
    pub fn position(&self) -> Vec3 {
        self.method("getPosition", ())
    }

    /// [server] Links this node to another, so units can travel between them.
    ///
    /// # Arguments
    /// * `to` - the other node.
    pub fn connect(&self, to: &PathNode) {
        self.method("connect", (to,))
    }

    /// [server] Removes the node.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}

object!(
/// A script that runs without a part or character in the world (Lua's ScriptableObject).
pub ScriptableObject = "ScriptableObject"
);
impl ScriptableObject {
    /// The object's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// The world the object is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }

    /// The values the object was created with.
    ///
    /// # Returns
    /// The params table.
    pub fn data(&self) -> Value {
        self.method("getData", ())
    }

    /// [server] Data the object shares with other server scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn public_data(&self) -> Value {
        self.method("getPublicData", ())
    }

    /// [server] Sets the data the object shares with other server scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_public_data(&self, t: &Value) {
        self.method("setPublicData", (t,))
    }

    /// [client] Data the object shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// [client] Sets the data the object shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// [server] Destroys the object.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}

object!(
/// A scriptable object that exists on one client only (client_scriptable_objects::create()). Client
/// only.
pub ClientScriptableObject = "ClientScriptableObject"
);
impl ClientScriptableObject {
    /// The object's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// The world the object is in.
    ///
    /// # Returns
    /// The world.
    pub fn world(&self) -> World {
        self.method("getWorld", ())
    }

    /// The values the object was created with.
    ///
    /// # Returns
    /// The params table.
    pub fn data(&self) -> Value {
        self.method("getData", ())
    }

    /// Data the object shares with other client scripts.
    ///
    /// # Returns
    /// The data table.
    pub fn client_public_data(&self) -> Value {
        self.method("getClientPublicData", ())
    }

    /// Sets the data the object shares with other client scripts.
    ///
    /// # Arguments
    /// * `t` - the data table.
    pub fn set_client_public_data(&self, t: &Value) {
        self.method("setClientPublicData", (t,))
    }

    /// Destroys the object.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}
impl Portal {
    /// [server] The characters and bodies in opening A.
    ///
    /// # Returns
    /// What's in it.
    pub fn contents_a(&self) -> Vec<Target> {
        self.method("getContentsA", ())
    }
}
impl Portal {
    /// [server] The characters and bodies in opening B.
    ///
    /// # Returns
    /// What's in it.
    pub fn contents_b(&self) -> Vec<Target> {
        self.method("getContentsB", ())
    }
}

/// Whether the code is running on the server side.
///
/// # Returns
/// True on the server.
pub fn is_server() -> bool {
    global!("sm.isServerMode").call(())
}

/// Whether this computer hosts the game, as opposed to a client that joined.
///
/// # Returns
/// True on the host.
pub fn is_host() -> bool {
    global!("sm.isHost").truthy()
}
/// Game state and settings (sm.game).
pub mod game {
    use super::*;

    /// The server's tick counter.
    ///
    /// # Returns
    /// The tick.
    pub fn server_tick() -> i32 {
        global!("sm.game.getServerTick").call(())
    }

    /// The current tick. There are 40 ticks per second.
    ///
    /// # Returns
    /// The tick.
    pub fn current_tick() -> i32 {
        global!("sm.game.getCurrentTick").call(())
    }

    /// The time of day.
    ///
    /// # Returns
    /// A fraction of the day from 0 to 1, where 0.5 is noon.
    pub fn time_of_day() -> f64 {
        global!("sm.game.getTimeOfDay").call(())
    }

    /// [client] Sets the time of day.
    ///
    /// # Arguments
    /// * `t` - a fraction of the day from 0 to 1, where 0.5 is noon.
    pub fn set_time_of_day(t: f64) {
        global!("sm.game.setTimeOfDay").call((t,))
    }

    /// The game's difficulty setting.
    ///
    /// # Returns
    /// The difficulty.
    pub fn difficulty() -> i32 {
        global!("sm.game.getDifficulty").call(())
    }

    /// Whether creatures attack players.
    ///
    /// # Returns
    /// True if enabled.
    pub fn aggro_enabled() -> bool {
        global!("sm.game.getEnableAggro").call(())
    }

    /// [server] Lets creatures attack players, or stops them.
    ///
    /// # Arguments
    /// * `on` - true to enable it.
    pub fn set_aggro_enabled(on: bool) {
        global!("sm.game.setEnableAggro").call((on,))
    }

    /// Whether weapons use up ammo.
    ///
    /// # Returns
    /// True if enabled.
    pub fn ammo_consumption_enabled() -> bool {
        global!("sm.game.getEnableAmmoConsumption").call(())
    }

    /// [server] Makes weapons use up ammo, or not.
    ///
    /// # Arguments
    /// * `on` - true to enable it.
    pub fn set_ammo_consumption_enabled(on: bool) {
        global!("sm.game.setEnableAmmoConsumption").call((on,))
    }

    /// Whether engines use up fuel.
    ///
    /// # Returns
    /// True if enabled.
    pub fn fuel_consumption_enabled() -> bool {
        global!("sm.game.getEnableFuelConsumption").call(())
    }

    /// [server] Makes engines use up fuel, or not.
    ///
    /// # Arguments
    /// * `on` - true to enable it.
    pub fn set_fuel_consumption_enabled(on: bool) {
        global!("sm.game.setEnableFuelConsumption").call((on,))
    }

    /// Whether build restrictions are on.
    ///
    /// # Returns
    /// True if enabled.
    pub fn restrictions_enabled() -> bool {
        global!("sm.game.getEnableRestrictions").call(())
    }

    /// [server] Turns build restrictions on or off.
    ///
    /// # Arguments
    /// * `on` - true to enable them.
    pub fn set_restrictions_enabled(on: bool) {
        global!("sm.game.setEnableRestrictions").call((on,))
    }

    /// Whether parts can be upgraded.
    ///
    /// # Returns
    /// True if enabled.
    pub fn upgrade_enabled() -> bool {
        global!("sm.game.getEnableUpgrade").call(())
    }

    /// [server] Allows or forbids upgrading parts.
    ///
    /// # Arguments
    /// * `on` - true to enable it.
    pub fn set_upgrade_enabled(on: bool) {
        global!("sm.game.setEnableUpgrade").call((on,))
    }

    /// Whether crafting needs recipes.
    ///
    /// # Returns
    /// True if enabled.
    pub fn recipes_enabled() -> bool {
        global!("sm.game.getRecipesEnabled").call(())
    }

    /// [server] Turns crafting recipes on or off.
    ///
    /// # Arguments
    /// * `on` - true to enable them.
    pub fn set_recipes_enabled(on: bool) {
        global!("sm.game.setEnableRecipes").call((on,))
    }

    /// Whether the inventory has a limited number of slots.
    ///
    /// # Returns
    /// True if limited.
    pub fn limited_inventory() -> bool {
        global!("sm.game.getLimitedInventory").call(())
    }

    /// [server] Turns the limited inventory on or off.
    ///
    /// # Arguments
    /// * `on` - true to limit it.
    pub fn set_limited_inventory(on: bool) {
        global!("sm.game.setLimitedInventory").call((on,))
    }

    /// Reads a yes/no game setting by name.
    ///
    /// # Arguments
    /// * `name` - the setting's name.
    ///
    /// # Returns
    /// Its value.
    pub fn setting_bool(name: &str) -> bool {
        global!("sm.game.getSettingBoolean").call((name,))
    }

    /// Reads a number game setting by name.
    ///
    /// # Arguments
    /// * `name` - the setting's name.
    ///
    /// # Returns
    /// Its value.
    pub fn setting_number(name: &str) -> f64 {
        global!("sm.game.getSettingValue").call((name,))
    }

    /// Reads a text game setting by name.
    ///
    /// # Arguments
    /// * `name` - the setting's name.
    ///
    /// # Returns
    /// Its value.
    pub fn setting_string(name: &str) -> String {
        global!("sm.game.getSettingString").call((name,))
    }

    /// [server] Kicks a player out of the game.
    ///
    /// # Arguments
    /// * `p` - the player.
    pub fn kick(p: &Player) {
        global!("sm.game.kickPlayer").call((p,))
    }

    /// [server] Bans a player from the game.
    ///
    /// # Arguments
    /// * `p` - the player.
    pub fn ban(p: &Player) {
        global!("sm.game.banPlayer").call((p,))
    }

    /// [server] Stops the game from autosaving for a while, for example while a large change is half
    /// done.
    ///
    /// # Arguments
    /// * `reason` - a name for the pause, used to resume it.
    /// * `ticks` - the longest the pause may last.
    pub fn pause_saving(reason: &str, ticks: i32) {
        global!("sm.game.pauseSaving").call((reason, ticks))
    }

    /// [server] Lets the game autosave again after pause_saving().
    ///
    /// # Arguments
    /// * `reason` - the name the pause was given.
    pub fn resume_saving(reason: &str) {
        global!("sm.game.resumeSaving").call((reason,))
    }

    /// Leaves the game and goes back to the main menu.
    pub fn exit_to_menu() {
        global!("sm.game.exitToMenu").call(())
    }

    /// Leaves the game, plays the end credits and goes back to the main menu.
    pub fn exit_to_menu_with_end_credits() {
        global!("sm.game.exitToMenuWithEndCredits").call(())
    }

    /// [client] Reads which tutorials the player has seen, as saved with save_watched_tutorials().
    ///
    /// # Returns
    /// The saved table.
    pub fn load_watched_tutorials() -> Value {
        global!("sm.game.loadWatchedTutorials").call(())
    }

    /// [client] Saves which tutorials the player has seen.
    ///
    /// # Arguments
    /// * `watched` - a table in a format you choose.
    pub fn save_watched_tutorials(watched: &Value) {
        global!("sm.game.saveWatchedTutorials").call((watched,))
    }
}
/// Sounds (sm.audio).
pub mod audio {
    use super::*;

    /// Plays a sound once.
    ///
    /// # Arguments
    /// * `sound` - the sound's name.
    /// * `position` - where it plays. Pass None to play it everywhere, like a menu sound.
    pub fn play(sound: &str, position: Option<Vec3>) {
        global!("sm.audio.play").call((sound, position))
    }

    /// [client] Reads one of the sound system's global parameters.
    ///
    /// # Arguments
    /// * `name` - the parameter's name.
    ///
    /// # Returns
    /// Its value.
    pub fn global_parameter(name: &str) -> f64 {
        global!("sm.audio.getGlobalParameter").call((name,))
    }

    /// [client] Sets one of the sound system's global parameters, such as music intensity.
    ///
    /// # Arguments
    /// * `name` - the parameter's name.
    /// * `value` - its new value.
    pub fn set_global_parameter(name: &str, value: f64) {
        global!("sm.audio.setGlobalParameter").call((name, value))
    }
}
/// Effects (sm.effect).
pub mod effect {
    use super::*;
    pub use super::core_hand::effect_hand::*;

    /// Plays an effect once at a place.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    /// * `position` - where it plays.
    /// * `o` - its velocity, rotation, scale and parameters.
    pub fn play(name: &str, position: Vec3, o: &PlayOptions) {
        global!("sm.effect.playEffect").call((name, position, o.velocity, o.rotation, o.scale, &o.parameters))
    }

    /// Creates an effect you control: start it, move it and stop it yourself.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// The effect, not yet playing.
    pub fn create(name: &str) -> Effect {
        global!("sm.effect.createEffect").call((name,))
    }

    /// [client] Creates an effect drawn on the screen instead of in the world.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// The effect.
    pub fn create_2d(name: &str) -> Effect {
        global!("sm.effect.createEffect2D").call((name,))
    }

    /// [client] Creates an effect drawn in the first person view.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// The effect.
    pub fn create_first_person(name: &str) -> Effect {
        global!("sm.effect.createEffectFirstPerson").call((name,))
    }

    /// [client] Creates an effect drawn in the sky.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// The effect.
    pub fn create_sky(name: &str) -> Effect {
        global!("sm.effect.createEffectSky").call((name,))
    }

    /// [client] How far an effect reaches with some parameters.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    /// * `parameters` - the parameters. Pass &Value::nil() for the defaults.
    ///
    /// # Returns
    /// The radius, in meters.
    pub fn estimate_size(name: &str, parameters: &Value) -> f64 {
        global!("sm.effect.estimateSize").call((name, parameters))
    }
}
/// Physics queries and forces (sm.physics).
pub mod physics {
    use super::*;
    pub use super::core_hand::physics_hand::*;

    /// Finds the shapes inside a sphere.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `world` - the world to search.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes_in_sphere(center: Vec3, radius: f64, world: &World) -> Vec<Shape> {
        global!("sm.physics.getShapeContactsInSphere").call((center, radius, world))
    }

    /// Finds the shapes inside a box.
    ///
    /// # Arguments
    /// * `center` - the box's center.
    /// * `rotation` - how the box is rotated.
    /// * `half_extents` - half the box's size along x, y and z.
    /// * `world` - the world to search.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes_in_box(center: Vec3, rotation: Quat, half_extents: Vec3, world: &World) -> Vec<Shape> {
        global!("sm.physics.getShapeContactsInBox").call((center, rotation, half_extents, world))
    }

    /// Whether anything is inside a sphere.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `include_terrain` - true to count terrain.
    /// * `count_water` - true to count water.
    ///
    /// # Returns
    /// True if something is inside.
    pub fn sphere_has_contact(center: Vec3, radius: f64, include_terrain: bool, count_water: bool) -> bool {
        global!("sm.physics.sphereHasContact").call((center, radius, include_terrain, count_water))
    }

    /// How many things are inside a sphere.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    /// * `include_terrain` - true to count terrain.
    /// * `count_water` - true to count water.
    ///
    /// # Returns
    /// The count.
    pub fn sphere_contact_count(center: Vec3, radius: f64, include_terrain: bool, count_water: bool) -> i32 {
        global!("sm.physics.sphereContactCount").call((center, radius, include_terrain, count_water))
    }

    /// Whether anything is inside a capsule between two points.
    ///
    /// # Arguments
    /// * `from` - one end of the capsule.
    /// * `to` - the other end.
    /// * `radius` - the capsule's radius, in meters.
    /// * `mask` - which kinds of thing to count. Pass None for all.
    ///
    /// # Returns
    /// True if something is inside.
    pub fn capsule_has_contact(from: Vec3, to: Vec3, radius: f64, mask: Option<i32>) -> bool {
        global!("sm.physics.capsuleHasContact").call((from, to, radius, mask))
    }

    /// How many things are inside a capsule between two points.
    ///
    /// # Arguments
    /// * `from` - one end of the capsule.
    /// * `to` - the other end.
    /// * `radius` - the capsule's radius, in meters.
    /// * `mask` - which kinds of thing to count. Pass None for all.
    ///
    /// # Returns
    /// The count.
    pub fn capsule_contact_count(from: Vec3, to: Vec3, radius: f64, mask: Option<i32>) -> i32 {
        global!("sm.physics.capsuleContactCount").call((from, to, radius, mask))
    }

    /// Whether a point is in water or another liquid.
    ///
    /// # Arguments
    /// * `point` - a point in world space, in meters.
    ///
    /// # Returns
    /// True if it's in liquid.
    pub fn is_point_in_liquid(point: Vec3) -> bool {
        global!("sm.physics.isPointInLiquid").call((point,))
    }

    /// Whether a sphere touches water or another liquid.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    ///
    /// # Returns
    /// True if it touches liquid.
    pub fn is_sphere_in_liquid(center: Vec3, radius: f64) -> bool {
        global!("sm.physics.isSphereHittingLiquid").call((center, Nil, radius))
    }

    /// The material of the ground at a point, for footstep and impact sounds.
    ///
    /// # Arguments
    /// * `point` - a point in world space, in meters.
    ///
    /// # Returns
    /// The material's name.
    pub fn ground_material(point: Vec3) -> String {
        global!("sm.physics.getGroundMaterial").call((point,))
    }

    /// The id of a physics material.
    ///
    /// # Arguments
    /// * `material` - the material's name, such as "Wood".
    ///
    /// # Returns
    /// The material's id.
    pub fn material_id(material: &str) -> i32 {
        global!("sm.physics.getMaterialId").call((material,))
    }

    /// [server] How strong gravity is.
    ///
    /// # Returns
    /// The gravity, in meters per second squared.
    pub fn gravity() -> f64 {
        global!("sm.physics.getGravity").call(())
    }

    /// [server] Changes how strong gravity is.
    ///
    /// # Arguments
    /// * `g` - the gravity, in meters per second squared.
    pub fn set_gravity(g: f64) {
        global!("sm.physics.setGravity").call((g,))
    }
}
/// Players (sm.player).
pub mod players {
    use super::*;

    /// Every player in the game.
    ///
    /// # Returns
    /// The players.
    pub fn all() -> Vec<Player> {
        global!("sm.player.getAllPlayers").call(())
    }

    /// The player hosting the game.
    ///
    /// # Returns
    /// The host.
    pub fn host() -> Player {
        global!("sm.player.getHostPlayer").call(())
    }

    /// [client] The player on this computer.
    ///
    /// # Returns
    /// The player.
    pub fn local() -> Player {
        global!("sm.localPlayer.getPlayer").call(())
    }

    /// [server] Places a player's lift, carrying a creation.
    ///
    /// # Arguments
    /// * `p` - the player whose lift it is.
    /// * `creation` - the creation's bodies.
    /// * `position` - where the lift goes.
    /// * `level` - the lift's height.
    /// * `rotation` - the lift's rotation step, from 0 to 3.
    pub fn place_lift(p: &Player, creation: &[Body], position: Vec3, level: i32, rotation: i32) {
        global!("sm.player.placeLift").call((p, creation, position, level, rotation))
    }

    /// [server] Removes a player's lift.
    ///
    /// # Arguments
    /// * `p` - the player whose lift to remove.
    pub fn remove_lift(p: &Player) {
        global!("sm.player.removeLift").call((p,))
    }
}
/// Creating and inspecting shapes (sm.shape).
pub mod shapes {
    use super::*;

    /// [server] Creates a part on its own body.
    ///
    /// # Arguments
    /// * `uuid` - the part's uuid.
    /// * `position` - where it goes.
    /// * `rotation` - how it's rotated.
    /// * `dynamic` - true for a part that moves with physics, false for one fixed in place.
    ///
    /// # Returns
    /// The new shape.
    pub fn create_part(uuid: Uuid, position: Vec3, rotation: Quat, dynamic: bool) -> Shape {
        global!("sm.shape.createPart").call((uuid, position, rotation, dynamic))
    }

    /// [server] Creates a block on its own body.
    ///
    /// # Arguments
    /// * `uuid` - the block's uuid.
    /// * `size` - the block's size, in blocks.
    /// * `position` - where it goes.
    /// * `rotation` - how it's rotated.
    /// * `dynamic` - true for a block that moves with physics, false for one fixed in place.
    ///
    /// # Returns
    /// The new shape.
    pub fn create_block(uuid: Uuid, size: Vec3, position: Vec3, rotation: Quat, dynamic: bool) -> Shape {
        global!("sm.shape.createBlock").call((uuid, size, position, rotation, dynamic))
    }

    /// [server] Creates a wedge on its own body.
    ///
    /// # Arguments
    /// * `uuid` - the wedge's uuid.
    /// * `size` - the wedge's size, in blocks.
    /// * `position` - where its corner goes.
    /// * `rotation` - how it's rotated.
    /// * `dynamic` - true for a wedge that moves with physics, false for one fixed in place.
    /// * `force_spawn` - true to create it even if it overlaps something.
    ///
    /// # Returns
    /// The new shape.
    pub fn create_wedge(uuid: Uuid, size: Vec3, position: Vec3, rotation: Quat, dynamic: bool, force_spawn: bool) -> Shape {
        global!("sm.shape.createWedge").call((uuid, size, position, rotation, dynamic, force_spawn))
    }

    /// An item's name, as shown in the inventory.
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// The name.
    pub fn title(uuid: Uuid) -> String {
        global!("sm.shape.getShapeTitle").call((uuid,))
    }

    /// An item's name in capital letters.
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// The name.
    pub fn upper_case_title(uuid: Uuid) -> String {
        global!("sm.shape.getShapeUpperCaseTitle").call((uuid,))
    }

    /// The color the inventory uses for an item's kind (block, part and so on).
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// The color.
    pub fn type_color(uuid: Uuid) -> Color {
        global!("sm.shape.getShapeTypeColor").call((uuid,))
    }

    /// Whether an item is a harvested item, such as a picked crop.
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// True for a harvested item.
    pub fn is_harvest(uuid: Uuid) -> bool {
        global!("sm.shape.getIsHarvest").call((uuid,))
    }

    /// Whether an item stacks in the inventory.
    ///
    /// # Arguments
    /// * `uuid` - the item's uuid.
    ///
    /// # Returns
    /// True if it stacks.
    pub fn is_stackable(uuid: Uuid) -> bool {
        global!("sm.shape.getIsStackable").call((uuid,))
    }

    /// Whether a shape item with a uuid exists.
    ///
    /// # Arguments
    /// * `uuid` - the shape item's uuid, as in its JSON definition.
    ///
    /// # Returns
    /// True if it exists.
    pub fn exists(uuid: Uuid) -> bool {
        global!("sm.shape.uuidExists").call((uuid,))
    }

    /// The shapes inside a sphere.
    ///
    /// # Arguments
    /// * `center` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    ///
    /// # Returns
    /// The shapes.
    pub fn in_sphere(center: Vec3, radius: f64) -> Vec<Shape> {
        global!("sm.shape.shapesInSphere").call((center, radius))
    }
}
/// Bodies (sm.body).
pub mod bodies {
    use super::*;

    /// [server] Creates an empty body to build on with Body::create_block() and Body::create_part().
    ///
    /// # Arguments
    /// * `position` - where the body goes.
    /// * `rotation` - how it's rotated.
    /// * `dynamic` - true for a body that moves with physics, false for one fixed in place.
    ///
    /// # Returns
    /// The new body.
    pub fn create(position: Vec3, rotation: Quat, dynamic: bool) -> Body {
        global!("sm.body.createBody").call((position, rotation, dynamic))
    }

    /// Every body.
    ///
    /// # Arguments
    /// * `world` - only bodies in this world. Pass &World::default() for every world.
    ///
    /// # Returns
    /// The bodies.
    pub fn all(world: &World) -> Vec<Body> {
        global!("sm.body.getAllBodies").call((world,))
    }

    /// Groups bodies into the creations they belong to.
    ///
    /// # Arguments
    /// * `bodies` - the bodies to group, in any order.
    ///
    /// # Returns
    /// One list of bodies per creation.
    pub fn creations(bodies: &[Body]) -> Vec<Vec<Body>> {
        global!("sm.body.getCreationsFromBodies").call((bodies,))
    }
}
/// JSON (sm.json).
pub mod json {
    use super::*;

    /// Reads JSON text into a Lua value.
    ///
    /// # Arguments
    /// * `text` - the JSON text.
    ///
    /// # Returns
    /// The value.
    pub fn parse(text: &str) -> Value {
        global!("sm.json.parseJsonString").call((text,))
    }

    /// Turns a Lua value into JSON text.
    ///
    /// # Arguments
    /// * `v` - the value to convert: a table, number, string or bool.
    /// * `pretty` - true to indent the text for reading.
    ///
    /// # Returns
    /// The JSON text.
    pub fn stringify(v: &Value, pretty: bool) -> String {
        global!("sm.json.writeJsonString").call((v, pretty))
    }

    /// Reads a JSON file.
    ///
    /// # Arguments
    /// * `path` - the file's path, such as "$CONTENT_DATA/data.json".
    ///
    /// # Returns
    /// The file's contents.
    pub fn open(path: &str) -> Value {
        global!("sm.json.open").call((path,))
    }

    /// Whether a file exists.
    ///
    /// # Arguments
    /// * `path` - the file's path.
    ///
    /// # Returns
    /// True if it exists.
    pub fn exists(path: &str) -> bool {
        global!("sm.json.fileExists").call((path,))
    }

    /// Writes a table to a JSON file. Only works in folders the game lets mods write to, such as
    /// "$CONTENT_DATA/...".
    ///
    /// # Arguments
    /// * `root` - the table to write; nested tables become JSON objects or arrays.
    /// * `path` - the file's path.
    pub fn save(root: &Value, path: &str) {
        global!("sm.json.save").call((root, path))
    }
}
/// [server] AI units (sm.unit).
pub mod units {
    use super::*;

    /// [server] Creates a creature controlled by AI.
    ///
    /// # Arguments
    /// * `uuid` - the character type's uuid.
    /// * `position` - where its feet go.
    /// * `yaw` - which way it faces, in radians.
    /// * `data` - values passed to its unit script. Pass &Value::nil() for none.
    ///
    /// # Returns
    /// The new unit.
    pub fn create(uuid: Uuid, position: Vec3, yaw: f64, data: &Value) -> Unit {
        global!("sm.unit.createUnit").call((uuid, position, yaw, data))
    }

    /// [server] Every unit.
    ///
    /// # Returns
    /// The units.
    pub fn all() -> Vec<Unit> {
        global!("sm.unit.getAllUnits").call(())
    }

    /// [server] The units near a position.
    ///
    /// # Arguments
    /// * `world` - the world.
    /// * `position` - the center of the area, in world space.
    /// * `range` - the furthest distance, in meters.
    ///
    /// # Returns
    /// The units.
    pub fn in_range(world: &World, position: Vec3, range: f64) -> Vec<Unit> {
        global!("sm.unit.getUnitsInRange").call((world, position, range))
    }

    /// [server] Removes a unit at once, skipping its death.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    pub fn force_destroy(unit: &Unit) {
        global!("sm.unit.forceDestroy").call((unit,))
    }
}
/// [server] Harvestables (sm.harvestable).
pub mod harvestables {
    use super::*;

    /// [server] Places a harvestable.
    ///
    /// # Arguments
    /// * `uuid` - the harvestable's uuid.
    /// * `position` - where it goes.
    /// * `rotation` - how it's rotated.
    ///
    /// # Returns
    /// The new harvestable.
    pub fn create(uuid: Uuid, position: Vec3, rotation: Quat) -> Harvestable {
        global!("sm.harvestable.createHarvestable").call((uuid, position, rotation))
    }

    /// Every harvestable.
    ///
    /// # Returns
    /// The harvestables.
    pub fn all() -> Vec<Harvestable> {
        global!("sm.harvestable.getAllHarvestables").call(())
    }

    /// Finds a kinematic by its Harvestable::initial_hash().
    ///
    /// # Arguments
    /// * `hash` - the hash from Harvestable::initial_hash().
    ///
    /// # Returns
    /// The harvestable, or an empty one if none matches.
    pub fn by_initial_hash(hash: f64) -> Harvestable {
        global!("sm.harvestable.getKinematicByInitialHash").call((hash,))
    }
}
/// Characters (sm.character).
pub mod characters {
    use super::*;

    /// [server] Creates a character for a player. Give it to them with Player::set_character().
    ///
    /// # Arguments
    /// * `player` - the player the character is for.
    /// * `world` - the world to create it in.
    /// * `position` - where its feet go.
    /// * `yaw` - which way it faces, in radians.
    /// * `pitch` - how far it looks up or down, in radians.
    ///
    /// # Returns
    /// The new character.
    pub fn create(player: &Player, world: &World, position: Vec3, yaw: f64, pitch: f64) -> Character {
        global!("sm.character.createCharacter").call((player, world, position, yaw, pitch))
    }
}
/// Scriptable objects (sm.scriptableObject).
pub mod scriptable_objects {
    use super::*;

    /// [server] Creates a scriptable object.
    ///
    /// # Arguments
    /// * `uuid` - the scriptable object's uuid.
    /// * `params` - values passed to its script. Pass &Value::nil() for none.
    ///
    /// # Returns
    /// The new object.
    pub fn create(uuid: Uuid, params: &Value) -> ScriptableObject {
        global!("sm.scriptableObject.createScriptableObject").call((uuid, params))
    }
}
/// Container transactions (sm.container).
pub mod container {
    use super::*;
    pub use super::core_hand::container_hand::*;

    /// [server] Cancels the transaction that's running, so none of its changes apply.
    pub fn abort_transaction() {
        global!("sm.container.abortTransaction").call(())
    }
}
/// Game-wide save data (sm.storage).
pub mod storage {
    use super::*;
    pub use super::core_hand::storage_hand::*;

    /// Reads a value saved under a key.
    ///
    /// # Arguments
    /// * `key` - the name it was saved under.
    ///
    /// # Returns
    /// The value, or nil if none is saved.
    pub fn load(key: &str) -> Value {
        global!("sm.storage.load").call((key,))
    }

    /// The terrain data a world's terrain script saved (terrain_data::save()).
    ///
    /// # Arguments
    /// * `world_id` - the world's id.
    ///
    /// # Returns
    /// The data, or nil.
    pub fn load_terrain_data(world_id: i32) -> Value {
        global!("sm.storage.loadTerrainData").call((world_id,))
    }
}

