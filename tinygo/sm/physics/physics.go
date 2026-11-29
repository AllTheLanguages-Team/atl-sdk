// Physics queries and forces (sm.physics).
// Copyright (c) 2026 The ATL Team.

package physics

import (
	"atl"
	"atl/sm"
)

// What a raycast hit. `Type` says what kind of thing it was ("body", "character",
// "terrainSurface", "areaTrigger", ...); `Point` and `Normal` are in world space, `PointLocal` and
// `NormalLocal` relative to the thing hit; `Fraction` is how far along the ray the hit was, from 0
// to 1.
type RaycastHit struct {
	Type        string
	Point       sm.Vec3
	Normal      sm.Vec3
	PointLocal  sm.Vec3
	NormalLocal sm.Vec3
	Origin      sm.Vec3
	Direction   sm.Vec3
	Fraction    float64
	Raw         atl.Value
}

// Whether the ray hit a kind of thing.
//
// Parameters:
//   - t: the type, such as "body".
//
// Returns: true if the hit is of that type.
func (h RaycastHit) Is(t string) bool { return h.Type == t }

// The shape that was hit.
//
// Returns: the shape, or an empty one if the ray hit something else.
func (h RaycastHit) Shape() sm.Shape { return atl.MethodAs[sm.Shape](h.Raw, "getShape") }

// The body that was hit.
//
// Returns: the body, or an empty one if the ray hit something else.
func (h RaycastHit) Body() sm.Body { return atl.MethodAs[sm.Body](h.Raw, "getBody") }

// The character that was hit.
//
// Returns: the character, or an empty one if the ray hit something else.
func (h RaycastHit) Character() sm.Character {
	return atl.MethodAs[sm.Character](h.Raw, "getCharacter")
}

// The harvestable that was hit.
//
// Returns: the harvestable, or an empty one if the ray hit something else.
func (h RaycastHit) Harvestable() sm.Harvestable {
	return atl.MethodAs[sm.Harvestable](h.Raw, "getHarvestable")
}

// The joint that was hit.
//
// Returns: the joint, or an empty one if the ray hit something else.
func (h RaycastHit) Joint() sm.Joint { return atl.MethodAs[sm.Joint](h.Raw, "getJoint") }

// The joint that was hit.
//
// Returns: the joint, or an empty one if the ray hit something else.
func (h RaycastHit) AreaTrigger() sm.AreaTrigger {
	return sm.NewAreaTrigger(h.Raw.Method("getAreaTrigger"))
}

// A lift that was hit, and whether its top was hit.
type LiftHit struct {
	Lift  sm.Lift
	IsTop bool
}

// The lift that was hit.
//
// Returns: the lift and whether its top was hit.
func (h RaycastHit) Lift() LiftHit {
	r := h.Raw.MethodAll("getLiftData")
	return LiftHit{sm.At[sm.Lift](r, 0), sm.At[bool](r, 1)}
}

// The material of the terrain asset that was hit, such as a rock.
//
// Returns: the material's name.
func (h RaycastHit) TerrainAssetMaterial() string {
	return atl.MethodAs[string](h.Raw, "getTerrainAssetMaterialName")
}

// Options for a raycast: a body to ignore (`Ignore`) and which kinds of thing to hit (`Mask`, from
// sm.physics.filter).
type RaycastOptions struct {
	Ignore sm.Body
	Mask   *int
}

// Turns the game's raycast results into a RaycastHit.
//
// Parameters:
//   - r: the raycast function's results.
//
// Returns: the hit and true, or false on a miss.
func ToHit(r []atl.Value) (RaycastHit, bool) {
	if len(r) < 2 || !r[0].Truthy() {
		return RaycastHit{}, false
	}
	res := r[1]
	return RaycastHit{
		Type:        atl.FieldAs[string](res, "type"),
		Point:       atl.FieldAs[sm.Vec3](res, "pointWorld"),
		Normal:      atl.FieldAs[sm.Vec3](res, "normalWorld"),
		PointLocal:  atl.FieldAs[sm.Vec3](res, "pointLocal"),
		NormalLocal: atl.FieldAs[sm.Vec3](res, "normalLocal"),
		Origin:      atl.FieldAs[sm.Vec3](res, "originWorld"),
		Direction:   atl.FieldAs[sm.Vec3](res, "directionWorld"),
		Fraction:    res.Number("fraction"),
		Raw:         res,
	}, true
}

