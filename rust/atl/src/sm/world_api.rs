// Worlds and what's in them: sm.world, sm.portal, sm.cell, sm.event, sm.message,
// sm.creation, sm.construction, sm.lift, sm.garage, sm.pipeGraph, sm.fire,
// sm.compromised, sm.challenge, sm.menuCreation, sm.achievement, sm.tool and
// sm.clientScriptableObject.
// Copyright (c) 2026 The ATL Team.

use super::*;

/// Creating and finding worlds.
pub mod worlds {
    use super::*;

    /// An area where something in the world changed, as a sphere.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct DirtySphere {
        pub center: Vec3,
        pub radius: f64,
    }

    /// The areas where something in the world changed recently, for example where terrain was dug.
    ///
    /// # Arguments
    /// * `position` - only report areas near this point. Pass None for all.
    /// * `radius` - how near to `position`, in meters. Pass None for the default.
    ///
    /// # Returns
    /// The changed areas.
    pub fn dirty_spheres(position: Option<Vec3>, radius: Option<f64>) -> Vec<DirtySphere> {
        let t: Value = global!("sm.world.getDirtySpheres").call((position, radius));
        if !t.is(crate::Type::Table) {
            return Vec::new();
        }
        (1..=t.length())
            .map(|i| {
                let e = t.field(i);
                DirtySphere { center: e.get("center"), radius: e.number("radius") }
            })
            .collect()
    }

    /// [server] Creates a new world run by a script class, for example
    /// `worlds::create("$CONTENT_DATA/Scripts/World.lua", "World")`.
    ///
    /// # Arguments
    /// * `script_path` - the path of the Lua file defining the world class.
    /// * `class_name` - the world class's name in that file.
    /// * `terrain_params` - values passed to the world's terrain script. Pass &Value::nil() for none.
    /// * `seed` - the world's random seed. Pass None for a random one.
    ///
    /// # Returns
    /// The new world.
    pub fn create(script_path: &str, class_name: &str, terrain_params: &Value, seed: Option<i32>) -> World {
        global!("sm.world.createWorld").call((script_path, class_name, terrain_params, seed))
    }

    /// [server] Loads a world that was created earlier, for example one kept in storage.
    ///
    /// # Arguments
    /// * `w` - a world from worlds::create(), for example one kept in storage.
    ///
    /// # Returns
    /// True if it loaded.
    pub fn load(w: &World) -> bool {
        global!("sm.world.loadWorld").call((w,))
    }

    /// The world the running script is in.
    ///
    /// # Returns
    /// The world.
    pub fn current() -> World {
        global!("sm.world.getCurrentWorld").call(())
    }

    /// [server] The world of a creative save made before custom worlds existed.
    ///
    /// # Returns
    /// The world.
    pub fn legacy_creative_world() -> World {
        global!("sm.world.getLegacyCreativeWorld").call(())
    }
}
/// [server] Portals between worlds (see sm::Portal).
pub mod portals {
    use super::*;

    /// A portal to use and the position to walk to in order to reach it.
    #[derive(Clone, Debug, Default)]
    pub struct BestPortal {
        pub position: Vec3,
        pub portal: Portal,
    }

    /// Finds the portal with the shortest way from a position to another world.
    ///
    /// # Arguments
    /// * `player_world_id` - the id of the world the player is in.
    /// * `target_world_id` - the id of the world to get to.
    /// * `from` - where the player is.
    ///
    /// # Returns
    /// The portal and where to walk, or None if no portal leads there.
    pub fn find_best_to_world(player_world_id: i32, target_world_id: i32, from: Vec3) -> Option<BestPortal> {
        let r = global!("sm.portal.findBestPortalToWorld").call_all((player_world_id, target_world_id, from));
        if r.is_empty() || r[0].is_nil() {
            return None;
        }
        Some(BestPortal { position: r[0].to(), portal: r.get(1).map(|v| v.to()).unwrap_or_default() })
    }

    /// [server] Creates a portal.
    ///
    /// # Arguments
    /// * `dimensions` - the portal's size along x, y and z, in meters.
    ///
    /// # Returns
    /// The portal.
    pub fn create(dimensions: Vec3) -> Portal {
        global!("sm.portal.createPortal").call((dimensions,))
    }

    /// [server] Destroys a portal.
    ///
    /// # Arguments
    /// * `p` - the portal to destroy.
    pub fn destroy(p: &Portal) {
        global!("sm.portal.destroy").call((p,))
    }

    /// [server] Leaves a portal waiting under a name, for a world created later to pick up with
    /// pop_world_hook().
    ///
    /// # Arguments
    /// * `world` - the world the portal leads from.
    /// * `name` - the name to leave it under.
    /// * `portal` - the portal to leave waiting.
    pub fn add_world_hook(world: &World, name: &str, portal: &Portal) {
        global!("sm.portal.addWorldPortalHook").call((world, name, portal))
    }

