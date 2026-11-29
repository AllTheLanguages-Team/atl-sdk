// Area triggers: volumes that report what enters, stays in and leaves them.
// Creating them is in atl/sm/areatrigger.
// Copyright (c) 2026 The ATL Team.

package sm

import "atl"

// Bookkeeping for one trigger created by the mod: its owner script and bound callbacks.
type triggerRecord struct {
	trigger   atl.Value
	owner     int32
	callbacks []int
	released  bool
}

// Every tracked trigger.
var triggerRecords []*triggerRecord

// Frees a record's callbacks and, if destroyTrigger, destroys the trigger itself.
func releaseTriggerRecord(rec *triggerRecord, destroyTrigger bool) {
	if rec == nil || rec.released {
		return
	}
	rec.released = true
	for i, r := range triggerRecords {
		if r == rec {
			triggerRecords = append(triggerRecords[:i], triggerRecords[i+1:]...)
			break
		}
	}
	for _, id := range rec.callbacks {
		atl.UnbindCallback(id)
	}
	if destroyTrigger {
		rec.trigger.Field("destroy").TryCall(rec.trigger)
	}
	rec.trigger.Free()
}

// Destroys the triggers a script created when that script goes away.
func releaseTriggersOwnedBy(self int32, destroying bool) {
	if destroying {
		return
	}
	for _, rec := range append([]*triggerRecord(nil), triggerRecords...) {
		if rec.owner == self {
			releaseTriggerRecord(rec, true)
		}
	}
}

// Registers the cleanup above.
var triggerCleanupRegistered = atl.RegisterCleanup(releaseTriggersOwnedBy)

// An invisible volume in the world that reports which objects are inside it.
//
// Use one to react when a player walks into an area, to find the shapes near a part, or to make a
// pool of water or lava. Create triggers with the areatrigger functions, then read what is inside
// with Contents() or get told about changes with OnEnter(), OnStay() and OnExit().
//
// A trigger created by a script is destroyed automatically when that script is destroyed, and its
// callbacks are freed with it. Call Destroy() to remove it earlier.
type AreaTrigger struct {
	atl.Object
	rec *triggerRecord
}

// Wraps an AreaTrigger that came from Lua, without tracking it: it isn't destroyed with this
// script. Use TrackTrigger to have it cleaned up.
//
// Parameters:
//   - v: the Lua AreaTrigger.
//
// Returns: the trigger.
func NewAreaTrigger(v atl.Value) AreaTrigger { return AreaTrigger{Object: atl.NewObject(v)} }

func (AreaTrigger) luaType() string { return "AreaTrigger" }

// The trigger's id, unique while the trigger exists.
//
// Returns: the id.
func (t *AreaTrigger) ID() int { return callR[int](t, "getId") }

// Where the trigger's center is in the world.
//
// Returns: the position, in meters.
func (t *AreaTrigger) WorldPosition() Vec3 { return callR[Vec3](t, "getWorldPosition") }

// How the trigger is rotated in the world.
//
// Returns: the rotation.
func (t *AreaTrigger) WorldRotation() Quat { return callR[Quat](t, "getWorldRotation") }

// Moves the trigger. Has no effect on a trigger attached to a host, which follows the host.
//
// Parameters:
//   - p: the new center position, in meters.
func (t *AreaTrigger) SetWorldPosition(p Vec3) { call(t, "setWorldPosition", p) }

// Rotates the trigger. Has no effect on a trigger attached to a host.
//
// Parameters:
//   - q: the new rotation.
func (t *AreaTrigger) SetWorldRotation(q Quat) { call(t, "setWorldRotation", q) }

// The size of the volume.
//
// Returns: for a box, its size along x, y and z; for a sphere, the radius in x; for a cylinder,
// the radius in x and the half length in z.
func (t *AreaTrigger) Size() Vec3 { return callR[Vec3](t, "getSize") }

// Resizes the volume.
//
// Parameters:
//   - s: the new size, in the same layout Size() returns.
func (t *AreaTrigger) SetSize(s Vec3) { call(t, "setSize", s) }

// The axis-aligned box in world space that contains the whole trigger.
//
// Returns: the box's minimum and maximum corners.
func (t *AreaTrigger) WorldBounds() Aabb {
	return Aabb{callR[Vec3](t, "getWorldMin"), callR[Vec3](t, "getWorldMax")}
}

// The world the trigger is in.
//
// Returns: the world.
func (t *AreaTrigger) World() World { return callR[World](t, "getWorld") }

