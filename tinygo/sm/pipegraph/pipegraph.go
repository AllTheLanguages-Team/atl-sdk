// Pipe networks between containers (sm.pipeGraph). `requester` is the shape asking.
// Copyright (c) 2026 The ATL Team.

package pipegraph

import (
	"atl"
	"atl/sm"
)

// The containers piped into a shape.
//
// Parameters:
//   - requester: the shape whose inputs to list, such as a craftbot.
//
// Returns: the container shapes.
func InputContainers(requester sm.Shape) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.pipeGraph.getInputContainers").Call(requester))
}

// The containers a shape pipes out to.
//
// Parameters:
//   - requester: the shape whose outputs to list.
//
// Returns: the container shapes.
func OutputContainers(requester sm.Shape) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.pipeGraph.getOutputContainers").Call(requester))
}

// The containers piped to an interactable that can hold the same items as it.
//
// Parameters:
//   - origin: the interactable to start from, such as a container part.
//
// Returns: the containers.
func MatchingPipedContainers(origin sm.Interactable) []sm.Container {
	return atl.AsSlice[sm.Container](atl.Cached("sm.pipeGraph.getMatchingPipedContainers").Call(origin))
}

// Finds a piped container with room for some items.
//
// Parameters:
//   - requester: the shape asking.
//   - items: the items to store.
//
// Returns: the container's shape, or an empty one if none has room.
func ContainerToCollectTo(requester sm.Shape, items []sm.Item) sm.Shape {
	uuids, quantities := atl.Table(), atl.Table()
	for i, item := range items {
		uuids.SetIndex(i+1, item.Uuid)
		quantities.SetIndex(i+1, item.Quantity)
	}
	return atl.CallAs[sm.Shape](atl.Cached("sm.pipeGraph.getContainerShapeToCollectTo"), requester, uuids, quantities)
}

// Finds a piped container holding enough of an item.
//
// Parameters:
//   - requester: the shape asking.
//   - item: the item's uuid.
//   - quantity: how many are needed.
//
// Returns: the container's shape, or an empty one if none has enough.
func ContainerToSpendFrom(requester sm.Shape, item sm.Uuid, quantity int) sm.Shape {
	return atl.CallAs[sm.Shape](atl.Cached("sm.pipeGraph.getContainerShapeToSpendFrom"), requester, item, quantity)
}

// [client] The pipes between two shapes.
//
// Parameters:
//   - requester: the shape at one end.
//   - target: the shape at the other end.
//   - direction: which way to follow the pipes. Pass nil for the default.
//
// Returns: the pipe shapes along the way.
func ContainerPath(requester, target sm.Shape, direction *int) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.pipeGraph.getContainerPath").Call(requester, target, direction))
}

// [client] Makes the pipes between two shapes glow, as when items travel through them.
//
// Parameters:
//   - requester: the shape at one end.
//   - target: the shape at the other end.
//   - uvIndex: the glow pattern.
//   - glow: how brightly they glow.
func RequestLightingOverride(requester, target sm.Shape, uvIndex int, glow float64) {
	atl.Cached("sm.pipeGraph.requestLightingOverride").Invoke(requester, target, uvIndex, glow)
}

// [client] Stops a glow that RequestLightingOverride() started.
//
// Parameters:
//   - requester: the shape the glow was started for.
func ReleaseLightingOverride(requester sm.Shape) {
	atl.Cached("sm.pipeGraph.releaseLightingOverride").Invoke(requester)
}

// [server] Gives a shape a crafting task that keeps running while it's unloaded.
//
// Parameters:
//   - requester: the crafting shape.
//   - recipe: the recipe table.
//   - parallel: true to run alongside its other tasks. Pass nil for the default.
func SetAutomatedTask(requester sm.Shape, recipe atl.Value, parallel *bool) {
	atl.Cached("sm.pipeGraph.setAutomatedTask").Invoke(requester, recipe, parallel)
}

// [server] Removes the automated task that makes an item.
//
// Parameters:
//   - requester: the crafting shape.
//   - item: the item the task makes.
func RemoveAutomatedTask(requester sm.Shape, item sm.Uuid) {
	atl.Cached("sm.pipeGraph.removeAutomatedTask").Invoke(requester, item)
}

// [server] Removes every automated task of a shape.
//
// Parameters:
//   - requester: the crafting shape.
func RemoveAutomatedTasks(requester sm.Shape) {
	atl.Cached("sm.pipeGraph.removeAutomatedTasks").Invoke(requester)
}

// [server] Limits how many automated tasks a shape runs at once.
//
// Parameters:
//   - requester: the crafting shape.
//   - amount: the most tasks at once.
func SetParallelLimit(requester sm.Shape, amount int) {
	atl.Cached("sm.pipeGraph.setParallelLimit").Invoke(requester, amount)
}

// [server] Sets the conditions a shape must meet to keep crafting, such as being powered.
//
// Parameters:
//   - requester: the crafting shape.
//   - condition: the condition table.
func SetInteractableCondition(requester sm.Shape, condition atl.Value) {
	atl.Cached("sm.pipeGraph.setInteractableCondition").Invoke(requester, condition)
}

// [server] How much of a shape's crafting conditions is left.
//
// Parameters:
//   - requester: the crafting shape.
//
// Returns: the remaining ticks per condition.
func InteractableConditionTicks(requester sm.Shape) atl.Value {
	return atl.Cached("sm.pipeGraph.getInteractableConditionTicks").Call(requester)
}