    /// [server] Picks up a portal that add_world_hook() left under a name.
    ///
    /// # Arguments
    /// * `name` - the name it was left under.
    /// * `world` - the world picking it up. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// The portal, or an empty one if none was left under that name.
    pub fn pop_world_hook(name: &str, world: &World) -> Portal {
        global!("sm.portal.popWorldPortalHook").call((name, world))
    }

    /// [server] Moves everything in one portal's area to another portal.
    ///
    /// # Arguments
    /// * `from` - the portal to move from.
    /// * `to` - the portal to move to.
    /// * `filter` - which kinds of object to move, as a mask. Pass None for everything.
    ///
    /// # Returns
    /// True if the transfer happened.
    pub fn transfer_b_to_b(from: &Portal, to: &Portal, filter: Option<i32>) -> bool {
        global!("sm.portal.transferBToB").call((from, to, filter))
    }
}
/// Contents of a cell, by cell coordinates.
pub mod cell {
    use super::*;

    /// [server] The harvestables in a cell.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `size` - only harvestables of this size class. Pass None for all.
    ///
    /// # Returns
    /// The harvestables.
    pub fn harvestables(x: i32, y: i32, size: Option<i32>) -> Vec<Harvestable> {
        global!("sm.cell.getHarvestables").call((x, y, size))
    }

    /// [server] The harvestables of one kind in a cell.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `uuid` - the harvestable's uuid.
    /// * `size` - only harvestables of this size class. Pass None for all.
    ///
    /// # Returns
    /// The harvestables.
    pub fn harvestables_by_uuid(x: i32, y: i32, uuid: Uuid, size: Option<i32>) -> Vec<Harvestable> {
        global!("sm.cell.getHarvestablesByUuid").call((x, y, uuid, size))
    }

    /// [server] The interactables of one kind in a cell.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `uuid` - the part's uuid.
    ///
    /// # Returns
    /// The interactables.
    pub fn interactables_by_uuid(x: i32, y: i32, uuid: Uuid) -> Vec<Interactable> {
        global!("sm.cell.getInteractablesByUuid").call((x, y, uuid))
    }

    /// [server] The interactables in a cell whose part is any of several kinds.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `uuids` - the parts' uuids.
    ///
    /// # Returns
    /// The interactables.
    pub fn interactables_by_any_uuid(x: i32, y: i32, uuids: &[Uuid]) -> Vec<Interactable> {
        global!("sm.cell.getInteractablesByAnyUuid").call((x, y, uuids))
    }

    /// [server] The interactables in a cell that have a tag.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `tag` - the tag, as set on the parts in the tile editor.
    ///
    /// # Returns
    /// The interactables.
    pub fn interactables_by_tag(x: i32, y: i32, tag: &str) -> Vec<Interactable> {
        global!("sm.cell.getInteractablesByTag").call((x, y, tag))
    }

    /// [server] The interactables in a cell that have all of several tags.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `tags` - the tags; a part must have all of them.
    ///
    /// # Returns
    /// The interactables.
    pub fn interactables_by_tags(x: i32, y: i32, tags: &[String]) -> Vec<Interactable> {
        global!("sm.cell.getInteractablesByTags").call((x, y, tags))
    }

    /// The terrain nodes in a cell that have a tag. Nodes are points placed in tiles for scripts to
    /// use.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `tag` - the tag, as set on the nodes in the tile editor.
    /// * `world` - the world. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// A list of node tables, each with position, rotation, scale, params and tags.
    pub fn nodes_by_tag(x: i32, y: i32, tag: &str, world: &World) -> Value {
        global!("sm.cell.getNodesByTag").call((x, y, tag, world))
    }

    /// The terrain nodes in a cell that have all of several tags.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `tags` - the tags; a node must have all of them.
    /// * `world` - the world. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// A list of node tables.
    pub fn nodes_by_tags(x: i32, y: i32, tags: &[String], world: &World) -> Value {
        global!("sm.cell.getNodesByTags").call((x, y, tags, world))
    }

    /// The tags of a cell, set in its tile.
    ///
    /// # Arguments
    /// * `x` - the cell's x coordinate.
    /// * `y` - the cell's y coordinate.
    /// * `world` - the world. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// The tags.
    pub fn tags(x: i32, y: i32, world: &World) -> Vec<String> {
        global!("sm.cell.getTags").call((x, y, world))
    }
}
/// Importing and exporting blueprints.
pub mod creation {
    use super::*;

    /// Where to put an imported blueprint: `position` and `rotation`, or `import_transforms` to keep the
    /// positions saved in the blueprint itself.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct ImportOptions {
        pub position: Option<Vec3>,
        pub rotation: Option<Quat>,

