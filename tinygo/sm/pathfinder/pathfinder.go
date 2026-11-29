// Navigation-mesh pathfinding (sm.pathfinder).
// Copyright (c) 2026 The ATL Team.

package pathfinder

import (
	"atl"
	"atl/sm"
)

// How a unit can move, for pathfinding: whether it can walk and whether it can swim. Leave a field
// nil to use the game's default.
type Abilities struct {
	CanWalk *bool
	CanSwim *bool
}

// How much a unit prefers to avoid each kind of ground when pathfinding: a higher cost makes a
// route through it less likely. Leave a field nil to use the game's default.
type Costs struct {
	Ground, Water, Chemicals, Oil, Lava *float64
}

// Converts abilities and costs to the tables the game expects (nil when unset).
func abilities(a *Abilities) atl.Value {
	if a == nil {
		return atl.Value{}
	}
	t := atl.Table()
	if a.CanWalk != nil {
		t.Set("canWalk", *a.CanWalk)
	}
	if a.CanSwim != nil {
		t.Set("canSwim", *a.CanSwim)
	}
	return t
}
func costs(c *Costs) atl.Value {
	if c == nil {
		return atl.Value{}
	}
	t := atl.Table()
	set := func(name string, v *float64) {
		if v != nil {
			t.Set(name, *v)
		}
	}
	set("ground", c.Ground)
	set("water", c.Water)
	set("chemicals", c.Chemicals)
	set("oil", c.Oil)
	set("lava", c.Lava)
	return t
}

// [server] The nearest point a unit can stand on.
//
// Parameters:
//   - world: the world to search; the navigation mesh is per world.
//   - point: the point to start from.
//   - a: how the unit moves. Pass nil for the default.
//
// Returns: the nearest point on the navigation mesh.
func ConstrainToNavMesh(world sm.World, point sm.Vec3, a *Abilities) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.pathfinder.constrainPointToNavMesh"), world, point, abilities(a))
}

// [server] A random point a unit could reach, near a position, for wandering.
//
// Parameters:
//   - world: the world to search; the navigation mesh is per world.
//   - point: the center to search around.
//   - radius: the furthest distance from `point`, in meters.
//   - a: how the unit moves. Pass nil for the default.
//
// Returns: the random point.
func RandomPoint(world sm.World, point sm.Vec3, radius float64, a *Abilities) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.pathfinder.getRandomPoint"), world, point, radius, abilities(a))
}

// [server] Finds a route for a character to a destination.
//
// Parameters:
//   - character: the character that will walk.
//   - destination: where it should go.
//   - groundPosition: whether to snap the destination to the ground first. Pass nil for the
//     default.
//   - a: how the character moves. Pass nil for the default.
//   - c: how much it avoids each kind of ground. Pass nil for the default.
//
// Returns: the path, in the game's path table format.
func Path(character sm.Character, destination sm.Vec3, groundPosition *bool, a *Abilities, c *Costs) atl.Value {
	return atl.Cached("sm.pathfinder.getPath").Call(character, destination, groundPosition, abilities(a), costs(c))
}

// [server] Finds a route between two points as a list of path nodes.
//
// Parameters:
//   - world: the world to search; the navigation mesh is per world.
//   - start: where the route starts.
//   - destination: where it ends.
//   - a: how the unit moves. Pass nil for the default.
//   - c: how much it avoids each kind of ground. Pass nil for the default.
//
// Returns: the path nodes along the route, in order.
func WorldPath(world sm.World, start, destination sm.Vec3, a *Abilities, c *Costs) []sm.PathNode {
	return atl.AsSlice[sm.PathNode](atl.Cached("sm.pathfinder.getWorldPath").Call(world, start, destination,
		abilities(a), costs(c)))
}

// [server] The path nodes within a distance range of a position, nearest first.
//
// Parameters:
//   - position: the position to measure from.
//   - minDistance: the nearest distance to include, in meters.
//   - maxDistance: the furthest distance to include, in meters.
//
// Returns: the path nodes, nearest first.
func SortedNodes(position sm.Vec3, minDistance, maxDistance float64) []sm.PathNode {
	return atl.AsSlice[sm.PathNode](atl.Cached("sm.pathfinder.getSortedNodes").Call(position, minDistance,
		maxDistance))
}

// The result of TraversableRaycast(): whether the way is clear, and how far along it the unit
// could get, as a fraction from 0 to 1.
type Traversal struct {
	Clear    bool
	Fraction float64
}

// [server] Checks whether a unit could move in a straight line between two points.
//
// Parameters:
//   - world: the world to check in; the navigation mesh is per world.
//   - start: where the movement starts.
//   - destination: where it ends.
//   - a: how the unit moves. Pass nil for the default.
//
// Returns: whether the way is clear, and how far along it the unit gets.
func TraversableRaycast(world sm.World, start, destination sm.Vec3, a *Abilities) Traversal {
	r := atl.Cached("sm.pathfinder.traversableRaycast").CallAll(world, start, destination, abilities(a))
	return Traversal{sm.At[bool](r, 0), sm.At[float64](r, 1)}
}
