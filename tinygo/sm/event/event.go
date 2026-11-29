// Calls method `callback(args)` on another object's script (sm.event). Network rules apply:
// a server call reaches the server side, a client call the client side.
// For a Go script, `callback` is a name registered with Method.
// Each function returns true if the event was sent.
// Copyright (c) 2026 The ATL Team.

package event

import (
	"atl"
	"atl/sm"
)

// Optional settings for an event: `EventType` (the game's event type number) and `PauseSave`
// (whether the event pauses saving until it's handled).
type Options struct {
	EventType *int
	PauseSave *bool
}

// Calls a method on the game script.
//
// Parameters:
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToGame(callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToGame"), callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a world's script.
//
// Parameters:
//   - w: the world whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToWorld(w sm.World, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToWorld"), w, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a player's script.
//
// Parameters:
//   - p: the player whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToPlayer(p sm.Player, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToPlayer"), p, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a character's script.
//
// Parameters:
//   - c: the character whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToCharacter(c sm.Character, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToCharacter"), c, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on the script of a part's interactable.
//
// Parameters:
//   - i: the interactable whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToInteractable(i sm.Interactable, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToInteractable"), i, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a harvestable's script.
//
// Parameters:
//   - h: the harvestable whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToHarvestable(h sm.Harvestable, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToHarvestable"), h, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a unit's script.
//
// Parameters:
//   - u: the unit whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToUnit(u sm.Unit, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToUnit"), u, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a tool's script.
//
// Parameters:
//   - t: the tool whose script receives the call.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToTool(t sm.Tool, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToTool"), t, callback, args, o.EventType, o.PauseSave)
}

// Calls a method on a scriptable object's script.
//
// Parameters:
//   - so: the scriptable object.
//   - callback: the method's name.
//   - args: the value passed to the method. Pass nil for nil.
//   - o: optional event settings.
//
// Returns: true if the event was sent.
func ToScriptableObject(so sm.ScriptableObject, callback string, args any, o Options) bool {
	return atl.CallAs[bool](atl.Cached("sm.event.sendToScriptableObject"), so, callback, args, o.EventType,
		o.PauseSave)
}