        /// Keep the blueprint's own transforms.
        pub import_transforms: Option<bool>,
    }

    /// [server] Builds a blueprint file's creation in a world.
    ///
    /// # Arguments
    /// * `world` - the world to build it in.
    /// * `path` - the blueprint file's path.
    /// * `o` - where to place it.
    /// * `indestructible` - true to make the creation indestructible. Pass None for the default.
    ///
    /// # Returns
    /// The creation's bodies.
    pub fn import_from_file(world: &World, path: &str, o: &ImportOptions, indestructible: Option<bool>) -> Vec<Body> {
        global!("sm.creation.importFromFile").call((world, path, o.position, o.rotation, o.import_transforms, indestructible))
    }

    /// [server] Builds a creation from blueprint JSON text.
    ///
    /// # Arguments
    /// * `world` - the world to build it in.
    /// * `json` - the blueprint, as JSON text.
    /// * `o` - where to place it.
    /// * `force_inactive` - true to keep its parts switched off. Pass None for the default.
    ///
    /// # Returns
    /// The creation's bodies.
    pub fn import_from_string(world: &World, json: &str, o: &ImportOptions, force_inactive: Option<bool>) -> Vec<Body> {
        global!("sm.creation.importFromString").call((world, json, o.position, o.rotation, o.import_transforms, force_inactive))
    }

    /// [server] Saves a creation as blueprint JSON text.
    ///
    /// # Arguments
    /// * `body` - any body of the creation.
    /// * `export_transforms` - true to save where the creation is in the world.
    /// * `force_dynamic` - true to save it as movable even if it's static.
    ///
    /// # Returns
    /// The blueprint JSON.
    pub fn export_to_string(body: &Body, export_transforms: bool, force_dynamic: bool) -> String {
        global!("sm.creation.exportToString").call((body, export_transforms, force_dynamic))
    }

    /// [server] Saves a creation as a blueprint table.
    ///
    /// # Arguments
    /// * `body` - any body of the creation.
    /// * `export_transforms` - true to save where the creation is in the world.
    /// * `force_dynamic` - true to save it as movable even if it's static.
    ///
    /// # Returns
    /// The blueprint table.
    pub fn export_to_table(body: &Body, export_transforms: bool, force_dynamic: bool) -> Value {
        global!("sm.creation.exportToTable").call((body, export_transforms, force_dynamic))
    }

    /// What it costs to build a blueprint file.
    ///
    /// # Arguments
    /// * `path` - the blueprint file's path.
    /// * `body_id` - only count one body. Pass None for the whole blueprint.
    ///
    /// # Returns
    /// A table of item uuid to quantity.
    pub fn blueprint_cost(path: &str, body_id: Option<i32>) -> Value {
        global!("sm.creation.getBlueprintCost").call((path, body_id))
    }

    /// What it costs to build a blueprint table.
    ///
    /// # Arguments
    /// * `blueprint` - the blueprint table.
    /// * `body_id` - only count one body. Pass None for the whole blueprint.
    ///
    /// # Returns
    /// A table of item uuid to quantity.
    pub fn blueprint_cost_of(blueprint: &Value, body_id: Option<i32>) -> Value {
        global!("sm.creation.getBlueprintCost").call((blueprint, body_id))
    }

    /// [server] Builds an item made of several shapes at a place in the world.
    ///
    /// # Arguments
    /// * `shape` - the item's uuid.
    /// * `world_position` - where to build it.
    /// * `world_rotation` - how to rotate it.
    /// * `local_position` - an extra offset. Pass None for none.
    /// * `local_rotation` - an extra rotation. Pass None for none.
    pub fn build_multi_shape(shape: Uuid, world_position: Vec3, world_rotation: Quat, local_position: Option<Vec3>, local_rotation: Option<Quat>) {
        global!("sm.creation.buildMultiShape").call((shape, world_position, world_rotation, local_position, local_rotation))
    }
}
/// [server] Lifts not owned by a player.
pub mod lifts {
    use super::*;

    /// [server] Places a lift that no player owns.
    ///
    /// # Arguments
    /// * `world` - the world to place it in.
    /// * `position` - where to place it.
    /// * `body` - a creation to put on it. Pass &Body::default() for none.
    /// * `level` - the lift's height. Pass None for the default.
    /// * `rotation` - the lift's rotation step. Pass None for the default.
    pub fn create_non_player(world: &World, position: Vec3, body: &Body, level: Option<i32>, rotation: Option<i32>) {
        global!("sm.lift.createNonPlayerLift").call((world, position, body, level, rotation))
    }

    /// [server] Puts a creation on an invisible lift, holding it in place (see
    /// Body::is_on_virtual_lift()).
    ///
    /// # Arguments
    /// * `world` - the world the creation is in.
    /// * `body` - any body of the creation.
    pub fn create_virtual(world: &World, body: &Body) {
        global!("sm.lift.createVirtualLift").call((world, body))
    }
}

object!(
/// An area where blueprints can be imported, like the Survival garage. A garage tracks one
/// blueprint at a time and checks whether its creation fits.
pub Garage = "Garage"
);
impl Garage {
    /// Where the garage is.
    ///
    /// # Returns
    /// The position.
    pub fn position(&self) -> Vec3 {
        self.method("getPosition", ())
    }

