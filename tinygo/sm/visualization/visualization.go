// [client] The placement visualizations the game draws for the local player (sm.visualization).
// Copyright (c) 2026 The ATL Team.

package visualization

import (
	"atl"
	"atl/sm"
)

// Shows a ghost of a blueprint file.
//
// Parameters:
//   - path: the blueprint file's path.
//
// Returns: the ghost.
func CreateBlueprint(path string) sm.BlueprintVisualization {
	return atl.CallAs[sm.BlueprintVisualization](atl.Cached("sm.visualization.createBlueprint"), path)
}

// Shows a ghost of a blueprint given as a table.
//
// Parameters:
//   - blueprint: the blueprint, in the game's blueprint table format.
//
// Returns: the ghost.
func CreateBlueprintFrom(blueprint atl.Value) sm.BlueprintVisualization {
	return atl.CallAs[sm.BlueprintVisualization](atl.Cached("sm.visualization.createBlueprint"), blueprint)
}

// Shows how to build a blueprint onto an existing creation, highlighting what's still missing.
//
// Parameters:
//   - path: the blueprint file's path.
//   - shape: the shape of the creation the blueprint is built on.
//   - ignoreBlockUuid: true to accept any block type where the blueprint has blocks.
//   - completeEffect: an effect to play when the build is complete. Pass nil for none.
//   - completeEffectAtBase: an effect to play at the base when complete. Pass nil for none.
//
// Returns: the guide's ghost.
func CreateBuilderGuide(path string, shape sm.Shape, ignoreBlockUuid bool, completeEffect,
	completeEffectAtBase *string) sm.BlueprintVisualization {
	return atl.CallAs[sm.BlueprintVisualization](atl.Cached("sm.visualization.createBuilderGuide"), path, shape,
		ignoreBlockUuid, completeEffect, completeEffectAtBase)
}

// Draws one of the builder guide's connection lines.
//
// Parameters:
//   - from: where the line starts.
//   - to: where the line ends.
//   - color: the line's color. Pass nil for the default color.
func DrawLine(from, to sm.Vec3, color *sm.Color) {
	atl.Cached("sm.visualization.drawLine").Invoke(from, to, color)
}

// The part or block the local player is about to place: whether the spot is allowed, which item it
// is, and where it would go.
type ShapePlacement struct {
	IsLegal       bool
	ShapeUuid     sm.Uuid
	WorldPosition sm.Vec3
	WorldRotation sm.Quat
}

// Reads the part or block the local player is about to place.
//
// Returns: the placement's details.
func ReadShapePlacement() ShapePlacement {
	t := atl.Cached("sm.visualization.getShapePlacementVisualization").Call()
	if t.IsNil() {
		return ShapePlacement{}
	}
	return ShapePlacement{atl.FieldAs[bool](t, "isLegal"), atl.FieldAs[sm.Uuid](t, "shapeUuid"),
		atl.FieldAs[sm.Vec3](t, "worldPosition"), atl.FieldAs[sm.Quat](t, "worldRotation")}
}

// Shows a ghost block at a point in the world.
//
// Parameters:
//   - position: where to show it.
//   - illegal: true to draw it as not allowed (red).
func SetBlockVisualization(position sm.Vec3, illegal bool) {
	atl.Cached("sm.visualization.setBlockVisualization").Invoke(position, illegal)
}

// Shows a ghost block on a lift, shape or joint.
//
// Parameters:
//   - position: where to show it, relative to `on`.
//   - illegal: true to draw it as not allowed.
//   - on: the lift, shape or joint it's shown on.
func SetBlockVisualizationOn(position sm.Vec3, illegal bool, on atl.Wrapper) {
	atl.Cached("sm.visualization.setBlockVisualization").Invoke(position, illegal, on)
}

// Chooses which bodies the creation ghost shows, as when a player lifts a creation.
//
// Parameters:
//   - bodies: the bodies to show.
func SetCreationBodies(bodies []sm.Body) {
	atl.Cached("sm.visualization.setCreationBodies").Invoke(atl.List(bodies))
}

// Shows or hides the creation ghost.
//
// Parameters:
//   - visible: true to show it.
func SetCreationVisible(visible bool) {
	atl.Cached("sm.visualization.setCreationVisible").Invoke(visible)
}

// Draws the creation ghost as allowed or not allowed to be placed.
//
// Parameters:
//   - valid: true if it may be placed there.
//   - lift: whether it's placed on a lift. Pass nil for the default.
func SetCreationValid(valid bool, lift *bool) {
	atl.Cached("sm.visualization.setCreationValid").Invoke(valid, lift)
}

// Lets the script position the creation ghost itself instead of the lift.
//
// Parameters:
//   - on: true for free placement.
func SetCreationFreePlacement(on bool) {
	atl.Cached("sm.visualization.setCreationFreePlacement").Invoke(on)
}

// Moves the creation ghost while free placement is on.
//
// Parameters:
//   - p: the new position.
func SetCreationFreePlacementPosition(p sm.Vec3) {
	atl.Cached("sm.visualization.setCreationFreePlacementPosition").Invoke(p)
}

// Rotates the creation ghost while free placement is on.
//
// Parameters:
//   - index: the rotation step.
func SetCreationFreePlacementRotation(index int) {
	atl.Cached("sm.visualization.setCreationFreePlacementRotation").Invoke(index)
}

// Shows or hides the lift ghost.
//
// Parameters:
//   - visible: true to show it.
func SetLiftVisible(visible bool) { atl.Cached("sm.visualization.setLiftVisible").Invoke(visible) }

// Draws the lift ghost as allowed or not allowed to be placed.
//
// Parameters:
//   - valid: true if it may be placed there.
func SetLiftValid(valid bool) { atl.Cached("sm.visualization.setLiftValid").Invoke(valid) }

// Moves the lift ghost.
//
// Parameters:
//   - p: the new position.
func SetLiftPosition(p sm.Vec3) { atl.Cached("sm.visualization.setLiftPosition").Invoke(p) }

// Sets the height the lift ghost shows.
//
// Parameters:
//   - level: the lift's level.
func SetLiftLevel(level int) { atl.Cached("sm.visualization.setLiftLevel").Invoke(level) }
