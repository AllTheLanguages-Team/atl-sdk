// Importing and exporting blueprints (sm.creation).
// Copyright (c) 2026 The ATL Team.

package creation

import (
	"atl"
	"atl/sm"
)

// Where to put an imported blueprint: `Position` and `Rotation`, or `ImportTransforms` to keep the
// positions saved in the blueprint itself.
type ImportOptions struct {
	Position *sm.Vec3
	Rotation *sm.Quat

	// Keep the blueprint's own transforms.
	ImportTransforms *bool
}

// [server] Builds a blueprint file's creation in a world.
//
// Parameters:
//   - world: the world to build it in.
//   - path: the blueprint file's path.
//   - o: where to place it.
//   - indestructible: true to make the creation indestructible. Pass nil for the default.
//
// Returns: the creation's bodies.
func ImportFromFile(world sm.World, path string, o ImportOptions, indestructible *bool) []sm.Body {
	return atl.AsSlice[sm.Body](atl.Cached("sm.creation.importFromFile").Call(world, path, o.Position, o.Rotation,
		o.ImportTransforms, indestructible))
}

// [server] Builds a creation from blueprint JSON text.
//
// Parameters:
//   - world: the world to build it in.
//   - json: the blueprint, as JSON text.
//   - o: where to place it.
//   - forceInactive: true to keep its parts switched off. Pass nil for the default.
//
// Returns: the creation's bodies.
func ImportFromString(world sm.World, json string, o ImportOptions, forceInactive *bool) []sm.Body {
	return atl.AsSlice[sm.Body](atl.Cached("sm.creation.importFromString").Call(world, json, o.Position,
		o.Rotation, o.ImportTransforms, forceInactive))
}

// [server] Saves a creation as blueprint JSON text.
//
// Parameters:
//   - body: any body of the creation.
//   - exportTransforms: true to save where the creation is in the world.
//   - forceDynamic: true to save it as movable even if it's static.
//
// Returns: the blueprint JSON.
func ExportToString(body sm.Body, exportTransforms, forceDynamic bool) string {
	return atl.CallAs[string](atl.Cached("sm.creation.exportToString"), body, exportTransforms, forceDynamic)
}

// [server] Saves a creation as a blueprint table.
//
// Parameters:
//   - body: any body of the creation.
//   - exportTransforms: true to save where the creation is in the world.
//   - forceDynamic: true to save it as movable even if it's static.
//
// Returns: the blueprint table.
func ExportToTable(body sm.Body, exportTransforms, forceDynamic bool) atl.Value {
	return atl.Cached("sm.creation.exportToTable").Call(body, exportTransforms, forceDynamic)
}

// What it costs to build a blueprint file.
//
// Parameters:
//   - path: the blueprint file's path.
//   - bodyID: only count one body. Pass nil for the whole blueprint.
//
// Returns: a table of item uuid to quantity.
func BlueprintCost(path string, bodyID *int) atl.Value {
	return atl.Cached("sm.creation.getBlueprintCost").Call(path, bodyID)
}

// What it costs to build a blueprint table.
//
// Parameters:
//   - blueprint: the blueprint table.
//   - bodyID: only count one body. Pass nil for the whole blueprint.
//
// Returns: a table of item uuid to quantity.
func BlueprintCostOf(blueprint atl.Value, bodyID *int) atl.Value {
	return atl.Cached("sm.creation.getBlueprintCost").Call(blueprint, bodyID)
}

// [server] Builds an item made of several shapes at a place in the world.
//
// Parameters:
//   - shape: the item's uuid.
//   - worldPosition: where to build it.
//   - worldRotation: how to rotate it.
//   - localPosition: an extra offset. Pass nil for none.
//   - localRotation: an extra rotation. Pass nil for none.
func BuildMultiShape(shape sm.Uuid, worldPosition sm.Vec3, worldRotation sm.Quat, localPosition *sm.Vec3,
	localRotation *sm.Quat) {
	atl.Cached("sm.creation.buildMultiShape").Invoke(shape, worldPosition, worldRotation, localPosition,
		localRotation)
}