    /// Whether a blueprint is being tracked.
    ///
    /// # Returns
    /// True while one is tracked.
    pub fn has_active_tracking(&self) -> bool {
        self.method("hasActiveTracking", ())
    }

    /// A number that changes every time the tracked blueprint changes, for noticing changes.
    ///
    /// # Returns
    /// The revision.
    pub fn tracking_revision(&self) -> i32 {
        self.method("getTrackingRevision", ())
    }

    /// [client] Starts tracking a blueprint, and shares it with the other players.
    ///
    /// # Arguments
    /// * `path` - the blueprint file's path.
    pub fn track_blueprint(&self, path: &str) {
        self.method("trackBlueprint", (path,))
    }

    /// Stops tracking the blueprint.
    pub fn untrack_blueprint(&self) {
        self.method("untrackBlueprint", ())
    }

    /// Whether the tracked creation fits in the garage.
    ///
    /// # Returns
    /// True or false, or None if no blueprint is tracked.
    pub fn creation_fits(&self) -> Option<bool> {
        self.method("creationFits", ())
    }

    /// Where the tracked creation would be placed.
    ///
    /// # Returns
    /// The position, or None if no blueprint is tracked.
    pub fn placement(&self) -> Option<Vec3> {
        self.method("getPlacement", ())
    }

    /// Builds the tracked blueprint in the garage.
    pub fn import_blueprint(&self) {
        self.method("importBlueprint", ())
    }
}
pub mod garages {
    use super::*;

    /// Creates a garage.
    ///
    /// # Arguments
    /// * `id` - your id for the garage.
    /// * `world` - the world it's in.
    /// * `half_extents` - half its size along x, y and z.
    /// * `position` - its center.
    ///
    /// # Returns
    /// The garage.
    pub fn create(id: i32, world: &World, half_extents: Vec3, position: Vec3) -> Garage {
        global!("sm.garage.createGarage").call((id, world, half_extents, position))
    }

    /// Finds a garage by id.
    ///
    /// # Arguments
    /// * `id` - the garage's id.
    ///
    /// # Returns
    /// The garage, or an empty one if there is none with that id.
    pub fn get(id: i32) -> Garage {
        global!("sm.garage.getGarage").call((id,))
    }
}
/// Pipe networks between containers. `requester` is the shape asking.
pub mod pipe_graph {
    use super::*;

    /// Finds a piped container with room for some items.
    ///
    /// # Arguments
    /// * `requester` - the shape asking.
    /// * `items` - the items to store.
    ///
    /// # Returns
    /// The container's shape, or an empty one if none has room.
    pub fn container_to_collect_to(requester: &Shape, items: &[Item]) -> Shape {
        let uuids: Vec<Uuid> = items.iter().map(|i| i.uuid).collect();
        let quantities: Vec<i32> = items.iter().map(|i| i.quantity).collect();
        global!("sm.pipeGraph.getContainerShapeToCollectTo").call((requester, uuids, quantities))
    }

    /// The containers piped into a shape.
    ///
    /// # Arguments
    /// * `requester` - the shape whose inputs to list, such as a craftbot.
    ///
    /// # Returns
    /// The container shapes.
    pub fn input_containers(requester: &Shape) -> Vec<Shape> {
        global!("sm.pipeGraph.getInputContainers").call((requester,))
    }

    /// The containers a shape pipes out to.
    ///
    /// # Arguments
    /// * `requester` - the shape whose outputs to list.
    ///
    /// # Returns
    /// The container shapes.
    pub fn output_containers(requester: &Shape) -> Vec<Shape> {
        global!("sm.pipeGraph.getOutputContainers").call((requester,))
    }

    /// The containers piped to an interactable that can hold the same items as it.
    ///
    /// # Arguments
    /// * `origin` - the interactable to start from, such as a container part.
    ///
    /// # Returns
    /// The containers.
    pub fn matching_piped_containers(origin: &Interactable) -> Vec<Container> {
        global!("sm.pipeGraph.getMatchingPipedContainers").call((origin,))
    }

    /// Finds a piped container holding enough of an item.
    ///
    /// # Arguments
    /// * `requester` - the shape asking.
    /// * `item` - the item's uuid.
    /// * `quantity` - how many are needed.
    ///
    /// # Returns
    /// The container's shape, or an empty one if none has enough.
    pub fn container_to_spend_from(requester: &Shape, item: Uuid, quantity: i32) -> Shape {
        global!("sm.pipeGraph.getContainerShapeToSpendFrom").call((requester, item, quantity))
    }

    /// [client] The pipes between two shapes.
    ///
    /// # Arguments
    /// * `requester` - the shape at one end.
    /// * `target` - the shape at the other end.
    /// * `direction` - which way to follow the pipes. Pass None for the default.
    ///
    /// # Returns
    /// The pipe shapes along the way.
    pub fn container_path(requester: &Shape, target: &Shape, direction: Option<i32>) -> Vec<Shape> {
        global!("sm.pipeGraph.getContainerPath").call((requester, target, direction))
    }

