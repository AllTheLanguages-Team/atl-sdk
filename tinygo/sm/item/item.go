// sm.item: static information about item and shape uuids.
// Copyright (c) 2026 The ATL Team.

package item

import (
	"atl"
	"atl/sm"
)

// Whether an item is a block, the kind that can be built in any size.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a block.
func IsBlock(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isBlock"), u) }

// Whether an item is a part: a fixed-size shape such as a seat, engine or light.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a part.
func IsPart(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isPart"), u) }

// Whether an item is a tool, such as the sledgehammer or a weld tool.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a tool.
func IsTool(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isTool"), u) }

// Whether an item is a joint, such as a bearing or piston.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a joint.
func IsJoint(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isJoint"), u) }

// Whether an item is a part that a harvestable is made of, such as a piece of a tree.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a harvestable part.
func IsHarvestablePart(u sm.Uuid) bool {
	return atl.CallAs[bool](atl.Cached("sm.item.isHarvestablePart"), u)
}

// Whether an item can catch fire.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true if it can burn.
func IsFlammable(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isFlammable"), u) }

// The item's name, as shown in the inventory, in the player's language.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the name.
func Title(u sm.Uuid) string { return atl.CallAs[string](atl.Cached("sm.shape.getShapeTitle"), u) }

// The item's description, as shown in the inventory, in the player's language.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the description.
func Description(u sm.Uuid) string {
	return atl.CallAs[string](atl.Cached("sm.shape.getShapeDescription"), u)
}

// How many of the item fit in one inventory slot.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the stack size.
func StackSize(u sm.Uuid) int { return atl.CallAs[int](atl.Cached("sm.item.getStackSize"), u) }

// The item's quality level, which decides which tools and lifts can handle it in Survival.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the quality level.
func QualityLevel(u sm.Uuid) int { return atl.CallAs[int](atl.Cached("sm.item.getQualityLevel"), u) }

// The name of the item's physics material, such as "Wood" or "Metal", which sets its sounds and
// effects.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the material name.
func Material(u sm.Uuid) string { return atl.CallAs[string](atl.Cached("sm.item.getMaterial"), u) }

// The id of the item's physics material.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the material id.
func MaterialID(u sm.Uuid) int { return atl.CallAs[int](atl.Cached("sm.item.getMaterialId"), u) }

// The size of a part, in blocks.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the size along x, y and z.
func Size(u sm.Uuid) sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.item.getShapeSize"), u) }

// Where the part's origin is inside its bounding box, in blocks.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the offset.
func Offset(u sm.Uuid) sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.item.getShapeOffset"), u) }

// The color an item has when it's first placed.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the color.
func DefaultColor(u sm.Uuid) sm.Color {
	return atl.CallAs[sm.Color](atl.Cached("sm.item.getShapeDefaultColor"), u)
}

// The rotation a part gets when placed with one of its rotation steps, as the player rotates it
// while building.
//
// Parameters:
//   - u: the item's uuid.
//   - rotationIndex: which rotation step; 0 is the default.
//
// Returns: the rotation, relative to the surface it's placed on.
func Rotation(u sm.Uuid, rotationIndex int) sm.Quat {
	return atl.CallAs[sm.Quat](atl.Cached("sm.item.getShapeRotation"), u, rotationIndex)
}

// An item's ratings from 1 to 10, as shown in the inventory: density, durability, friction and
// buoyancy.
type Ratings struct {
	Density, Durability, Friction, Buoyancy int
}

// Reads an item's four ratings.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the density, durability, friction and buoyancy ratings.
func RatingsOf(u sm.Uuid) Ratings {
	return Ratings{atl.CallAs[int](atl.Cached("sm.item.getDensityRating"), u),
		atl.CallAs[int](atl.Cached("sm.item.getDurabilityRating"), u),
		atl.CallAs[int](atl.Cached("sm.item.getFrictionRating"), u),
		atl.CallAs[int](atl.Cached("sm.item.getBuoyancyRating"), u)}
}

// The item's feature data from its definition, which describes what it does in Survival.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the feature data table, or nil if the item has none.
func FeatureData(u sm.Uuid) atl.Value { return atl.Cached("sm.item.getFeatureData").Call(u) }

// How an item works as food: the health, food and water it gives.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the edible data table, or nil if the item can't be eaten.
func Edible(u sm.Uuid) atl.Value { return atl.Cached("sm.item.getEdible").Call(u) }

// How an item works as a seed: what grows from it.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the plantable data table, or nil if the item can't be planted.
func Plantable(u sm.Uuid) atl.Value { return atl.Cached("sm.item.getPlantable").Call(u) }

// Lists every interactable item of one type.
//
// Parameters:
//   - typ: the interactable type, such as "chest", "engine" or "seat".
//
// Returns: the uuids of every item of that type.
func InteractablesOfType(typ string) []sm.Uuid {
	return atl.AsSlice[sm.Uuid](atl.Cached("sm.item.getInteractablesUuidsOfType").Call(typ))
}

// Lists every item that can be planted.
//
// Returns: the uuids of the plantable items.
func Plantables() []sm.Uuid {
	return atl.AsSlice[sm.Uuid](atl.Cached("sm.item.getPlantableUuids").Call())
}

// Whether an item is made of several shapes, like a prefab of parts that are placed together.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: true for a multi-shape item.
func IsMultiShape(u sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.item.isMultiShape"), u) }

// What a character-shape item places: such items spawn a character (for example a farmbot statue)
// instead of a shape.
type CharacterShape struct {
	CharacterUuid         sm.Uuid
	PlacementSphereRadius float64
}

// Reads what character an item places.
//
// Parameters:
//   - u: the item's uuid.
//
// Returns: the character's uuid and placement radius, or an empty result if the item isn't a
// character shape.
func CharacterShapeOf(u sm.Uuid) CharacterShape {
	t := atl.Cached("sm.item.getCharacterShape").Call(u)
	if t.IsNil() {
		return CharacterShape{}
	}
	return CharacterShape{atl.FieldAs[sm.Uuid](t, "characterUuid"), t.Number("placementSphereRadius")}
}

// [client] Starts tracking an item, so the game reports when the player places or uses it.
//
// Parameters:
//   - u: the item's uuid.
//   - typ: what to track, from sm.item.trackingType.
func AddTracked(u sm.Uuid, typ int) { atl.Cached("sm.item.addTrackedItem").Invoke(u, typ) }

// [client] Stops tracking an item that AddTracked() started tracking.
//
// Parameters:
//   - u: the item's uuid.
//   - typ: the tracking type it was added with.
func RemoveTracked(u sm.Uuid, typ int) { atl.Cached("sm.item.removeTrackedItem").Invoke(u, typ) }