// The user data given when the trigger was created (Options.UserData).
//
// Returns: the user data, or nil if none was given.
func (t *AreaTrigger) UserData() atl.Value { return callR[atl.Value](t, "getUserData") }

// The interactable of the part this trigger is attached to.
//
// Returns: the interactable, or an empty one if the trigger isn't attached to a part.
func (t *AreaTrigger) HostInteractable() Interactable {
	return callR[Interactable](t, "getHostInteractable")
}

// Everything inside the trigger right now: bodies, characters and harvestables, plus single shapes
// if SetIncludeShapesInContent() is on.
//
// Returns: the objects inside. Use Target.Is<T>() to tell them apart.
func (t *AreaTrigger) Contents() []Target { return callList[Target](t, "getContents") }

// The shapes inside the trigger, one per body. Shape detection must be on.
//
// Returns: the shapes.
func (t *AreaTrigger) Shapes() []Shape { return callList[Shape](t, "getShapes") }

// The characters inside the trigger. Character detection must be on.
//
// Returns: the characters.
func (t *AreaTrigger) Characters() []Character { return callList[Character](t, "getCharacters") }

// The harvestables inside the trigger. Harvestable detection must be on.
//
// Returns: the harvestables.
func (t *AreaTrigger) Harvestables() []Harvestable {
	return callList[Harvestable](t, "getHarvestables")
}

// Turns detection of shapes on or off. Needed for Shapes().
//
// Parameters:
//   - on: true to detect shapes.
func (t *AreaTrigger) SetShapeDetection(on bool) { call(t, "setShapeDetection", on) }

// Turns detection of characters on or off. Needed for Characters().
//
// Parameters:
//   - on: true to detect characters.
func (t *AreaTrigger) SetCharacterDetection(on bool) { call(t, "setCharacterDetection", on) }

// Turns detection of harvestables on or off. Needed for Harvestables().
//
// Parameters:
//   - on: true to detect harvestables.
func (t *AreaTrigger) SetHarvestableDetection(on bool) { call(t, "setHarvestableDetection", on) }

// Makes Contents() list each shape inside the trigger, not just the bodies.
//
// Parameters:
//   - on: true to include shapes.
func (t *AreaTrigger) SetIncludeShapesInContent(on bool) { call(t, "setIncludeShapesInContent", on) }

// Removes the trigger from the world now and frees its callbacks.
func (t *AreaTrigger) Destroy() {
	if t.rec != nil {
		releaseTriggerRecord(t.rec, true)
	} else {
		call(t, "destroy")
	}
	t.rec = nil
}

// Runs `fn` whenever objects enter the trigger.
//
// Parameters:
//   - fn: called with the objects that entered since the last tick.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnEnter(fn func(objects []Target)) *AreaTrigger {
	return t.bindContents("bindOnEnter", fn)
}

// Runs `fn` whenever objects leave the trigger.
//
// Parameters:
//   - fn: called with the objects that left since the last tick.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnExit(fn func(objects []Target)) *AreaTrigger {
	return t.bindContents("bindOnExit", fn)
}

// Runs `fn` every tick while objects are inside the trigger.
//
// Parameters:
//   - fn: called with the objects inside.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnStay(fn func(objects []Target)) *AreaTrigger {
	return t.bindContents("bindOnStay", fn)
}

// Runs `fn` when a projectile hits the trigger.
//
// Parameters:
//   - fn: called with the hit's details: position, damage, shooter and so on.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnProjectile(fn func(hit ProjectileHit)) *AreaTrigger {
	return t.bind("bindOnProjectile", func(a atl.Value) atl.Value { fn(ProjectileHitFromArgs(a, 2)); return none })
}

// Runs `fn` when a melee attack, such as a sledgehammer swing, hits the trigger.
//
// Parameters:
//   - fn: called with the hit's details.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnMelee(fn func(hit MeleeHit)) *AreaTrigger {
	return t.bind("bindOnMelee", func(a atl.Value) atl.Value { fn(MeleeHitFromArgs(a, 2)); return none })
}

// Runs `fn` when a player presses or releases the interact key while looking at the trigger.
//
// Parameters:
//   - fn: called with the player's character, and true on press or false on release.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnInteract(fn func(character Character, pressed bool)) *AreaTrigger {
	return t.bind("bindOnInteract", func(a atl.Value) atl.Value {
		fn(arg[Character](a, 2), a.Index(3).Truthy())
		return none
	})
}

// Decides whether a player can interact with the trigger. Without it, every player can.
//
// Parameters:
//   - fn: called with the player's character; return true to allow interacting.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) CanInteract(fn func(character Character) bool) *AreaTrigger {
	return t.bind("bindCanInteract", func(a atl.Value) atl.Value { return atl.ValueOf(fn(arg[Character](a, 2))) })
}