    /// [client] Makes the pipes between two shapes glow, as when items travel through them.
    ///
    /// # Arguments
    /// * `requester` - the shape at one end.
    /// * `target` - the shape at the other end.
    /// * `uv_index` - the glow pattern.
    /// * `glow` - how brightly they glow.
    pub fn request_lighting_override(requester: &Shape, target: &Shape, uv_index: i32, glow: f64) {
        global!("sm.pipeGraph.requestLightingOverride").call((requester, target, uv_index, glow))
    }

    /// [client] Stops a glow that request_lighting_override() started.
    ///
    /// # Arguments
    /// * `requester` - the shape the glow was started for.
    pub fn release_lighting_override(requester: &Shape) {
        global!("sm.pipeGraph.releaseLightingOverride").call((requester,))
    }

    /// [server] Gives a shape a crafting task that keeps running while it's unloaded.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    /// * `recipe` - the recipe table.
    /// * `parallel` - true to run alongside its other tasks. Pass None for the default.
    pub fn set_automated_task(requester: &Shape, recipe: &Value, parallel: Option<bool>) {
        global!("sm.pipeGraph.setAutomatedTask").call((requester, recipe, parallel))
    }

    /// [server] Removes the automated task that makes an item.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    /// * `item` - the item the task makes.
    pub fn remove_automated_task(requester: &Shape, item: Uuid) {
        global!("sm.pipeGraph.removeAutomatedTask").call((requester, item))
    }

    /// [server] Removes every automated task of a shape.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    pub fn remove_automated_tasks(requester: &Shape) {
        global!("sm.pipeGraph.removeAutomatedTasks").call((requester,))
    }

    /// [server] Limits how many automated tasks a shape runs at once.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    /// * `amount` - the most tasks at once.
    pub fn set_parallel_limit(requester: &Shape, amount: i32) {
        global!("sm.pipeGraph.setParallelLimit").call((requester, amount))
    }

    /// [server] Sets the conditions a shape must meet to keep crafting, such as being powered.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    /// * `condition` - the condition table.
    pub fn set_interactable_condition(requester: &Shape, condition: &Value) {
        global!("sm.pipeGraph.setInteractableCondition").call((requester, condition))
    }

    /// [server] How much of a shape's crafting conditions is left.
    ///
    /// # Arguments
    /// * `requester` - the crafting shape.
    ///
    /// # Returns
    /// The remaining ticks per condition.
    pub fn interactable_condition_ticks(requester: &Shape) -> Value {
        global!("sm.pipeGraph.getInteractableConditionTicks").call((requester,))
    }
}
/// [server] Fire.
pub mod fire {
    use super::*;

    /// [server] Whether anything is burning in an area.
    ///
    /// # Arguments
    /// * `position` - the area's center.
    /// * `radius` - the area's radius, in meters.
    /// * `world` - the world to check.
    ///
    /// # Returns
    /// True if something burns there.
    pub fn is_area_burning(position: Vec3, radius: f64, world: &World) -> bool {
        global!("sm.fire.isAreaBurning").call((position, radius, world))
    }

    /// [server] Sets fire to everything flammable in an area.
    ///
    /// # Arguments
    /// * `position` - the area's center.
    /// * `radius` - the area's radius, in meters.
    /// * `flag` - the game's ignite flag. Pass None for the default.
    /// * `world` - the world. Pass &World::default() for the current world.
    pub fn ignite_sphere(position: Vec3, radius: f64, flag: Option<bool>, world: &World) {
        global!("sm.fire.igniteSphere").call((position, radius, flag, world))
    }

    /// [server] Every shape that is burning.
    ///
    /// # Returns
    /// The shapes.
    pub fn burning_shapes() -> Vec<Shape> {
        global!("sm.fire.getBurningShapes").call(())
    }

    /// [server] Limits how many fires can burn at once.
    ///
    /// # Arguments
    /// * `limit` - the most fires.
    pub fn set_limit(limit: i32) {
        global!("sm.fire.setFireLimit").call((limit,))
    }
}
/// [server] Compromised (structurally weakened) shapes.
pub mod compromised {
    use super::*;

    /// [server] Weakens a shape in an area.
    ///
    /// # Arguments
    /// * `position` - the area's center.
    /// * `radius` - the area's radius, in meters.
    ///
    /// # Returns
    /// True if a shape was found and weakened.
    pub fn compromise_shape_in_sphere(position: Vec3, radius: f64) -> bool {
        global!("sm.compromised.compromiseShapeInSphere").call((position, radius))
    }

    /// [server] Every weakened shape.
    ///
    /// # Arguments
    /// * `world` - the world. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// The shapes.
    pub fn shapes(world: &World) -> Vec<Shape> {
        global!("sm.compromised.getCompromisedShapes").call((world,))
    }