// Casts a ray between two points and reports the first thing it hits.
//
// Parameters:
//   - from: where the ray starts.
//   - to: where it ends.
//   - o: a body to ignore and which kinds of thing to hit.
//
// Returns: the hit and true, or false if the ray hit nothing.
func Raycast(from, to sm.Vec3, o RaycastOptions) (RaycastHit, bool) {
	return ToHit(atl.Cached("sm.physics.raycast").CallAll(from, to, o.Ignore, o.Mask))
}

// Casts a ray that can only hit one body.
//
// Parameters:
//   - from: where the ray starts.
//   - to: where it ends.
//   - target: the body it can hit.
//
// Returns: the hit and true, or false on a miss.
func RaycastTarget(from, to sm.Vec3, target sm.Body) (RaycastHit, bool) {
	return ToHit(atl.Cached("sm.physics.raycastTarget").CallAll(from, to, target))
}

// Moves a sphere along a line and reports the first thing it touches.
//
// Parameters:
//   - from: where the sphere starts.
//   - to: where it ends.
//   - radius: the sphere's radius, in meters.
//   - o: a body to ignore and which kinds of thing to hit.
//
// Returns: the hit and true, or false on a miss.
func Spherecast(from, to sm.Vec3, radius float64, o RaycastOptions) (RaycastHit, bool) {
	return ToHit(atl.Cached("sm.physics.spherecast").CallAll(from, to, radius, o.Ignore, o.Mask))
}

// Moves a capsule along a line and reports the first thing it touches.
//
// Parameters:
//   - from: where the capsule starts.
//   - to: where it ends.
//   - radius: the capsule's radius, in meters.
//   - height: the capsule's height, in meters.
//   - o: a body to ignore and which kinds of thing to hit.
//
// Returns: the hit and true, or false on a miss.
func Capsulecast(from, to sm.Vec3, radius, height float64, o RaycastOptions) (RaycastHit, bool) {
	return ToHit(atl.Cached("sm.physics.capsulecast").CallAll(from, to, radius, height, o.Ignore, o.Mask))
}

// What overlaps a volume: the bodies, characters and harvestables in it.
type Contacts struct {
	Bodies       []sm.Body
	Characters   []sm.Character
	Harvestables []sm.Harvestable
	Raw          atl.Value
}

// Turns the game's contacts table into a Contacts.
//
// Parameters:
//   - t: the contacts table a physics query returned.
//
// Returns: the bodies, characters and harvestables.
func ToContacts(t atl.Value) Contacts {
	return Contacts{atl.AsSlice[sm.Body](t.Field("bodies")), atl.AsSlice[sm.Character](t.Field("characters")),
		atl.AsSlice[sm.Harvestable](t.Field("harvestables")), t}
}

// Finds everything inside a sphere.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - mask: which kinds of thing to find, from sm.physics.filter. Pass nil for all.
//
// Returns: the bodies, characters and harvestables inside.
func SphereContacts(center sm.Vec3, radius float64, mask *int) Contacts {
	return ToContacts(atl.Cached("sm.physics.getSphereContacts").Call(center, radius, nil, mask))
}

// Finds everything inside a box.
//
// Parameters:
//   - center: the box's center.
//   - rotation: how the box is rotated.
//   - halfExtents: half the box's size along x, y and z.
//   - world: the world to search.
//   - mask: which kinds of thing to find. Pass nil for all.
//
// Returns: the bodies, characters and harvestables inside.
func BoxContacts(center sm.Vec3, rotation sm.Quat, halfExtents sm.Vec3, world sm.World, mask *int) Contacts {
	return ToContacts(atl.Cached("sm.physics.getBoxContacts").Call(center, rotation, halfExtents, world, mask))
}

// Finds the shapes inside a sphere.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - world: the world to search.
//
// Returns: the shapes.
func ShapesInSphere(center sm.Vec3, radius float64, world sm.World) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.physics.getShapeContactsInSphere").Call(center, radius, world))
}

