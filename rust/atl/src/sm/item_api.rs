// sm.item: static information about item and shape uuids.
// Copyright (c) 2026 The ATL Team.

use super::*;

pub mod item {
    use super::*;

    /// An item's ratings from 1 to 10, as shown in the inventory: density, durability, friction and
    /// buoyancy.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Ratings {
        pub density: i32,
        pub durability: i32,
        pub friction: i32,
        pub buoyancy: i32,
    }

    /// Reads an item's four ratings.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The density, durability, friction and buoyancy ratings.
    pub fn ratings(u: Uuid) -> Ratings {
        Ratings {
            density: global!("sm.item.getDensityRating").call((u,)),
            durability: global!("sm.item.getDurabilityRating").call((u,)),
            friction: global!("sm.item.getFrictionRating").call((u,)),
            buoyancy: global!("sm.item.getBuoyancyRating").call((u,)),
        }
    }

    /// What a character-shape item places: such items spawn a character (for example a farmbot statue)
    /// instead of a shape.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct CharacterShape {
        pub character_uuid: Uuid,
        pub placement_sphere_radius: f64,
    }

    /// Reads what character an item places.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The character's uuid and placement radius, or an empty result if the item isn't a character
    /// shape.
    pub fn character_shape(u: Uuid) -> CharacterShape {
        let t: Value = global!("sm.item.getCharacterShape").call((u,));
        if t.is_nil() {
            return CharacterShape::default();
        }
        CharacterShape { character_uuid: t.get("characterUuid"), placement_sphere_radius: t.number("placementSphereRadius") }
    }

    /// Whether an item is a block, the kind that can be built in any size.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a block.
    pub fn is_block(u: Uuid) -> bool {
        global!("sm.item.isBlock").call((u,))
    }

    /// Whether an item is a part: a fixed-size shape such as a seat, engine or light.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a part.
    pub fn is_part(u: Uuid) -> bool {
        global!("sm.item.isPart").call((u,))
    }

    /// Whether an item is a tool, such as the sledgehammer or a weld tool.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a tool.
    pub fn is_tool(u: Uuid) -> bool {
        global!("sm.item.isTool").call((u,))
    }

    /// Whether an item is a joint, such as a bearing or piston.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a joint.
    pub fn is_joint(u: Uuid) -> bool {
        global!("sm.item.isJoint").call((u,))
    }

    /// Whether an item is a part that a harvestable is made of, such as a piece of a tree.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a harvestable part.
    pub fn is_harvestable_part(u: Uuid) -> bool {
        global!("sm.item.isHarvestablePart").call((u,))
    }

    /// Whether an item can catch fire.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True if it can burn.
    pub fn is_flammable(u: Uuid) -> bool {
        global!("sm.item.isFlammable").call((u,))
    }

    /// The item's name, as shown in the inventory, in the player's language.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The name.
    pub fn title(u: Uuid) -> String {
        global!("sm.shape.getShapeTitle").call((u,))
    }

    /// The item's description, as shown in the inventory, in the player's language.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The description.
    pub fn description(u: Uuid) -> String {
        global!("sm.shape.getShapeDescription").call((u,))
    }

    /// How many of the item fit in one inventory slot.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The stack size.
    pub fn stack_size(u: Uuid) -> i32 {
        global!("sm.item.getStackSize").call((u,))
    }

    /// The item's quality level, which decides which tools and lifts can handle it in Survival.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The quality level.
    pub fn quality_level(u: Uuid) -> i32 {
        global!("sm.item.getQualityLevel").call((u,))
    }

    /// The name of the item's physics material, such as "Wood" or "Metal", which sets its sounds and
    /// effects.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The material name.
    pub fn material(u: Uuid) -> String {
        global!("sm.item.getMaterial").call((u,))
    }

    /// The id of the item's physics material.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The material id.
    pub fn material_id(u: Uuid) -> i32 {
        global!("sm.item.getMaterialId").call((u,))
    }

    /// The size of a part, in blocks.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The size along x, y and z.
    pub fn size(u: Uuid) -> Vec3 {
        global!("sm.item.getShapeSize").call((u,))
    }

    /// Where the part's origin is inside its bounding box, in blocks.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The offset.
    pub fn offset(u: Uuid) -> Vec3 {
        global!("sm.item.getShapeOffset").call((u,))
    }

    /// The color an item has when it's first placed.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The color.
    pub fn default_color(u: Uuid) -> Color {
        global!("sm.item.getShapeDefaultColor").call((u,))
    }

    /// The rotation a part gets when placed with one of its rotation steps, as the player rotates it
    /// while building.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    /// * `rotation_index` - which rotation step; 0 is the default.
    ///
    /// # Returns
    /// The rotation, relative to the surface it's placed on.
    pub fn rotation(u: Uuid, rotation_index: i32) -> Quat {
        global!("sm.item.getShapeRotation").call((u, rotation_index))
    }

    /// The item's feature data from its definition, which describes what it does in Survival.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The feature data table, or nil if the item has none.
    pub fn feature_data(u: Uuid) -> Value {
        global!("sm.item.getFeatureData").call((u,))
    }

    /// How an item works as food: the health, food and water it gives.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The edible data table, or nil if the item can't be eaten.
    pub fn edible(u: Uuid) -> Value {
        global!("sm.item.getEdible").call((u,))
    }

    /// How an item works as a seed: what grows from it.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// The plantable data table, or nil if the item can't be planted.
    pub fn plantable(u: Uuid) -> Value {
        global!("sm.item.getPlantable").call((u,))
    }

    /// Lists every interactable item of one type.
    ///
    /// # Arguments
    /// * `kind` - the interactable type, such as "chest", "engine" or "seat".
    ///
    /// # Returns
    /// The uuids of every item of that type.
    pub fn interactables_of_type(kind: &str) -> Vec<Uuid> {
        global!("sm.item.getInteractablesUuidsOfType").call((kind,))
    }

    /// Lists every item that can be planted.
    ///
    /// # Returns
    /// The uuids of the plantable items.
    pub fn plantables() -> Vec<Uuid> {
        global!("sm.item.getPlantableUuids").call(())
    }

    /// Whether an item is made of several shapes, like a prefab of parts that are placed together.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    ///
    /// # Returns
    /// True for a multi-shape item.
    pub fn is_multi_shape(u: Uuid) -> bool {
        global!("sm.item.isMultiShape").call((u,))
    }

    /// [client] Starts tracking an item, so the game reports when the player places or uses it.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    /// * `kind` - what to track, from sm.item.trackingType.
    pub fn add_tracked(u: Uuid, kind: i32) {
        global!("sm.item.addTrackedItem").call((u, kind))
    }

    /// [client] Stops tracking an item that add_tracked() started tracking.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    /// * `kind` - the tracking type it was added with.
    pub fn remove_tracked(u: Uuid, kind: i32) {
        global!("sm.item.removeTrackedItem").call((u, kind))
    }
}