    /// [server] Whether a world has any weakened shapes.
    ///
    /// # Arguments
    /// * `world` - the world to check.
    ///
    /// # Returns
    /// True if there are some.
    pub fn any(world: &World) -> bool {
        global!("sm.compromised.hasCompromisedShapes").call((world,))
    }
}
/// Challenge mode. All [server] except isMasterMechanicTrial.
pub mod challenge {
    use super::*;

    /// [server] Starts the challenge in a world.
    ///
    /// # Arguments
    /// * `world` - the world whose challenge to start.
    pub fn start(world: &World) {
        global!("sm.challenge.start").call((world,))
    }

    /// [server] Stops the challenge.
    pub fn stop() {
        global!("sm.challenge.stop").call(())
    }

    /// [server] Whether the challenge has started.
    ///
    /// # Returns
    /// True once it's started.
    pub fn has_started() -> bool {
        global!("sm.challenge.hasStarted").call(())
    }

    /// [server] Records that a level was completed.
    ///
    /// # Arguments
    /// * `level` - the level's uuid.
    /// * `time` - how long it took, in seconds.
    /// * `save` - data to keep for the level.
    pub fn level_completed(level: Uuid, time: f64, save: &Value) {
        global!("sm.challenge.levelCompleted").call((level, time, save))
    }

    /// [server] A level's best completion time.
    ///
    /// # Arguments
    /// * `level` - the level's uuid.
    ///
    /// # Returns
    /// The time, in seconds.
    pub fn completion_time(level: Uuid) -> f64 {
        global!("sm.challenge.getCompletionTime").call((level,))
    }

    /// [server] The data kept for a level.
    ///
    /// # Arguments
    /// * `level` - the level's uuid.
    ///
    /// # Returns
    /// The data, or nil.
    pub fn save_data(level: Uuid) -> Value {
        global!("sm.challenge.getSaveData").call((level,))
    }

    /// [server] Turns a "$CONTENT_DATA/..." path into one the main game can open.
    ///
    /// # Arguments
    /// * `path` - a path starting with "$CONTENT_DATA/".
    ///
    /// # Returns
    /// The resolved path.
    pub fn resolve_content_path(path: &str) -> String {
        global!("sm.challenge.resolveContentPath").call((path,))
    }

    /// [server] Takes a screenshot for the level.
    ///
    /// # Arguments
    /// * `width` - the picture's width, in pixels.
    /// * `height` - the picture's height, in pixels.
    /// * `rotation` - the camera's rotation step.
    pub fn take_picture(width: i32, height: i32, rotation: i32) {
        global!("sm.challenge.takePicture").call((width, height, rotation))
    }

    /// [server] Takes the screenshots shown in the challenge menu.
    pub fn take_pictures_for_menu() {
        global!("sm.challenge.takePicturesForMenu").call(())
    }

    /// [client] Whether this is a Master Mechanic trial.
    ///
    /// # Returns
    /// True in a trial.
    pub fn is_master_mechanic_trial() -> bool {
        global!("sm.challenge.isMasterMechanicTrial").call(())
    }
}
/// [server] The creation shown in the main menu.
pub mod menu_creation {
    use super::*;

    /// [server] Loads the saved menu creation.
    ///
    /// # Returns
    /// The creation's data.
    pub fn load() -> Value {
        global!("sm.menuCreation.load").call(())
    }

    /// [server] Saves blueprints as the menu creation.
    ///
    /// # Arguments
    /// * `blueprints` - the blueprints, as JSON text.
    pub fn save(blueprints: &[String]) {
        global!("sm.menuCreation.save").call((blueprints,))
    }
}
/// Steam achievements and stats (official content only). `playerIds` defaults to everyone.
pub mod achievement {
    use super::*;

    /// Adds to a decimal stat.
    ///
    /// # Arguments
    /// * `uuid` - the stat's id.
    /// * `value` - how much to add.
    /// * `player_ids` - the players to update. Pass None for everyone.
    pub fn add_float(uuid: &str, value: f64, player_ids: Option<Vec<i32>>) {
        global!("sm.achievement.addf").call((uuid, value, player_ids))
    }

    /// Adds to a whole-number stat.
    ///
    /// # Arguments
    /// * `uuid` - the stat's id.
    /// * `value` - how much to add.
    /// * `player_ids` - the players to update. Pass None for everyone.
    pub fn add_int(uuid: &str, value: i32, player_ids: Option<Vec<i32>>) {
        global!("sm.achievement.addi").call((uuid, value, player_ids))
    }

    /// Sets a decimal stat.
    ///
    /// # Arguments
    /// * `uuid` - the stat's id.
    /// * `value` - the new value.
    /// * `player_ids` - the players to update. Pass None for everyone.
    pub fn set_float(uuid: &str, value: f64, player_ids: Option<Vec<i32>>) {
        global!("sm.achievement.setf").call((uuid, value, player_ids))
    }

