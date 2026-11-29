// Area triggers (sm.areaTrigger): volumes that report what enters, stays in and leaves them.
// Copyright (c) 2026 The ATL Team.

package areatrigger

import (
	"atl"
	"atl/sm"
)

// Looks up a detection filter by name, for Options.Filter. Filters can be combined with |.
//
// Parameters:
//   - name: a key of sm.areaTrigger.filter, such as "character", "dynamicBody" or "all".
//
// Returns: the filter's bit value.
func Filter(name string) int { return atl.FieldAs[int](atl.Cached("sm.areaTrigger.filter"), name) }

// Options for creating a trigger. The zero value gives an unrotated trigger that detects
// characters, shapes and harvestables.
//
//   - Rotation: how the trigger is rotated.
//   - Filter: which object types it can detect, from Filter(); nil for all.
//   - UserData: any value to keep with the trigger, read back with AreaTrigger.UserData().
//   - IgnoreCharacters, IgnoreShapes, IgnoreHarvestables: kinds of object it should not report.
type Options struct {
	Rotation           sm.Quat
	Filter             *int
	UserData           atl.Value
	IgnoreCharacters   bool
	IgnoreShapes       bool
	IgnoreHarvestables bool
}

// Applies the detection options to a new trigger and tracks it.
func created(v atl.Value, o Options) sm.AreaTrigger {
	t := sm.TrackTrigger(v)
	t.SetCharacterDetection(!o.IgnoreCharacters)
	t.SetShapeDetection(!o.IgnoreShapes)
	t.SetHarvestableDetection(!o.IgnoreHarvestables)
	return t
}

// Creates a box-shaped trigger that stays where it's put.
//
// Parameters:
//   - size: the box's size along x, y and z, in meters.
//   - position: where its center goes in the world.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func CreateBox(size, position sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createBox").Call(size, position, o.Rotation, o.Filter, o.UserData), o)
}

// Creates a sphere-shaped trigger that stays where it's put.
//
// Parameters:
//   - radius: the sphere's radius, in meters.
//   - position: where its center goes in the world.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func CreateSphere(radius float64, position sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createSphere").Call(radius, position, o.Rotation, o.Filter,
		o.UserData), o)
}

// Creates a cylinder-shaped trigger that stays where it's put. The cylinder runs along its local z
// axis.
//
// Parameters:
//   - radius: the cylinder's radius, in meters.
//   - halfLength: half the cylinder's length, in meters.
//   - position: where its center goes in the world.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func CreateCylinder(radius, halfLength float64, position sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createCylinder").Call(radius, halfLength, position, o.Rotation,
		o.Filter, o.UserData), o)
}

// Creates a box-shaped trigger that moves with a shape, character or harvestable.
//
// Parameters:
//   - host: the object to attach it to.
//   - size: the box's size along x, y and z, in meters.
//   - offset: the box's center relative to the host.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func AttachedBox(host atl.Wrapper, size, offset sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createAttachedBox").Call(host, size, offset, o.Rotation, o.Filter,
		o.UserData), o)
}

// Creates a sphere-shaped trigger that moves with a shape, character or harvestable.
//
// Parameters:
//   - host: the object to attach it to.
//   - radius: the sphere's radius, in meters.
//   - offset: the sphere's center relative to the host.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func AttachedSphere(host atl.Wrapper, radius float64, offset sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createAttachedSphere").Call(host, radius, offset, o.Rotation,
		o.Filter, o.UserData), o)
}

// Creates a cylinder-shaped trigger that moves with a shape, character or harvestable.
//
// Parameters:
//   - host: the object to attach it to.
//   - radius: the cylinder's radius, in meters.
//   - halfLength: half the cylinder's length, in meters.
//   - offset: the cylinder's center relative to the host.
//   - o: rotation, filter, user data and detection options.
//
// Returns: the new trigger.
func AttachedCylinder(host atl.Wrapper, radius, halfLength float64, offset sm.Vec3, o Options) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createAttachedCylinder").Call(host, radius, halfLength, offset,
		o.Rotation, o.Filter, o.UserData), o)
}

// Creates a trigger shaped like a mesh, such as a pool of water with an uneven bottom.
//
// Parameters:
//   - hull: the path of the mesh that gives the shape.
//   - position: where the mesh's origin goes in the world.
//   - o: rotation, filter, user data and detection options.
//   - world: the world to create it in. Pass sm.World{} for the current world.
//   - proxyType: what the trigger acts as, from sm.areaTrigger.areaTriggerProxyType, for example
//     water. Pass nil for a plain trigger.
//
// Returns: the new trigger.
func CreateHull(hull string, position sm.Vec3, o Options, world sm.World, proxyType *int) sm.AreaTrigger {
	return created(atl.Cached("sm.areaTrigger.createHull").Call(hull, position, o.Rotation, o.Filter, o.UserData,
		world, proxyType), o)
}

// Creates a mesh-shaped trigger that moves with a shape, character or harvestable.
//
// Parameters:
//   - host: the object to attach it to.
//   - hull: the path of the mesh that gives the shape.
//   - offset: the mesh's origin relative to the host.
//   - o: rotation, filter, user data and detection options.
//   - proxyType: what the trigger acts as, from sm.areaTrigger.areaTriggerProxyType.
//   - bone: the name of the host's bone to follow, for animated characters. Pass "" to
//     follow the host itself.
//
// Returns: the new trigger.
func AttachedHull(host atl.Wrapper, hull string, offset sm.Vec3, o Options, proxyType *int,
	bone string) sm.AreaTrigger {
	var boneArg *string
	if bone != "" {
		boneArg = &bone
	}
	return created(atl.Cached("sm.areaTrigger.createAttachedHull").Call(host, hull, offset, o.Rotation, o.Filter,
		o.UserData, proxyType, boneArg), o)
}
