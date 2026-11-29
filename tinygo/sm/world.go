// Garages: blueprint import areas. Creating them is in atl/sm/garages.
// Copyright (c) 2026 The ATL Team.

package sm

import "atl"

// An area where blueprints can be imported, like the Survival garage. A garage tracks one
// blueprint at a time and checks whether its creation fits.
type Garage struct{ atl.Object }

// Where the garage is.
//
// Returns: the position.
func (g Garage) Position() Vec3 { return callR[Vec3](g, "getPosition") }

// The area the garage covers.
//
// Returns: its minimum and maximum corners.
func (g Garage) Bounds() Aabb { return garageAabb(callR[atl.Value](g, "getGarageBounds")) }

// Whether a blueprint is being tracked.
//
// Returns: true while one is tracked.
func (g Garage) HasActiveTracking() bool { return callR[bool](g, "hasActiveTracking") }

// A number that changes every time the tracked blueprint changes, for noticing changes.
//
// Returns: the revision.
func (g Garage) TrackingRevision() int { return callR[int](g, "getTrackingRevision") }

// [client] Starts tracking a blueprint, and shares it with the other players.
//
// Parameters:
//   - path: the blueprint file's path.
func (g Garage) TrackBlueprint(path string) { call(g, "trackBlueprint", path) }

// Stops tracking the blueprint.
func (g Garage) UntrackBlueprint() { call(g, "untrackBlueprint") }

// The tracked blueprint's name and contents.
type GarageBlueprint struct {
	Name string
	Json atl.Value
}

// Reads the tracked blueprint.
//
// Returns: its name and contents.
func (g Garage) TrackedBlueprint() GarageBlueprint {
	r := callAll(g, "getTrackedBlueprint")
	return GarageBlueprint{At[string](r, 0), At[atl.Value](r, 1)}
}

// The size of the tracked blueprint's creation.
//
// Returns: its minimum and maximum corners.
func (g Garage) BlueprintBounds() Aabb { return garageAabb(callR[atl.Value](g, "getBlueprintBounds")) }

// Whether the tracked creation fits in the garage.
//
// Returns: true or false, or nil if no blueprint is tracked.
func (g Garage) CreationFits() *bool { return callR[*bool](g, "creationFits") }

// Where the tracked creation would be placed.
//
// Returns: the position, or nil if no blueprint is tracked.
func (g Garage) Placement() *Vec3 { return callR[*Vec3](g, "getPlacement") }

// Builds the tracked blueprint in the garage.
func (g Garage) ImportBlueprint() { call(g, "importBlueprint") }

func garageAabb(t atl.Value) Aabb {
	if t.IsNil() {
		return Aabb{}
	}
	return Aabb{atl.As[Vec3](t.Index(1)), atl.As[Vec3](t.Index(2))}
}