    /// Sets a whole-number stat.
    ///
    /// # Arguments
    /// * `uuid` - the stat's id.
    /// * `value` - the new value.
    /// * `player_ids` - the players to update. Pass None for everyone.
    pub fn set_int(uuid: &str, value: i32, player_ids: Option<Vec<i32>>) {
        global!("sm.achievement.seti").call((uuid, value, player_ids))
    }

    /// Sends data to an achievement's tracking context.
    ///
    /// # Arguments
    /// * `name` - the context's name.
    /// * `data` - a table of values for the context, as the achievement expects.
    /// * `player_ids` - the players to update. Pass None for everyone.
    pub fn push_to_context(name: &str, data: &Value, player_ids: Option<Vec<i32>>) {
        global!("sm.achievement.pushToContext").call((name, data, player_ids))
    }
}
/// Tool helpers (lift placement, paint palette, forced tools).
pub mod tool {
    use super::*;

    /// The result of check_lift_collision(): whether the lift would hit something, and the level it
    /// would sit at.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct LiftCheck {
        pub collides: bool,
        pub level: i32,
    }

    /// Checks whether a lift carrying a creation would hit something at a place.
    ///
    /// # Arguments
    /// * `creation` - the creation's bodies.
    /// * `position` - where the lift would be.
    /// * `rotation` - the lift's rotation step.
    ///
    /// # Returns
    /// Whether it collides, and the level it would sit at.
    pub fn check_lift_collision(creation: &[Body], position: Vec3, rotation: i32) -> LiftCheck {
        let r = global!("sm.tool.checkLiftCollision").call_all((creation, position, rotation));
        LiftCheck {
            collides: r.first().is_some_and(|v| v.truthy()),
            level: r.get(1).map_or(0, |v| v.to_number() as i32),
        }
    }

    /// Whether a tool with a uuid exists.
    ///
    /// # Arguments
    /// * `uuid` - the tool's uuid.
    ///
    /// # Returns
    /// True if it exists.
    pub fn exists(uuid: Uuid) -> bool {
        global!("sm.tool.uuidExists").call((uuid,))
    }

    /// The highest level a lift can be raised to.
    ///
    /// # Returns
    /// The level.
    pub fn lift_max_level() -> i32 {
        global!("sm.tool.getLiftMaxLevel").call(())
    }

    /// Checks whether a lift carrying a creation would hit something at one level.
    ///
    /// # Arguments
    /// * `creation` - the creation's bodies.
    /// * `position` - where the lift would be.
    /// * `rotation` - the lift's rotation step.
    /// * `level` - the lift's level.
    /// * `time_stamp` - the time of the check, for caching.
    ///
    /// # Returns
    /// True if it collides.
    pub fn check_lift_collision_at_level(creation: &[Body], position: Vec3, rotation: i32, level: i32, time_stamp: i32) -> bool {
        global!("sm.tool.checkLiftCollisionAtLevel").call((creation, position, rotation, level, time_stamp))
    }

    /// Finds the paint tool's palette column whose color is closest to a color.
    ///
    /// # Arguments
    /// * `uint_rgba` - the color, as Color::uint_rgba() gives it.
    ///
    /// # Returns
    /// The column's index.
    pub fn paint_palette_column(uint_rgba: u32) -> i32 {
        global!("sm.tool.findPaintToolPaletteColumnIndex").call((uint_rgba,))
    }

    /// [client] Makes the local player hold a tool until unforce() is called.
    ///
    /// # Arguments
    /// * `t` - the tool to hold.
    pub fn force(t: &Tool) {
        global!("sm.tool.forceTool").call((t,))
    }

    /// [client] Releases the tool force() made the player hold.
    pub fn unforce() {
        global!("sm.tool.forceTool").call((Nil,))
    }

    /// [client] Loads models ahead of time so they appear without a delay when first used.
    ///
    /// # Arguments
    /// * `rends` - the renderable paths.
    pub fn preload_renderables(rends: &[String]) {
        global!("sm.tool.preloadRenderables").call((rends,))
    }
}
pub mod client_scriptable_objects {
    use super::*;

    /// [client] Creates a scriptable object only this client has.
    ///
    /// # Arguments
    /// * `uuid` - the scriptable object's uuid.
    /// * `params` - values passed to its script. Pass &Value::nil() for none.
    /// * `world` - the world. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// The object.
    pub fn create(uuid: Uuid, params: &Value, world: &World) -> ClientScriptableObject {
        global!("sm.clientScriptableObject.createScriptableObject").call((uuid, params, world))
    }
}


/// Garage contents.
#[derive(Clone, Debug, Default)]
pub struct GarageBlueprint {
    pub name: String,
    pub json: Value,
}

fn table_aabb(t: &Value) -> Aabb {
    if t.is_nil() {
        return Aabb::default();
    }
    Aabb { min: t.get(1), max: t.get(2) }
}

impl Garage {
    /// The area the garage covers.
    ///
    /// # Returns
    /// Its minimum and maximum corners.
    pub fn bounds(&self) -> Aabb {
        table_aabb(&self.method("getGarageBounds", ()))
    }