// Finds the shapes inside a box.
//
// Parameters:
//   - center: the box's center.
//   - rotation: how the box is rotated.
//   - halfExtents: half the box's size along x, y and z.
//   - world: the world to search.
//
// Returns: the shapes.
func ShapesInBox(center sm.Vec3, rotation sm.Quat, halfExtents sm.Vec3, world sm.World) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.physics.getShapeContactsInBox").Call(center, rotation, halfExtents, world))
}

// Whether anything is inside a sphere.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - includeTerrain: true to count terrain.
//   - countWater: true to count water.
//
// Returns: true if something is inside.
func SphereHasContact(center sm.Vec3, radius float64, includeTerrain, countWater bool) bool {
	return atl.CallAs[bool](atl.Cached("sm.physics.sphereHasContact"), center, radius, includeTerrain, countWater)
}

// How many things are inside a sphere.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - includeTerrain: true to count terrain.
//   - countWater: true to count water.
//
// Returns: the count.
func SphereContactCount(center sm.Vec3, radius float64, includeTerrain, countWater bool) int {
	return atl.CallAs[int](atl.Cached("sm.physics.sphereContactCount"), center, radius, includeTerrain, countWater)
}

// Whether anything is inside a capsule between two points.
//
// Parameters:
//   - from: one end of the capsule.
//   - to: the other end.
//   - radius: the capsule's radius, in meters.
//   - mask: which kinds of thing to count. Pass nil for all.
//
// Returns: true if something is inside.
func CapsuleHasContact(from, to sm.Vec3, radius float64, mask *int) bool {
	return atl.CallAs[bool](atl.Cached("sm.physics.capsuleHasContact"), from, to, radius, mask)
}

// How many things are inside a capsule between two points.
//
// Parameters:
//   - from: one end of the capsule.
//   - to: the other end.
//   - radius: the capsule's radius, in meters.
//   - mask: which kinds of thing to count. Pass nil for all.
//
// Returns: the count.
func CapsuleContactCount(from, to sm.Vec3, radius float64, mask *int) int {
	return atl.CallAs[int](atl.Cached("sm.physics.capsuleContactCount"), from, to, radius, mask)
}

// A cheap raycast that only reports how far the ray got.
//
// Parameters:
//   - start: where the ray starts.
//   - direction: the ray's direction and full length.
//
// Returns: how far it got before a hit, as a fraction of `direction` from 0 to 1, and true; or
// false on a miss.
func DistanceRaycast(start, direction sm.Vec3) (float64, bool) {
	r := atl.Cached("sm.physics.distanceRaycast").CallAll(start, direction)
	if len(r) < 2 || !r[0].Truthy() {
		return 0, false
	}
	return r[1].ToNumber(), true
}

// The kind of a Cast.
type CastKind int

const (
	CastRay CastKind = iota
	CastSphere
)

// One cast in a Multicast() batch: a ray or a sphere moved from From to To, which kinds of thing it
// hits (Mask), and item uuids to ignore (IgnoreUuids). Make one with Ray() or Sphere().
type Cast struct {
	Kind        CastKind
	From, To    sm.Vec3
	Radius      float64
	Mask        *int
	IgnoreUuids []sm.Uuid
}

// A ray cast for Multicast().
//
// Parameters:
//   - from: where the ray starts, in world space.
//   - to: where it ends.
//   - mask: which kinds of thing it hits, from Filter() values combined with |; nil hits
//     everything.
//
// Returns: the cast.
func Ray(from, to sm.Vec3, mask *int) Cast { return Cast{CastRay, from, to, 0, mask, nil} }

// A sphere cast for Multicast(): a sphere moved along a line, which hits anything it touches.
//
// Parameters:
//   - from: where the sphere's center starts, in world space.
//   - to: where it ends.
//   - radius: the sphere's radius, in meters.
//   - mask: which kinds of thing it hits, from Filter() values combined with |; nil hits
//     everything.
//
// Returns: the cast.
func Sphere(from, to sm.Vec3, radius float64, mask *int) Cast {
	return Cast{CastSphere, from, to, radius, mask, nil}
}

