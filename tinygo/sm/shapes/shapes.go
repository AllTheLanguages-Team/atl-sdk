// Creating and inspecting shapes (sm.shape).
// Copyright (c) 2026 The ATL Team.

package shapes

import (
	"atl"
	"atl/sm"
)

// [server] Creates a part on its own body.
//
// Parameters:
//   - uuid: the part's uuid.
//   - position: where it goes.
//   - rotation: how it's rotated.
//   - dynamic: true for a part that moves with physics, false for one fixed in place.
//
// Returns: the new shape.
func CreatePart(uuid sm.Uuid, position sm.Vec3, rotation sm.Quat, dynamic bool) sm.Shape {
	return atl.CallAs[sm.Shape](atl.Cached("sm.shape.createPart"), uuid, position, rotation, dynamic)
}

// [server] Creates a block on its own body.
//
// Parameters:
//   - uuid: the block's uuid.
//   - size: the block's size, in blocks.
//   - position: where it goes.
//   - rotation: how it's rotated.
//   - dynamic: true for a block that moves with physics, false for one fixed in place.
//
// Returns: the new shape.
func CreateBlock(uuid sm.Uuid, size, position sm.Vec3, rotation sm.Quat, dynamic bool) sm.Shape {
	return atl.CallAs[sm.Shape](atl.Cached("sm.shape.createBlock"), uuid, size, position, rotation, dynamic)
}

// [server] Creates a wedge on its own body.
//
// Parameters:
//   - uuid: the wedge's uuid.
//   - size: the wedge's size, in blocks.
//   - position: where its corner goes.
//   - rotation: how it's rotated.
//   - dynamic: true for a wedge that moves with physics, false for one fixed in place.
//   - forceSpawn: true to create it even if it overlaps something.
//
// Returns: the new shape.
func CreateWedge(uuid sm.Uuid, size, position sm.Vec3, rotation sm.Quat, dynamic, forceSpawn bool) sm.Shape {
	return atl.CallAs[sm.Shape](atl.Cached("sm.shape.createWedge"), uuid, size, position, rotation, dynamic, forceSpawn)
}

// An item's name, as shown in the inventory.
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: the name.
func Title(uuid sm.Uuid) string {
	return atl.CallAs[string](atl.Cached("sm.shape.getShapeTitle"), uuid)
}

// An item's name in capital letters.
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: the name.
func UpperCaseTitle(uuid sm.Uuid) string {
	return atl.CallAs[string](atl.Cached("sm.shape.getShapeUpperCaseTitle"), uuid)
}

// The color the inventory uses for an item's kind (block, part and so on).
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: the color.
func TypeColor(uuid sm.Uuid) sm.Color {
	return atl.CallAs[sm.Color](atl.Cached("sm.shape.getShapeTypeColor"), uuid)
}

// Whether an item is a harvested item, such as a picked crop.
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: true for a harvested item.
func IsHarvest(uuid sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.shape.getIsHarvest"), uuid) }

// Whether an item stacks in the inventory.
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: true if it stacks.
func IsStackable(uuid sm.Uuid) bool {
	return atl.CallAs[bool](atl.Cached("sm.shape.getIsStackable"), uuid)
}

// Whether a shape item with a uuid exists.
//
// Parameters:
//   - uuid: the shape item's uuid, as in its JSON definition.
//
// Returns: true if it exists.
func Exists(uuid sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.shape.uuidExists"), uuid) }

// The shapes inside a sphere.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//
// Returns: the shapes.
func InSphere(center sm.Vec3, radius float64) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.shape.shapesInSphere").Call(center, radius))
}