    /// Reads the tracked blueprint.
    ///
    /// # Returns
    /// Its name and contents.
    pub fn tracked_blueprint(&self) -> GarageBlueprint {
        let r = self.value().method_all("getTrackedBlueprint", ());
        GarageBlueprint {
            name: r.first().map(|v| v.to_lua_string()).unwrap_or_default(),
            json: r.get(1).cloned().unwrap_or_default(),
        }
    }

    /// The size of the tracked blueprint's creation.
    ///
    /// # Returns
    /// Its minimum and maximum corners.
    pub fn blueprint_bounds(&self) -> Aabb {
        table_aabb(&self.method("getBlueprintBounds", ()))
    }
}

/// Calls method `callback(args)` on another object's script. Network rules apply: a server
/// call reaches the server side, a client call the client side. For a Rust script,
/// `callback` is a method registered with methods(...). Each function returns true if the
/// event was sent.
pub mod event {
    use super::*;

    /// Optional settings for an event: `event_type` (the game's event type number) and `pause_save`
    /// (whether the event pauses saving until it's handled).
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Options {
        pub event_type: Option<i32>,
        pub pause_save: Option<bool>,
    }

    /// Calls a method on the game script.
    ///
    /// # Arguments
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_game(callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToGame").call((callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a world's script.
    ///
    /// # Arguments
    /// * `w` - the world whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_world(w: &World, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToWorld").call((w, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a player's script.
    ///
    /// # Arguments
    /// * `p` - the player whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_player(p: &Player, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToPlayer").call((p, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a character's script.
    ///
    /// # Arguments
    /// * `c` - the character whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_character(c: &Character, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToCharacter").call((c, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on the script of a part's interactable.
    ///
    /// # Arguments
    /// * `i` - the interactable whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_interactable(i: &Interactable, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToInteractable").call((i, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a harvestable's script.
    ///
    /// # Arguments
    /// * `h` - the harvestable whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_harvestable(h: &Harvestable, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToHarvestable").call((h, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a unit's script.
    ///
    /// # Arguments
    /// * `u` - the unit whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_unit(u: &Unit, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToUnit").call((u, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a tool's script.
    ///
    /// # Arguments
    /// * `t` - the tool whose script receives the call.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_tool(t: &Tool, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToTool").call((t, callback, args, o.event_type, o.pause_save))
    }

    /// Calls a method on a scriptable object's script.
    ///
    /// # Arguments
    /// * `so` - the scriptable object.
    /// * `callback` - the method's name.
    /// * `args` - the value passed to the method. Pass Value::nil() for nil.
    /// * `o` - optional event settings.
    ///
    /// # Returns
    /// True if the event was sent.
    pub fn to_scriptable_object(so: &ScriptableObject, callback: &str, args: impl IntoLua, o: &Options) -> bool {
        global!("sm.event.sendToScriptableObject").call((so, callback, args, o.event_type, o.pause_save))
    }
}

/// [server] Publish/subscribe between scripts.
pub mod message {
    use super::*;

    /// [server] Sends data to every script subscribed to a key.
    ///
    /// # Arguments
    /// * `key` - the name scripts subscribe to with message::subscribe().
    /// * `data` - the value to send. Pass Value::nil() for nil.
    pub fn send(key: &str, data: impl IntoLua) {
        global!("sm.message.send").call::<()>((key, data))
    }

    /// [server] Makes the running script receive every message sent under a key.
    ///
    /// # Arguments
    /// * `key` - the name to listen to, as used with message::send().
    /// * `f` - called with the game's arguments for each message, including the data.
    pub fn subscribe(key: &str, mut f: impl FnMut(Value) + 'static) {
        global!("sm.message.subscribe").call::<()>((key, bind_callback(move |a: &Value| f(a.clone()))))
    }
}

/// Building blocks onto shapes, joints, bodies or terrain.
pub mod construction {
    use super::*;

    /// [server] Places a block onto a lift, shape or joint.
    ///
    /// # Arguments
    /// * `uuid` - the block's uuid.
    /// * `local_position` - where to place it, relative to `on`.
    /// * `on` - the lift, shape or joint to build on.
    pub fn build_block(uuid: Uuid, local_position: Vec3, on: &impl IntoLua) {
        global!("sm.construction.buildBlock").call::<()>((uuid, local_position, on))
    }

    /// Checks whether a block could be placed somewhere.
    ///
    /// # Arguments
    /// * `uuid` - the block's uuid.
    /// * `local_position` - where it would go, relative to `on`.
    /// * `local_normal` - the direction of the surface it's placed on.
    /// * `on` - the lift, shape or joint it would be built on.
    ///
    /// # Returns
    /// True if it can be placed there.
    pub fn validate_local_position(uuid: Uuid, local_position: Vec3, local_normal: Vec3, on: &impl IntoLua) -> bool {
        global!("sm.construction.validateLocalPosition").call((uuid, local_position, local_normal, on))
    }
}