// Runs many ray and sphere casts in one go, which is much faster than casting them one by one.
//
// Parameters:
//   - casts: the casts to run, made with physics.Cast.
//   - world: the world to cast in. Pass sm.World{} for the current world.
//
// Returns: one result per cast, in the same order; nothing for a miss.
func Multicast(casts []Cast, world sm.World) []*RaycastHit {
	list := atl.Table()
	for _, c := range casts {
		t := atl.Table()
		if c.Kind == CastSphere {
			t.Set("type", "sphere")
		} else {
			t.Set("type", "ray")
		}
		t.Set("startPoint", c.From).Set("endPoint", c.To)
		if c.Kind == CastSphere {
			t.Set("radius", c.Radius)
		}
		if c.Mask != nil {
			t.Set("mask", *c.Mask)
		}
		if len(c.IgnoreUuids) > 0 {
			t.Set("ignoreUuids", atl.List(c.IgnoreUuids))
		}
		list.Append(t)
	}
	results := atl.Cached("sm.physics.multicast").Call(list, world)
	if !results.Is(atl.TypeTable) {
		return nil
	}
	n := results.Len()
	out := make([]*RaycastHit, n)
	for i := 1; i <= n; i++ {
		pair := results.Index(i)
		if hit, ok := ToHit([]atl.Value{pair.Index(1), pair.Index(2)}); ok {
			out[i-1] = &hit
		}
	}
	return out
}

// Whether a point is in water or another liquid.
//
// Parameters:
//   - point: a point in world space, in meters.
//
// Returns: true if it's in liquid.
func IsPointInLiquid(point sm.Vec3) bool {
	return atl.CallAs[bool](atl.Cached("sm.physics.isPointInLiquid"), point)
}

// Whether a sphere touches water or another liquid.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//
// Returns: true if it touches liquid.
func IsSphereInLiquid(center sm.Vec3, radius float64) bool {
	return atl.CallAs[bool](atl.Cached("sm.physics.isSphereHittingLiquid"), center, nil, radius)
}

// The material of the ground at a point, for footstep and impact sounds.
//
// Parameters:
//   - point: a point in world space, in meters.
//
// Returns: the material's name.
func GroundMaterial(point sm.Vec3) string {
	return atl.CallAs[string](atl.Cached("sm.physics.getGroundMaterial"), point)
}

// The id of a physics material.
//
// Parameters:
//   - material: the material's name, such as "Wood".
//
// Returns: the material's id.
func MaterialID(material string) int {
	return atl.CallAs[int](atl.Cached("sm.physics.getMaterialId"), material)
}

// Looks up a raycast filter by name, for a raycast's `Mask`. Filters can be combined with |.
//
// Parameters:
//   - name: a key of sm.physics.filter, such as "dynamicBody", "character" or "all".
//
// Returns: the filter's bit value.
func Filter(name string) int { return atl.FieldAs[int](atl.Cached("sm.physics.filter"), name) }

// [server] How strong gravity is.
//
// Returns: the gravity, in meters per second squared.
func Gravity() float64 { return atl.CallAs[float64](atl.Cached("sm.physics.getGravity")) }

// [server] Changes how strong gravity is.
//
// Parameters:
//   - g: the gravity, in meters per second squared.
func SetGravity(g float64) { atl.Cached("sm.physics.setGravity").Invoke(g) }

// Settings for an explosion: its destruction Level, how far it destroys things
// (DestructionRadius) and pushes them (ImpulseRadius), how hard it pushes (Magnitude), and which
// Effect to play. Start from NewExplosionOptions().
type ExplosionOptions struct {
	Level             int
	DestructionRadius float64
	ImpulseRadius     float64
	Magnitude         float64
	Effect            *string
}

// The default explosion settings: level 5, destruction radius 0.5, impulse radius 2, magnitude 20,
// and the game's default effect.
//
// Returns: the settings, ready to change.
func NewExplosionOptions() ExplosionOptions {
	return ExplosionOptions{Level: 5, DestructionRadius: 0.5, ImpulseRadius: 2, Magnitude: 20}
}

// [server] Makes an explosion that damages and pushes what's around it.
//
// Parameters:
//   - position: where it happens.
//   - o: its strength, reach and effect.
func Explode(position sm.Vec3, o ExplosionOptions) {
	atl.Cached("sm.physics.explode").Invoke(position, o.Level, o.DestructionRadius, o.ImpulseRadius, o.Magnitude,
		o.Effect)
}