// Runs `fn` when the trigger is destroyed.
//
// Parameters:
//   - fn: called once, as the trigger goes away.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnDestroy(fn func()) *AreaTrigger {
	return t.bind("bindOnDestroy", func(atl.Value) atl.Value { fn(); return none })
}

// Runs `fn` when the object this trigger is attached to is destroyed.
//
// Parameters:
//   - fn: called once, when the host is destroyed.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnHostDestroy(fn func()) *AreaTrigger {
	return t.bind("bindOnHostDestroy", func(atl.Value) atl.Value { fn(); return none })
}

// Runs `fn` when the object this trigger is attached to is unloaded, for example because no player
// is near it any more.
//
// Parameters:
//   - fn: called once, when the host unloads.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnHostUnload(fn func()) *AreaTrigger {
	return t.bind("bindOnHostUnload", func(atl.Value) atl.Value { fn(); return none })
}

// [client] Decides whether a player may erase the trigger with the lift's erase tool.
//
// Parameters:
//   - fn: called when a player tries to erase; return true to allow it.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) CanErase(fn func() bool) *AreaTrigger {
	return t.bind("bindCanErase", func(atl.Value) atl.Value { return atl.ValueOf(fn()) })
}

// [client] Runs `fn` when a player erases the trigger.
//
// Parameters:
//   - fn: called once the erase finishes.
//
// Returns: this trigger, so calls can be chained.
func (t *AreaTrigger) OnErase(fn func()) *AreaTrigger {
	return t.bind("bindOnErase", func(atl.Value) atl.Value { fn(); return none })
}

// How long a player has to hold the erase tool on the trigger to erase it.
//
// Parameters:
//   - seconds: the time, in seconds.
func (t *AreaTrigger) SetEraseTime(seconds float64) { call(t, "setEraseTime", seconds) }

// Whether erasing the trigger also destroys it.
//
// Parameters:
//   - destroy: true to destroy the trigger when it's erased.
func (t *AreaTrigger) SetDestroyOnErase(destroy bool) { call(t, "setDestroyOnErase", destroy) }

// Sets which liquid a water trigger is. Only works on triggers created with the water proxy type.
// Lava occasionally destroys shapes in it, which needs setIncludeShapesInContent(true).
//
// Parameters:
//   - liquidType: a value from sm.areaTrigger.liquidType, such as water or lava.
func (t *AreaTrigger) SetWaterType(liquidType int) { call(t, "setWaterType", liquidType) }

// Whether the trigger overlaps voxel terrain (the diggable ground).
//
// Returns: true if it touches voxel terrain.
func (t *AreaTrigger) HasVoxelTerrainContact() bool { return callR[bool](t, "hasVoxelTerrainContact") }

// Lets the trigger dig away the voxel terrain it overlaps.
//
// Parameters:
//   - destructible: true to let it destroy voxel terrain.
func (t *AreaTrigger) SetVoxelDestructible(destructible bool) {
	call(t, "setVoxelDestructible", destructible)
}

// This trigger's record, creating it if needed.
func (t *AreaTrigger) record() *triggerRecord {
	if t.rec == nil {
		t.track()
	}
	return t.rec
}

// Registers the trigger so it's destroyed with the current script.
func (t *AreaTrigger) track() {
	v := t.Value().Keep()
	t.Object = atl.NewObject(v)
	t.rec = &triggerRecord{trigger: v, owner: atl.CurrentSelf()}
	triggerRecords = append(triggerRecords, t.rec)
}

// Binds a callback owned by this trigger and passes its name to `binder`.
func (t *AreaTrigger) bind(binder string, fn atl.Callback) *AreaTrigger {
	rec := t.record()
	name, id := atl.BindCallback(fn)
	rec.callbacks = append(rec.callbacks, id)
	call(t, binder, name)
	return t
}

func (t *AreaTrigger) bindContents(binder string, fn func(objects []Target)) *AreaTrigger {
	return t.bind(binder, func(a atl.Value) atl.Value { fn(atl.AsSlice[Target](a.Index(2))); return none })
}

// Takes ownership of a trigger made in Lua, so it's destroyed with the current script like the
// ones the areatrigger functions create.
//
// Parameters:
//   - v: the Lua AreaTrigger.
//
// Returns: the tracked trigger.
func TrackTrigger(v atl.Value) AreaTrigger {
	t := NewAreaTrigger(v)
	t.track()
	return t
}
