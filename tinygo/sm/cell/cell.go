// Contents of a cell, by cell coordinates (sm.cell).
// Copyright (c) 2026 The ATL Team.

package cell

import (
	"atl"
	"atl/sm"
)

// [server] The harvestables in a cell.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - size: only harvestables of this size class. Pass nil for all.
//
// Returns: the harvestables.
func Harvestables(x, y int, size *int) []sm.Harvestable {
	return atl.AsSlice[sm.Harvestable](atl.Cached("sm.cell.getHarvestables").Call(x, y, size))
}

// [server] The harvestables of one kind in a cell.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - uuid: the harvestable's uuid.
//   - size: only harvestables of this size class. Pass nil for all.
//
// Returns: the harvestables.
func HarvestablesByUuid(x, y int, uuid sm.Uuid, size *int) []sm.Harvestable {
	return atl.AsSlice[sm.Harvestable](atl.Cached("sm.cell.getHarvestablesByUuid").Call(x, y, uuid, size))
}

// [server] The interactables of one kind in a cell.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - uuid: the part's uuid.
//
// Returns: the interactables.
func InteractablesByUuid(x, y int, uuid sm.Uuid) []sm.Interactable {
	return atl.AsSlice[sm.Interactable](atl.Cached("sm.cell.getInteractablesByUuid").Call(x, y, uuid))
}

// [server] The interactables in a cell whose part is any of several kinds.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - uuids: the parts' uuids.
//
// Returns: the interactables.
func InteractablesByAnyUuid(x, y int, uuids []sm.Uuid) []sm.Interactable {
	return atl.AsSlice[sm.Interactable](atl.Cached("sm.cell.getInteractablesByAnyUuid").Call(x, y, atl.List(uuids)))
}

// [server] The interactables in a cell that have a tag.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - tag: the tag, as set on the parts in the tile editor.
//
// Returns: the interactables.
func InteractablesByTag(x, y int, tag string) []sm.Interactable {
	return atl.AsSlice[sm.Interactable](atl.Cached("sm.cell.getInteractablesByTag").Call(x, y, tag))
}

// [server] The interactables in a cell that have all of several tags.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - tags: the tags; a part must have all of them.
//
// Returns: the interactables.
func InteractablesByTags(x, y int, tags []string) []sm.Interactable {
	return atl.AsSlice[sm.Interactable](atl.Cached("sm.cell.getInteractablesByTags").Call(x, y, atl.List(tags)))
}

// The terrain nodes in a cell that have a tag. Nodes are points placed in tiles for scripts to
// use.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - tag: the tag, as set on the nodes in the tile editor.
//   - world: the world. Pass sm.World{} for the current world.
//
// Returns: a list of node tables, each with position, rotation, scale, params and tags.
func NodesByTag(x, y int, tag string, world sm.World) atl.Value {
	return atl.Cached("sm.cell.getNodesByTag").Call(x, y, tag, world)
}

// The terrain nodes in a cell that have all of several tags.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - tags: the tags; a node must have all of them.
//   - world: the world. Pass sm.World{} for the current world.
//
// Returns: a list of node tables.
func NodesByTags(x, y int, tags []string, world sm.World) atl.Value {
	return atl.Cached("sm.cell.getNodesByTags").Call(x, y, atl.List(tags), world)
}

// The tags of a cell, set in its tile.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - world: the world. Pass sm.World{} for the current world.
//
// Returns: the tags.
func Tags(x, y int, world sm.World) []string {
	return atl.AsSlice[string](atl.Cached("sm.cell.getTags").Call(x, y, world))
}
