// The core Scrap Mechanic API: game object types (Shape, Body, Interactable, Character,
// Player, World, ...). The sm.* namespaces that operate on them are the atl/sm/... packages.
// Copyright (c) 2026 The ATL Team.

package sm

import (
	"atl"
	"atl/sys"
)

// Calls the Lua method `name` on the object.
func call(o atl.Wrapper, name string, args ...any) { o.Value().InvokeMethod(name, args...) }

// Calls the Lua method `name` on the object and converts its first result to R.
func callR[R any](o atl.Wrapper, name string, args ...any) R {
	return atl.MethodAs[R](o.Value(), name, args...)
}

// Calls the Lua method `name` on the object and converts its first result to a slice.
func callList[E any](o atl.Wrapper, name string, args ...any) []E {
	return atl.AsSlice[E](o.Value().Method(name, args...))
}

// Calls the Lua method `name` on the object and returns every result.
func callAll(o atl.Wrapper, name string, args ...any) []atl.Value {
	return o.Value().MethodAll(name, args...)
}

// Converts one result of a call that returns several values.
//
// Parameters:
//   - r: the results.
//   - i: the 0-based index of the result to take.
//
// Returns: result i converted to T, or T's zero value if there are fewer results.
func At[T any](r []atl.Value, i int) T {
	if i < len(r) {
		return atl.As[T](r[i])
	}
	var zero T
	return zero
}

// A box aligned to the world axes, given by its minimum and maximum corners.
type Aabb struct {
	Min, Max Vec3
}

// Which faces of a shape or joint other things can be built onto: `Positive` for the +x, +y and +z
// faces and `Negative` for the -x, -y and -z faces, with 1 where the face is sticky.
type Sticky struct {
	Positive, Negative Vec3
}

// A terrain color as red, green and blue from 0 to 1, as terrain scripts and terrainTile use it.
type TerrainColor struct {
	R, G, B float64
}

// How much of each of the 8 ground materials is at a point of terrain.
type MaterialWeights struct {
	Weights [8]float64
}

// One place to spawn mining loot, as WorldClass.ServerOnMining() receives it.
type MineSpawn struct {
	Position Vec3
	SpawnID  int
}

// How a shape is destroyed: the attack's strength (`AttackLevel`), and optionally the kind of
// destruction (an sm.shape.destructionType value) and where it came from.
type Destruction struct {
	AttackLevel int
	Type        *int
	Position    *Vec3
	Normal      *Vec3
}

// Reads sticky directions from either two results or one table.
func toSticky(r []atl.Value) Sticky {
	if len(r) >= 2 {
		return Sticky{atl.As[Vec3](r[0]), atl.As[Vec3](r[1])}
	}
	if len(r) == 1 && r[0].Is(atl.TypeTable) {
		return Sticky{atl.As[Vec3](r[0].Index(1)), atl.As[Vec3](r[0].Index(2))}
	}
	return Sticky{}
}

// Reads a bounding box from two results.
func toAabb(r []atl.Value) Aabb { return Aabb{At[Vec3](r, 0), At[Vec3](r, 1)} }

// Turns a Go function into a method name, for game functions that take the name of a method to
// call later. The method calls fn with the game's arguments (args.Index(1) is the first one). It's
// freed with the script, like GUI callbacks.
//
// Parameters:
//   - fn: the function to call.
//
// Returns: the method name to pass to the game.
func BindCallback(fn func(args atl.Value)) string {
	name, _ := atl.BindCallback(func(args atl.Value) atl.Value {
		fn(args)
		return atl.Value{}
	})
	return name
}

// Binds fn, which ignores its arguments, as a callback.
func bindVoid(fn func()) string { return BindCallback(func(atl.Value) { fn() }) }

// Facts about an animation: its name, its length in seconds, and whether it loops.
type AnimationInfo struct {
	Name     string
	Duration float64
	Looping  bool
}

// Reads the game's animation info table. Called for you when the game returns one.
//
// Parameters:
//   - t: the Lua table with name, duration and looping; nil gives an empty AnimationInfo.
func (a *AnimationInfo) FromLua(t atl.Value) {
	if t.IsNil() {
		*a = AnimationInfo{}
		return
	}
	*a = AnimationInfo{atl.FieldAs[string](t, "name"), t.Number("duration"), atl.FieldAs[bool](t, "looping")}
}

// An animation that is playing, and how strongly it's blended in (`Weight`, from 0 to 1).
type ActiveAnimation struct {
	Name   string
	Weight float64
}

// A block or part in the world (Lua's Shape). Every placed thing is a shape; shapes that do
// something (seats, engines, lights) also have an Interactable, and shapes stuck together form a
// Body.
type Shape struct{ atl.Object }

// The shape's id, unique while the shape exists.
//
// Returns: the id.
func (s Shape) ID() int { return callR[int](s, "getId") }

// Which item the shape is.
//
// Returns: the item's uuid.
func (s Shape) Uuid() Uuid { return callR[Uuid](s, "getShapeUuid") }

// The body the shape is part of: all the shapes stuck together with it.
//
// Returns: the body.
func (s Shape) Body() Body { return callR[Body](s, "getBody") }

// The shape's interactable, for parts that do something.
//
// Returns: the interactable, or an empty one for a plain block.
func (s Shape) Interactable() Interactable { return callR[Interactable](s, "getInteractable") }

// Where the shape is in the world.
//
// Returns: the position, in meters.
func (s Shape) WorldPosition() Vec3 { return callR[Vec3](s, "getWorldPosition") }

// How the shape is rotated in the world.
//
// Returns: the rotation.
func (s Shape) WorldRotation() Quat { return callR[Quat](s, "getWorldRotation") }

// Where the shape is on its body, in blocks from the body's origin.
//
// Returns: the position.
func (s Shape) LocalPosition() Vec3 { return callR[Vec3](s, "getLocalPosition") }

// How the shape is rotated relative to its body.
//
// Returns: the rotation.
func (s Shape) LocalRotation() Quat { return callR[Quat](s, "getLocalRotation") }

// How fast the shape is moving.
//
// Returns: the velocity, in meters per second.
func (s Shape) Velocity() Vec3 { return callR[Vec3](s, "getVelocity") }

// The direction the shape's front faces, in the world.
//
// Returns: a unit vector.
func (s Shape) At() Vec3 { return callR[Vec3](s, "getAt") }

// The direction the shape's top faces, in the world.
//
// Returns: a unit vector.
func (s Shape) Up() Vec3 { return callR[Vec3](s, "getUp") }

// The direction the shape's right side faces, in the world.
//
// Returns: a unit vector.
func (s Shape) Right() Vec3 { return callR[Vec3](s, "getRight") }

// The shape's local x axis, in the world.
//
// Returns: a unit vector.
func (s Shape) XAxis() Vec3 { return callR[Vec3](s, "getXAxis") }

// The shape's local y axis, in the world.
//
// Returns: a unit vector.
func (s Shape) YAxis() Vec3 { return callR[Vec3](s, "getYAxis") }

// The shape's local z axis, in the world.
//
// Returns: a unit vector.
func (s Shape) ZAxis() Vec3 { return callR[Vec3](s, "getZAxis") }

// The shape's size.
//
// Returns: its size along x, y and z, in blocks.
func (s Shape) BoundingBox() Vec3 { return callR[Vec3](s, "getBoundingBox") }

// The box the shape covers, in its body's coordinates.
//
// Returns: the box's minimum and maximum corners.
func (s Shape) LocalAabb() Aabb { return toAabb(callAll(s, "getLocalAabb")) }

// The shape's mass.
//
// Returns: the mass, in kilograms.
func (s Shape) Mass() float64 { return callR[float64](s, "getMass") }

// The shape's physics material, which sets its sounds and effects.
//
// Returns: the material's name, such as "Wood" or "Metal".
func (s Shape) Material() string { return callR[string](s, "getMaterial") }

// The shape's paint color.
//
// Returns: the color.
func (s Shape) Color() Color { return callR[Color](s, "getColor") }

// [server] Paints the shape.
//
// Parameters:
//   - c: the new color.
func (s Shape) SetColor(c Color) { call(s, "setColor", c) }

// Whether the shape is on fire.
//
// Returns: true while it burns.
func (s Shape) Burning() bool { return callR[bool](s, "getBurning") }

// [server] Sets the shape on fire or puts it out.
//
// Parameters:
//   - b: true to set it on fire.
func (s Shape) SetBurning(b bool) { call(s, "setBurning", b) }

// Converts a point in the world to the shape's own coordinates.
//
// Parameters:
//   - worldPoint: the point, in world space.
//
// Returns: the point, relative to the shape.
func (s Shape) TransformPoint(worldPoint Vec3) Vec3 {
	return callR[Vec3](s, "transformPoint", worldPoint)
}

// Converts a direction in the world to the shape's own coordinates.
//
// Parameters:
//   - worldDir: the direction, in world space.
//
// Returns: the direction, relative to the shape.
func (s Shape) TransformDirection(worldDir Vec3) Vec3 {
	return callR[Vec3](s, "transformDirection", worldDir)
}

// Converts a point in the shape's coordinates to the world.
//
// Parameters:
//   - localPoint: the point, relative to the shape.
//
// Returns: the point, in world space.
func (s Shape) TransformLocalPoint(localPoint Vec3) Vec3 {
	return callR[Vec3](s, "transformLocalPoint", localPoint)
}

// Converts a direction in the shape's coordinates to the world.
//
// Parameters:
//   - localDir: the direction, relative to the shape.
//
// Returns: the direction, in world space.
func (s Shape) TransformLocalDirection(localDir Vec3) Vec3 {
	return callR[Vec3](s, "transformLocalDirection", localDir)
}

// The joints attached to the shape.
//
// Parameters:
//   - onlyChildJoints: true to list only the joints placed on this shape, not the ones it's
//     attached to.
//
// Returns: the joints.
func (s Shape) Joints(onlyChildJoints bool) []Joint {
	return callList[Joint](s, "getJoints", onlyChildJoints)
}

// [server] The shapes touching this one.
//
// Returns: the shapes.
func (s Shape) Neighbours() []Shape { return callList[Shape](s, "getNeighbours") }

// The shape's position smoothed between physics ticks, for drawing effects that follow it.
//
// Returns: the position.
func (s Shape) InterpolatedWorldPosition() Vec3 {
	return callR[Vec3](s, "getInterpolatedWorldPosition")
}

// The shape's front direction smoothed between physics ticks.
//
// Returns: a unit vector.
func (s Shape) InterpolatedAt() Vec3 { return callR[Vec3](s, "getInterpolatedAt") }

// The shape's top direction smoothed between physics ticks.
//
// Returns: a unit vector.
func (s Shape) InterpolatedUp() Vec3 { return callR[Vec3](s, "getInterpolatedUp") }

// The shape's right direction smoothed between physics ticks.
//
// Returns: a unit vector.
func (s Shape) InterpolatedRight() Vec3 { return callR[Vec3](s, "getInterpolatedRight") }

// Converts a rotation in the world to one relative to the shape.
//
// Parameters:
//   - worldRotation: the rotation, in world space.
//
// Returns: the rotation, relative to the shape.
func (s Shape) TransformRotation(worldRotation Quat) Quat {
	return callR[Quat](s, "transformRotation", worldRotation)
}

// For a block shape: the block nearest to a point in the world.
//
// Parameters:
//   - worldPosition: a point in world space, in meters.
//
// Returns: the block's position, relative to the shape.
func (s Shape) ClosestBlockLocalPosition(worldPosition Vec3) Vec3 {
	return callR[Vec3](s, "getClosestBlockLocalPosition", worldPosition)
}

// How well the shape's material floats.
//
// Returns: the buoyancy.
func (s Shape) Buoyancy() float64 { return callR[float64](s, "getBuoyancy") }

// The id of the shape's physics material.
//
// Returns: the material id.
func (s Shape) MaterialID() int { return callR[int](s, "getMaterialId") }

// [client] Overrides the shape's physics material.
//
// Parameters:
//   - material: the material's id.
func (s Shape) SetPhysicsMaterial(material int) { call(s, "setPhysicsMaterial", material) }

// Turns the sounds the shape makes when it hits things on or off.
//
// Parameters:
//   - on: true to play them.
func (s Shape) SetCollisionSoundEnabled(on bool) { call(s, "setCollisionSoundEnabled", on) }

// Whether the shape is a harvested item, such as a picked crop.
//
// Returns: true for a harvested item.
func (s Shape) IsHarvest() bool { return callR[bool](s, "getIsHarvest") }

// Whether the shape's item stacks in the inventory.
//
// Returns: true if it stacks.
func (s Shape) IsStackable() bool { return callR[bool](s, "getIsStackable") }

// Which faces of the shape other things can be built onto.
//
// Returns: the sticky faces.
func (s Shape) Sticky() Sticky { return toSticky(callAll(s, "getSticky")) }

// Whether the shape is weakened and breaks more easily.
//
// Returns: true when weakened.
func (s Shape) Compromised() bool { return callR[bool](s, "getCompromised") }

// [server] Weakens the shape or makes it whole again.
//
// Parameters:
//   - on: true to weaken it.
func (s Shape) SetCompromised(on bool) { call(s, "setCompromised", on) }

// [server] Gives the shape back its default color.
func (s Shape) RemoveColor() { call(s, "removeColor") }

// [client] Makes the shape shake, for visual effect only.
//
// Parameters:
//   - shake: how strongly it shakes.
func (s Shape) ApplyShakeImpulse(shake float64) { call(s, "applyShakeImpulse", shake) }

// The shapes of the multi-shape item this shape belongs to.
//
// Returns: the shapes.
func (s Shape) MultiShapeShapes() []Shape { return callList[Shape](s, "getMultiShapeShapes") }

// The joints of the multi-shape item this shape belongs to.
//
// Returns: the joints.
func (s Shape) MultiShapeJoints() []Joint { return callList[Joint](s, "getMultiShapeJoints") }

// Whether the shape is a pipe.
//
// Returns: true for a pipe.
func (s Shape) IsPipe() bool { return callR[bool](s, "isPipe") }

// Where the pipe connects to other pipes.
//
// Parameters:
//   - direction: only list the connections in one direction. Pass nil for all.
//
// Returns: the connection offsets, relative to the shape.
func (s Shape) PipeOffsets(direction *int) []Vec3 {
	return callList[Vec3](s, "getPipeOffsets", direction)
}

// [server] The pipes connected to this one.
//
// Returns: the pipe shapes.
func (s Shape) PipedNeighbours() []Shape { return callList[Shape](s, "getPipedNeighbours") }

// Which of the part's containers pipes take items out of, from its shapeset definition.
//
// Returns: the container index.
func (s Shape) OutputContainerIndex() int { return callR[int](s, "getShapeOutputContainerIndex") }

// [server] Pushes the shape.
//
// Parameters:
//   - impulse: the push's direction and strength.
//   - worldSpace: true if `impulse` is in world space; false for the shape's own space.
//   - offset: where on the shape to push, relative to its center.
func (s Shape) ApplyImpulse(impulse Vec3, worldSpace bool, offset Vec3) {
	atl.Cached("sm.physics.applyImpulse").Invoke(s, impulse, worldSpace, offset)
}

// [server] Destroys the shape.
//
// Parameters:
//   - attackLevel: how strong the attack is; tougher materials need a higher level.
func (s Shape) Destroy(attackLevel int) { call(s, "destroyShape", attackLevel) }

// [server] Destroys the shape, with full details of how.
//
// Parameters:
//   - d: the attack level, destruction type and where it came from.
func (s Shape) DestroyWith(d Destruction) {
	call(s, "destroyShape", d.AttackLevel, d.Type, d.Position, d.Normal)
}

// [server] Removes some of a block shape's blocks.
//
// Parameters:
//   - localPosition: the corner of the box of blocks to remove, relative to the shape.
//   - size: the box's size, in blocks.
//   - d: how the blocks are destroyed.
func (s Shape) DestroyBlock(localPosition, size Vec3, d Destruction) {
	call(s, "destroyBlock", localPosition, size, d.AttackLevel, d.Type, d.Position, d.Normal)
}

// [server] Swaps the shape for another item in the same place.
//
// Parameters:
//   - uuid: the new item's uuid.
func (s Shape) Replace(uuid Uuid) { call(s, "replaceShape", uuid) }

// [server] Places a joint on the shape.
//
// Parameters:
//   - uuid: the joint's uuid.
//   - localPosition: where to place it, on the shape's grid.
//   - direction: which way it faces.
//
// Returns: the new joint.
func (s Shape) CreateJoint(uuid Uuid, localPosition, direction Vec3) Joint {
	return callR[Joint](s, "createJoint", uuid, localPosition, direction)
}

// A rigid body: shapes stuck directly to each other that move as one (Lua's Body). Bodies joined
// by joints (bearings, pistons) together make a creation.
type Body struct{ atl.Object }

// The body's id, unique while it exists.
//
// Returns: the id.
func (b Body) ID() int { return callR[int](b, "getId") }

// [server] The id of the creation the body belongs to: all bodies connected to it by joints.
//
// Returns: the creation's id.
func (b Body) CreationID() int { return callR[int](b, "getCreationId") }

// The world the body is in.
//
// Returns: the world.
func (b Body) World() World { return callR[World](b, "getWorld") }

// Where the body's origin is in the world.
//
// Returns: the position.
func (b Body) WorldPosition() Vec3 { return callR[Vec3](b, "getWorldPosition") }

// The body's center of mass.
//
// Returns: the position, in world space.
func (b Body) CenterOfMass() Vec3 { return callR[Vec3](b, "getCenterOfMassPosition") }

// How fast the body is moving.
//
// Returns: the velocity, in meters per second.
func (b Body) Velocity() Vec3 { return callR[Vec3](b, "getVelocity") }

// How fast the body is spinning.
//
// Returns: the angular velocity, in radians per second around each axis.
func (b Body) AngularVelocity() Vec3 { return callR[Vec3](b, "getAngularVelocity") }

// The body's total mass.
//
// Returns: the mass, in kilograms.
func (b Body) Mass() float64 { return callR[float64](b, "getMass") }

// The box the body covers, in its own coordinates.
//
// Returns: the box's minimum and maximum corners.
func (b Body) LocalAabb() Aabb { return toAabb(callAll(b, "getLocalAabb")) }

// The box aligned to the world axes that contains the whole body.
//
// Returns: the box's minimum and maximum corners.
func (b Body) WorldAabb() Aabb { return toAabb(callAll(b, "getWorldAabb")) }

// The body's shapes.
//
// Returns: the shapes.
func (b Body) Shapes() []Shape { return callList[Shape](b, "getShapes") }

// The interactables of the body's parts.
//
// Returns: the interactables.
func (b Body) Interactables() []Interactable { return callList[Interactable](b, "getInteractables") }

// The joints on the body.
//
// Returns: the joints.
func (b Body) Joints() []Joint { return callList[Joint](b, "getJoints") }

// Every body in the creation this body belongs to.
//
// Returns: the bodies.
func (b Body) CreationBodies() []Body { return callList[Body](b, "getCreationBodies") }

// Every shape in the creation this body belongs to.
//
// Returns: the shapes.
func (b Body) CreationShapes() []Shape { return callList[Shape](b, "getCreationShapes") }

// Every joint in the creation this body belongs to.
//
// Returns: the joints.
func (b Body) CreationJoints() []Joint { return callList[Joint](b, "getCreationJoints") }

// [server] The characters sitting in the body's seats.
//
// Returns: the characters.
func (b Body) SeatedCharacters() []Character { return callList[Character](b, "getAllSeatedCharacter") }

// How many shapes the body has.
//
// Returns: the count.
func (b Body) ShapeCount() int { return callR[int](b, "getShapeCount") }

// One of the body's shapes, by position in its list.
//
// Parameters:
//   - index: its position in the body's list of shapes (see ShapeCount()).
//
// Returns: the shape.
func (b Body) Shape(index int) Shape { return callR[Shape](b, "getShape", index) }

// The body's shapes of one kind.
//
// Parameters:
//   - uuid: the item's uuid.
//
// Returns: the shapes.
func (b Body) ShapesByUuid(uuid Uuid) []Shape { return callList[Shape](b, "getShapesByUuid", uuid) }

// Whether the body changed (shapes added, removed or painted) after a tick. Compare with
// game.CurrentTick().
//
// Parameters:
//   - tick: the tick to compare with.
//
// Returns: true if it changed since then.
func (b Body) HasChanged(tick int) bool { return callR[bool](b, "hasChanged", tick) }

// The lift the body is on.
//
// Returns: the lift, or an empty one if it isn't on a lift.
func (b Body) Lift() Lift { return atl.CallAs[Lift](atl.Cached("sm.body.getLift"), b) }

// Whether the body is a ghost that nothing collides with.
//
// Returns: true for a ghost body.
func (b Body) IsGhost() bool { return callR[bool](b, "isGhost") }

// Whether the body is held by an invisible lift (lifts.CreateVirtual()).
//
// Returns: true while held.
func (b Body) IsOnVirtualLift() bool { return callR[bool](b, "isOnVirtualLift") }

// Whether players may connect things to the body with the connect tool.
//
// Returns: true if allowed.
func (b Body) IsConnectable() bool { return callR[bool](b, "isConnectable") }

// Whether players may pick the body up with a lift.
//
// Returns: true if allowed.
func (b Body) IsLiftable() bool { return callR[bool](b, "isLiftable") }

// Whether the body may become movable when it's knocked loose.
//
// Returns: true if allowed.
func (b Body) IsConvertibleToDynamic() bool { return callR[bool](b, "isConvertibleToDynamic") }

// [server] Allows or forbids connecting things to the body.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetConnectable(v bool) { call(b, "setConnectable", v) }

// [server] Allows or forbids lifting the body.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetLiftable(v bool) { call(b, "setLiftable", v) }

// [server] Allows or forbids the body becoming movable.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetConvertibleToDynamic(v bool) { call(b, "setConvertibleToDynamic", v) }

// Whether the body is fixed in place, like a building.
//
// Returns: true for a static body.
func (b Body) IsStatic() bool { return callR[bool](b, "isStatic") }

// Whether the body moves with physics.
//
// Returns: true for a dynamic body.
func (b Body) IsDynamic() bool { return callR[bool](b, "isDynamic") }

// Whether the body is on a lift.
//
// Returns: true while on a lift.
func (b Body) IsOnLift() bool { return callR[bool](b, "isOnLift") }

// Whether players may build onto the body.
//
// Returns: true if allowed.
func (b Body) IsBuildable() bool { return callR[bool](b, "isBuildable") }

// Whether the body can be damaged and destroyed.
//
// Returns: true if allowed.
func (b Body) IsDestructable() bool { return callR[bool](b, "isDestructable") }

// Whether players may remove the body's shapes.
//
// Returns: true if allowed.
func (b Body) IsErasable() bool { return callR[bool](b, "isErasable") }

// Whether players may paint the body.
//
// Returns: true if allowed.
func (b Body) IsPaintable() bool { return callR[bool](b, "isPaintable") }

// Whether players may use the body's parts, such as seats and switches.
//
// Returns: true if allowed.
func (b Body) IsUsable() bool { return callR[bool](b, "isUsable") }

// [server] Allows or forbids building onto the body.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetBuildable(v bool) { call(b, "setBuildable", v) }

// [server] Allows or forbids damaging the body.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetDestructable(v bool) { call(b, "setDestructable", v) }

// [server] Allows or forbids removing the body's shapes.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetErasable(v bool) { call(b, "setErasable", v) }

// [server] Allows or forbids painting the body.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetPaintable(v bool) { call(b, "setPaintable", v) }

// [server] Allows or forbids using the body's parts.
//
// Parameters:
//   - v: true to allow it.
func (b Body) SetUsable(v bool) { call(b, "setUsable", v) }

// Converts a point in the world to the body's coordinates.
//
// Parameters:
//   - worldPoint: the point, in world space.
//
// Returns: the point, relative to the body.
func (b Body) TransformPoint(worldPoint Vec3) Vec3 {
	return callR[Vec3](b, "transformPoint", worldPoint)
}

// Converts a point in the body's coordinates to the world.
//
// Parameters:
//   - localPoint: the point, relative to the body.
//
// Returns: the point, in world space.
func (b Body) TransformLocalPoint(localPoint Vec3) Vec3 {
	return callR[Vec3](b, "transformLocalPoint", localPoint)
}

// Converts a point in the world to the body's coordinates.
//
// Parameters:
//   - worldPoint: the point, in world space.
//
// Returns: the point, relative to the body.
func (b Body) TransformWorldPoint(worldPoint Vec3) Vec3 {
	return callR[Vec3](b, "transformWorldPoint", worldPoint)
}

// [server] Pushes the shape.
//
// Parameters:
//   - impulse: the push's direction and strength.
//   - worldSpace: true if `impulse` is in world space; false for the shape's own space.
//   - offset: where on the shape to push, relative to its center.
func (b Body) ApplyImpulse(impulse Vec3, worldSpace bool, offset Vec3) {
	atl.Cached("sm.physics.applyImpulse").Invoke(b, impulse, worldSpace, offset)
}

// [server] Spins the body.
//
// Parameters:
//   - torque: the spin's axis and strength.
//   - worldSpace: true if `torque` is in world space; false for the body's own space.
func (b Body) ApplyTorque(torque Vec3, worldSpace bool) {
	atl.Cached("sm.physics.applyTorque").Invoke(b, torque, worldSpace)
}

// [server] Adds a block to the body.
//
// Parameters:
//   - uuid: the block's uuid.
//   - size: the block's size, in blocks.
//   - localPosition: where its corner goes, relative to the body.
//   - forceAccept: true to place it even if it overlaps something.
//
// Returns: the new shape.
func (b Body) CreateBlock(uuid Uuid, size, localPosition Vec3, forceAccept bool) Shape {
	return callR[Shape](b, "createBlock", uuid, size, localPosition, forceAccept)
}

// [server] Adds a part to the body.
//
// Parameters:
//   - uuid: the part's uuid.
//   - localPosition: where it goes, relative to the body.
//   - zAxis: the direction the part's z axis points.
//   - xAxis: the direction the part's x axis points.
//   - forceAccept: true to place it even if it overlaps something.
//
// Returns: the new shape.
func (b Body) CreatePart(uuid Uuid, localPosition, zAxis, xAxis Vec3, forceAccept bool) Shape {
	return callR[Shape](b, "createPart", uuid, localPosition, zAxis, xAxis, forceAccept)
}

// [server] Adds a wedge to the body.
//
// Parameters:
//   - uuid: the wedge's uuid.
//   - size: the wedge's size, in blocks.
//   - localPosition: where it goes, relative to the body.
//   - zAxis: the direction the wedge's z axis points.
//   - xAxis: the direction the wedge's x axis points.
//   - forceAccept: true to place it even if it overlaps something.
func (b Body) CreateWedge(uuid Uuid, size, localPosition, zAxis, xAxis Vec3, forceAccept bool) {
	call(b, "createWedge", uuid, size, localPosition, zAxis, xAxis, forceAccept)
}

// [server] Destroys the whole creation the body belongs to.
func (b Body) DestroyCreation() { call(b, "destroyCreation") }

// Connection types between interactables, combinable with |.
type Connection int

const (
	ConnectionNone        Connection = 0
	ConnectionLogic       Connection = 1
	ConnectionPower       Connection = 2
	ConnectionBearing     Connection = 4
	ConnectionSeated      Connection = 8
	ConnectionPiston      Connection = 16
	ConnectionGasoline    Connection = 256
	ConnectionElectricity Connection = 512
	ConnectionWater       Connection = 1024
	ConnectionAmmo        Connection = 2048
)

// The working side of a part (Lua's Interactable): its connections to other parts, its on/off
// state and power, its containers, and its seat. Every part that does something has one.
type Interactable struct{ atl.Object }

// The interactable's id, unique while it exists.
//
// Returns: the id.
func (i Interactable) ID() int { return callR[int](i, "getId") }

// The shape the interactable belongs to.
//
// Returns: the shape.
func (i Interactable) Shape() Shape { return callR[Shape](i, "getShape") }

// The body the interactable's shape is part of.
//
// Returns: the body.
func (i Interactable) Body() Body { return callR[Body](i, "getBody") }

// What kind of interactable it is, from its shapeset.
//
// Returns: the type, such as "engine", "seat" or "button".
func (i Interactable) Type() string { return callR[string](i, "getType") }

// Whether the part is switched on: the value it outputs on logic connections.
//
// Returns: true when on.
func (i Interactable) IsActive() bool { return callR[bool](i, "isActive") }

// [server] Switches the part on or off, which connected parts see as its logic output.
//
// Parameters:
//   - on: true to switch it on.
func (i Interactable) SetActive(on bool) { call(i, "setActive", on) }

// The power the part outputs, such as a seat's throttle.
//
// Returns: the power value.
func (i Interactable) Power() float64 { return callR[float64](i, "getPower") }

// [server] Sets the power the part outputs.
//
// Parameters:
//   - p: the power value.
func (i Interactable) SetPower(p float64) { call(i, "setPower", p) }

// The parts connected into this one: its inputs.
//
// Parameters:
//   - filter: only connections of these kinds. Pass nil for all.
//
// Returns: the parent interactables.
func (i Interactable) Parents(filter *Connection) []Interactable {
	return callList[Interactable](i, "getParents", filter)
}

// The parts this one is connected to: its outputs.
//
// Parameters:
//   - filter: only connections of these kinds. Pass nil for all.
//
// Returns: the child interactables.
func (i Interactable) Children(filter *Connection) []Interactable {
	return callList[Interactable](i, "getChildren", filter)
}

// The one part connected into this one, for parts that accept a single input.
//
// Returns: the parent, or an empty one if there isn't exactly one.
func (i Interactable) SingleParent() Interactable { return callR[Interactable](i, "getSingleParent") }

// [server] Connects this part's output to another part.
//
// Parameters:
//   - child: the part to connect to.
//
// Returns: true if the connection was made.
func (i Interactable) Connect(child Interactable) bool { return callR[bool](i, "connect", child) }

// [server] Removes a connection to another part.
//
// Parameters:
//   - child: the connected part.
//
// Returns: true if there was a connection to remove.
func (i Interactable) Disconnect(child Interactable) bool { return callR[bool](i, "disconnect", child) }

// [server] Data the part shares with other server scripts.
//
// Returns: the data table.
func (i Interactable) PublicData() atl.Value { return callR[atl.Value](i, "getPublicData") }

// [server] Sets the data the part shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (i Interactable) SetPublicData(t atl.Value) { call(i, "setPublicData", t) }

// Whether the part is a seat.
//
// Returns: true for a seat.
func (i Interactable) HasSeat() bool { return callR[bool](i, "hasSeat") }

// The character sitting in the seat.
//
// Returns: the character, or an empty one if the seat is empty.
func (i Interactable) SeatCharacter() Character { return callR[Character](i, "getSeatCharacter") }

// [client] Shows another frame of the part's animated texture, such as a lit button.
//
// Parameters:
//   - index: the frame to show, counting from 0 in the texture's frame strip.
func (i Interactable) SetUvFrameIndex(index int) { call(i, "setUvFrameIndex", index) }

// [client] Sets how brightly the part's glowing areas glow.
//
// Parameters:
//   - v: the multiplier; 0 is off, 1 is full.
func (i Interactable) SetGlowMultiplier(v float64) { call(i, "setGlowMultiplier", v) }

// [client] Turns one of the part's animations on or off.
//
// Parameters:
//   - name: the animation's name.
//   - on: true to play it.
func (i Interactable) SetAnimEnabled(name string, on bool) { call(i, "setAnimEnabled", name, on) }

// [client] Shows a point in one of the part's animations.
//
// Parameters:
//   - name: the animation's name.
//   - progress: how far through it, from 0 to 1.
func (i Interactable) SetAnimProgress(name string, progress float64) {
	call(i, "setAnimProgress", name, progress)
}

// [client] Shows or hides part of the part's model.
//
// Parameters:
//   - name: the sub-mesh's name.
//   - visible: true to show it.
func (i Interactable) SetSubMeshVisible(name string, visible bool) {
	call(i, "setSubMeshVisible", name, visible)
}

// One of the part's containers, such as a chest's storage.
//
// Parameters:
//   - index: which container.
//
// Returns: the container, or an empty one if there is none at that index.
func (i Interactable) Container(index int) Container {
	return callR[Container](i, "getContainer", index)
}

// [server] Gives the part a container.
//
// Parameters:
//   - index: which container slot to fill.
//   - size: how many item slots it has.
//   - stackSize: the most items per slot. Pass nil for each item's own stack size.
//
// Returns: the new container.
func (i Interactable) AddContainer(index, size int, stackSize *int) Container {
	return callR[Container](i, "addContainer", index, size, stackSize)
}

// [server] Removes one of the part's containers.
//
// Parameters:
//   - index: which container.
func (i Interactable) RemoveContainer(index int) { call(i, "removeContainer", index) }

// How many parts can connect into this one.
//
// Returns: the maximum number of inputs.
func (i Interactable) MaxParentCount() int { return callR[int](i, "getMaxParentCount") }

// How many parts this one can connect to.
//
// Returns: the maximum number of outputs.
func (i Interactable) MaxChildCount() int { return callR[int](i, "getMaxChildCount") }

// Which kinds of connection the part accepts as inputs.
//
// Returns: the connection kinds.
func (i Interactable) InputType() Connection {
	return Connection(callR[int](i, "getConnectionInputType"))
}

// Which kinds of connection the part makes as outputs.
//
// Returns: the connection kinds.
func (i Interactable) OutputType() Connection {
	return Connection(callR[int](i, "getConnectionOutputType"))
}

// Whether the part makes all of some kinds of output connection.
//
// Parameters:
//   - flags: the connection kinds.
//
// Returns: true if it makes all of them.
func (i Interactable) HasOutputType(flags Connection) bool {
	return callR[bool](i, "hasOutputType", flags)
}

// The color of the part's connection dot.
//
// Returns: the color.
func (i Interactable) ConnectionColor() Color { return callR[Color](i, "getColorNormal") }

// The color of the part's connection dot when highlighted.
//
// Returns: the color.
func (i Interactable) ConnectionHighlightColor() Color { return callR[Color](i, "getColorHighlight") }

// The joints the part controls.
//
// Returns: the joints.
func (i Interactable) Joints() []Joint { return callList[Joint](i, "getJoints") }

// The bearings the part controls.
//
// Returns: the bearings.
func (i Interactable) Bearings() []Joint { return callList[Joint](i, "getBearings") }

// The pistons the part controls.
//
// Returns: the pistons.
func (i Interactable) Pistons() []Joint { return callList[Joint](i, "getPistons") }

// [server] Makes the part control a joint, such as a bearing for steering.
//
// Parameters:
//   - child: the joint to control: a bearing or piston connected to this part.
func (i Interactable) ConnectToJoint(child Joint) { call(i, "connectToJoint", child) }

// Data stored with a connected joint.
//
// Parameters:
//   - joint: a joint this part is connected to.
//
// Returns: the data.
func (i Interactable) JointCustomData(joint Joint) atl.Value {
	return callR[atl.Value](i, "getJointCustomData", joint)
}

// [server] Stores data with a connected joint.
//
// Parameters:
//   - joint: a joint this part is connected to.
//   - data: any Lua value to keep with the joint, such as a table of settings.
func (i Interactable) SetJointCustomData(joint Joint, data atl.Value) {
	call(i, "setJointCustomData", joint, data)
}

// Whether the part changed after a tick. Compare with game.CurrentTick().
//
// Parameters:
//   - tick: the tick to compare with.
//
// Returns: true if it changed since then.
func (i Interactable) HasChanged(tick int) bool { return callR[bool](i, "hasChanged", tick) }

// [client] Data the part shares with other client scripts.
//
// Returns: the data table.
func (i Interactable) ClientPublicData() atl.Value { return callR[atl.Value](i, "getClientPublicData") }

// [client] Sets the data the part shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (i Interactable) SetClientPublicData(t atl.Value) { call(i, "setClientPublicData", t) }

// Sets the params of an interactable created from a script.
//
// Parameters:
//   - data: any Lua value; the interactable's script reads it as its params.
func (i Interactable) SetParams(data atl.Value) { call(i, "setParams", data) }

// [server] Data the part keeps while a player carries it.
//
// Returns: the data.
func (i Interactable) CarryData() atl.Value { return callR[atl.Value](i, "getCarryData") }

// [server] Sets the data the part keeps while a player carries it.
//
// Parameters:
//   - data: any Lua value; it's given back when the part is placed again.
func (i Interactable) SetCarryData(data atl.Value) { call(i, "setCarryData", data) }

// [server] Runs a function when the part is destroyed by damage.
//
// Parameters:
//   - fn: called once, when it's destroyed.
func (i Interactable) OnDamageDestruction(fn func()) { call(i, "bindDamageDestruction", bindVoid(fn)) }

// Asks for a character to sit in the seat.
//
// Parameters:
//   - character: the character, or an empty one to empty the seat.
func (i Interactable) SetSeatCharacter(character Character) { call(i, "setSeatCharacter", character) }

// The parts a seat controls from its hotbar.
//
// Returns: the parts, in hotbar order.
func (i Interactable) SeatInteractables() []Interactable {
	return callList[Interactable](i, "getSeatInteractables")
}

// Presses one of a seat's hotbar slots.
//
// Parameters:
//   - index: which slot to press, from 0 to 9, as on the seat's hotbar.
//
// Returns: true if a part was pressed.
func (i Interactable) PressSeatInteractable(index int) bool {
	return callR[bool](i, "pressSeatInteractable", index)
}

// Releases one of a seat's hotbar slots.
//
// Parameters:
//   - index: which slot to release, from 0 to 9, as on the seat's hotbar.
//
// Returns: true if a part was released.
func (i Interactable) ReleaseSeatInteractable(index int) bool {
	return callR[bool](i, "releaseSeatInteractable", index)
}

// Whether the seat is a driver's seat that steers.
//
// Returns: true for a driver's seat.
func (i Interactable) HasSteering() bool { return callR[bool](i, "hasSteering") }

// The driver's steering input.
//
// Returns: -1 for left (A), 1 for right (D), 0 for none.
func (i Interactable) SteeringAngle() float64 { return callR[float64](i, "getSteeringAngle") }

// The driver's throttle input.
//
// Returns: 1 for forward (W), -1 for back (S), 0 for none.
func (i Interactable) SteeringPower() float64 { return callR[float64](i, "getSteeringPower") }

// Whether the driver holds the sprint key.
//
// Returns: true while sprint is held.
func (i Interactable) SteeringSprint() bool { return callR[bool](i, "getSteeringSprint") }

// Sets steering flags of the seat.
//
// Parameters:
//   - flags: the flags to set.
func (i Interactable) SetSteeringFlag(flags int) { call(i, "setSteeringFlag", flags) }

// Clears steering flags of the seat.
//
// Parameters:
//   - flags: the flags to clear.
func (i Interactable) UnsetSteeringFlag(flags int) { call(i, "unsetSteeringFlag", flags) }

// How a connected bearing steers: its turning speed and angle limit to each side, and whether it's
// unlocked (free to turn).
type SteeringJoint struct {
	LeftAngleSpeed, RightAngleSpeed, LeftAngleLimit, RightAngleLimit float64
	Unlocked                                                         bool
}

// Reads how a connected bearing steers.
//
// Parameters:
//   - joint: a bearing connected to this part.
//
// Returns: its steering settings.
func (i Interactable) SteeringJoint(joint Joint) SteeringJoint {
	r := callAll(i, "getSteeringJointSettings", joint)
	return SteeringJoint{At[float64](r, 0), At[float64](r, 1), At[float64](r, 2), At[float64](r, 3), At[bool](r, 4)}
}

// [client] Changes how a connected bearing steers.
//
// Parameters:
//   - joint: a bearing connected to this part.
//   - s: the new settings.
func (i Interactable) SetSteeringJoint(joint Joint, s SteeringJoint) {
	call(i, "setSteeringJointSettings", joint, s.LeftAngleSpeed, s.RightAngleSpeed, s.LeftAngleLimit,
		s.RightAngleLimit, s.Unlocked)
}

// How far a connected bearing turns to the left.
//
// Parameters:
//   - j: a bearing connected to this part.
//
// Returns: the angle limit.
func (i Interactable) SteeringJointLeftAngleLimit(j Joint) float64 {
	return callR[float64](i, "getSteeringJointLeftAngleLimit", j)
}

// How far a connected bearing turns to the right.
//
// Parameters:
//   - j: a bearing connected to this part.
//
// Returns: the angle limit.
func (i Interactable) SteeringJointRightAngleLimit(j Joint) float64 {
	return callR[float64](i, "getSteeringJointRightAngleLimit", j)
}

// How fast a connected bearing turns to the left.
//
// Parameters:
//   - j: a bearing connected to this part.
//
// Returns: the speed.
func (i Interactable) SteeringJointLeftAngleSpeed(j Joint) float64 {
	return callR[float64](i, "getSteeringJointLeftAngleSpeed", j)
}

// How fast a connected bearing turns to the right.
//
// Parameters:
//   - j: a bearing connected to this part.
//
// Returns: the speed.
func (i Interactable) SteeringJointRightAngleSpeed(j Joint) float64 {
	return callR[float64](i, "getSteeringJointRightAngleSpeed", j)
}

// Whether a connected bearing is unlocked, free to turn.
//
// Parameters:
//   - j: a bearing connected to this part.
//
// Returns: true if unlocked.
func (i Interactable) SteeringJointUnlocked(j Joint) bool {
	return callR[bool](i, "getSteeringJointUnlocked", j)
}

// [client] Sets how far a connected bearing turns to the left.
//
// Parameters:
//   - j: a bearing connected to this part.
//   - v: the angle limit.
func (i Interactable) SetSteeringJointLeftAngleLimit(j Joint, v float64) {
	call(i, "setSteeringJointLeftAngleLimit", j, v)
}

// [client] Sets how far a connected bearing turns to the right.
//
// Parameters:
//   - j: a bearing connected to this part.
//   - v: the angle limit.
func (i Interactable) SetSteeringJointRightAngleLimit(j Joint, v float64) {
	call(i, "setSteeringJointRightAngleLimit", j, v)
}

// [client] Sets how fast a connected bearing turns to the left.
//
// Parameters:
//   - j: a bearing connected to this part.
//   - v: the turning speed.
func (i Interactable) SetSteeringJointLeftAngleSpeed(j Joint, v float64) {
	call(i, "setSteeringJointLeftAngleSpeed", j, v)
}

// [client] Sets how fast a connected bearing turns to the right.
//
// Parameters:
//   - j: a bearing connected to this part.
//   - v: the turning speed.
func (i Interactable) SetSteeringJointRightAngleSpeed(j Joint, v float64) {
	call(i, "setSteeringJointRightAngleSpeed", j, v)
}

// [client] Locks or unlocks a connected bearing.
//
// Parameters:
//   - j: a bearing connected to this part.
//   - unlocked: true to let it turn freely.
func (i Interactable) SetSteeringJointUnlocked(j Joint, unlocked bool) {
	call(i, "setSteeringJointUnlocked", j, unlocked)
}

// [client] For gyro and turret seats: the direction to aim.
//
// Parameters:
//   - direction: the direction to aim at, in world space.
func (i Interactable) SetGyroDirection(direction Vec3) { call(i, "setGyroDirection", direction) }

// [client] For gyro and turret seats: how hard it turns toward the aim.
//
// Parameters:
//   - force: how hard it turns; higher turns faster.
func (i Interactable) SetGyroForce(force float64) { call(i, "setGyroForce", force) }

// [client] For gyro and turret seats: how fast it may turn.
//
// Parameters:
//   - speed: the maximum speed.
func (i Interactable) SetGyroMaxSpeed(speed float64) { call(i, "setGyroMaxSpeed", speed) }

// [server] Overrides the color of a light part.
//
// Parameters:
//   - c: the light's new color, used instead of the part's paint color.
func (i Interactable) SetLightOverrideColor(c Color) { call(i, "setLightOverrideColor", c) }

// [server] Gives a light part back its own color.
func (i Interactable) ClearLightOverrideColor() { call(i, "clearLightOverrideColor") }

// How brightly the part's glowing areas glow.
//
// Returns: the multiplier.
func (i Interactable) GlowMultiplier() float64 { return callR[float64](i, "getGlowMultiplier") }

// [client] Which frame of its animated texture the part shows.
//
// Returns: the frame.
func (i Interactable) UvFrameIndex() int { return callR[int](i, "getUvFrameIndex") }

// [client] How strongly one of the part's poses is applied.
//
// Parameters:
//   - index: which pose, counting from 0 as in the part's animation file.
//
// Returns: the weight, from 0 to 1.
func (i Interactable) PoseWeight(index int) float64 { return callR[float64](i, "getPoseWeight", index) }

// [client] Sets how strongly one of the part's poses is applied, such as how far a lever is
// pulled.
//
// Parameters:
//   - index: which pose, counting from 0 as in the part's animation file.
//   - weight: the weight, from 0 to 1.
func (i Interactable) SetPoseWeight(index int, weight float64) {
	call(i, "setPoseWeight", index, weight)
}

// [client] Whether the part's model has an animation.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: true if it exists.
func (i Interactable) HasAnim(name string) bool { return callR[bool](i, "hasAnim", name) }

// [client] How long one of the part's animations is.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: the length, in seconds.
func (i Interactable) AnimDuration(name string) float64 {
	return callR[float64](i, "getAnimDuration", name)
}

// [client] Whether one of the part's animations repeats.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: true if it loops.
func (i Interactable) IsAnimLooping(name string) bool { return callR[bool](i, "isAnimLooping", name) }

// Where a bone of the part's model is, relative to the part.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position.
func (i Interactable) LocalBonePosition(bone string) Vec3 {
	return callR[Vec3](i, "getLocalBonePosition", bone)
}

// Where a bone of the part's model is in the world.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position.
func (i Interactable) WorldBonePosition(bone string) Vec3 {
	return callR[Vec3](i, "getWorldBonePosition", bone)
}

// A joint that connects two bodies and lets them move against each other (Lua's Joint): a bearing
// that turns, a piston that extends, a suspension and so on.
type Joint struct{ atl.Object }

// The joint's id, unique while it exists.
//
// Returns: the id.
func (j Joint) ID() int { return callR[int](j, "getId") }

// What kind of joint it is.
//
// Returns: the type, such as "bearing" or "piston".
func (j Joint) Type() string { return callR[string](j, "getType") }

// The shape the joint is placed on.
//
// Returns: the shape.
func (j Joint) ShapeA() Shape { return callR[Shape](j, "getShapeA") }

// The shape attached to the joint's other side.
//
// Returns: the shape, or an empty one if nothing is attached.
func (j Joint) ShapeB() Shape { return callR[Shape](j, "getShapeB") }

// Which item the joint is.
//
// Returns: the item's uuid.
func (j Joint) Uuid() Uuid { return callR[Uuid](j, "getShapeUuid") }

// Where the joint is in the world.
//
// Returns: the position.
func (j Joint) WorldPosition() Vec3 { return callR[Vec3](j, "getWorldPosition") }

// How the joint is rotated in the world.
//
// Returns: the rotation.
func (j Joint) WorldRotation() Quat { return callR[Quat](j, "getWorldRotation") }

// Where the joint is on its body.
//
// Returns: the position.
func (j Joint) LocalPosition() Vec3 { return callR[Vec3](j, "getLocalPosition") }

// How the joint is rotated relative to its body.
//
// Returns: the rotation.
func (j Joint) LocalRotation() Quat { return callR[Quat](j, "getLocalRotation") }

// The joint's local x axis, in the world.
//
// Returns: a unit vector.
func (j Joint) XAxis() Vec3 { return callR[Vec3](j, "getXAxis") }

// The joint's local y axis, in the world.
//
// Returns: a unit vector.
func (j Joint) YAxis() Vec3 { return callR[Vec3](j, "getYAxis") }

// The joint's local z axis, in the world.
//
// Returns: a unit vector.
func (j Joint) ZAxis() Vec3 { return callR[Vec3](j, "getZAxis") }

// The joint's size.
//
// Returns: its size along x, y and z, in blocks.
func (j Joint) BoundingBox() Vec3 { return callR[Vec3](j, "getBoundingBox") }

// The joint's paint color.
//
// Returns: the color.
func (j Joint) Color() Color { return callR[Color](j, "getColor") }

// [server] Paints the joint.
//
// Parameters:
//   - c: the new color.
func (j Joint) SetColor(c Color) { call(j, "setColor", c) }

// Which faces of the joint other things can be built onto.
//
// Returns: the sticky faces.
func (j Joint) Sticky() Sticky { return toSticky(callAll(j, "getSticky")) }

// The shapes of the multi-shape item the joint belongs to.
//
// Returns: the shapes.
func (j Joint) MultiShapeShapes() []Shape { return callList[Shape](j, "getMultiShapeShapes") }

// The joints of the multi-shape item the joint belongs to.
//
// Returns: the joints.
func (j Joint) MultiShapeJoints() []Joint { return callList[Joint](j, "getMultiShapeJoints") }

// For a bearing: how far it has turned.
//
// Returns: the angle, in radians.
func (j Joint) Angle() float64 { return callR[float64](j, "getAngle") }

// For a bearing: how fast it turns.
//
// Returns: the speed, in radians per second.
func (j Joint) AngularVelocity() float64 { return callR[float64](j, "getAngularVelocity") }

// How fast the joint turns, as a vector along its axis.
//
// Returns: the angular velocity.
func (j Joint) AngularVelocityVector() Vec3 { return callR[Vec3](j, "getAngularVelocityVector") }

// How hard the joint's motor pushed during the last tick.
//
// Returns: the impulse.
func (j Joint) AppliedImpulse() float64 { return callR[float64](j, "getAppliedImpulse") }

// For a bearing: whether it turns freely.
//
// Returns: true if it turns freely.
func (j Joint) BearingEnabled() bool { return callR[bool](j, "getBearingEnabled") }

// For a piston: how far it's extended.
//
// Returns: the length, in blocks.
func (j Joint) Length() float64 { return callR[float64](j, "getLength") }

// Whether the joint is reversed, turning or extending the other way.
//
// Returns: true if reversed.
func (j Joint) IsReversed() bool { return callR[bool](j, "isReversed") }

// [server] Adds a block on the joint's far side.
//
// Parameters:
//   - uuid: the block's uuid.
//   - size: the block's size, in blocks.
//   - localPosition: where its corner goes, relative to the joint.
//   - forceCreate: true to place it even if it overlaps something.
func (j Joint) CreateBlock(uuid Uuid, size, localPosition Vec3, forceCreate bool) {
	call(j, "createBlock", uuid, size, localPosition, forceCreate)
}

// [server] Adds a part on the joint's far side.
//
// Parameters:
//   - uuid: the part's uuid.
//   - localPosition: where it goes, relative to the joint.
//   - zAxis: the direction the part's z axis points.
//   - xAxis: the direction the part's x axis points.
//   - forceCreate: true to place it even if it overlaps something.
func (j Joint) CreatePart(uuid Uuid, localPosition, zAxis, xAxis Vec3, forceCreate bool) {
	call(j, "createPart", uuid, localPosition, zAxis, xAxis, forceCreate)
}

// For a bearing: turns it at a steady speed.
//
// Parameters:
//   - velocity: the speed, in radians per second.
//   - maxImpulse: the most force the motor may use.
func (j Joint) SetMotorVelocity(velocity, maxImpulse float64) {
	call(j, "setMotorVelocity", velocity, maxImpulse)
}

// For a bearing: turns it to an angle and holds it there.
//
// Parameters:
//   - angle: the angle, in radians.
//   - velocity: how fast to turn, in radians per second.
//   - maxImpulse: the most force the motor may use.
func (j Joint) SetTargetAngle(angle, velocity, maxImpulse float64) {
	call(j, "setTargetAngle", angle, velocity, maxImpulse)
}

// [server] For a piston: extends or retracts it to a length.
//
// Parameters:
//   - length: the length, in blocks.
//   - velocity: how fast to move.
//   - maxImpulse: the most force it may use.
func (j Joint) SetTargetLength(length, velocity, maxImpulse float64) {
	call(j, "setTargetLength", length, velocity, maxImpulse)
}

// A character in the world (Lua's Character): a player's body, or a creature such as a farmbot.
type Character struct{ atl.Object }

// The character's id, unique while it exists.
//
// Returns: the id.
func (c Character) ID() int { return callR[int](c, "getId") }

// The player controlling the character.
//
// Returns: the player, or an empty one for a creature.
func (c Character) Player() Player { return callR[Player](c, "getPlayer") }

// Whether a player controls the character.
//
// Returns: true for a player's character.
func (c Character) IsPlayer() bool { return callR[bool](c, "isPlayer") }

// The world the character is in.
//
// Returns: the world.
func (c Character) World() World { return callR[World](c, "getWorld") }

// Where the character is.
//
// Returns: the position.
func (c Character) WorldPosition() Vec3 { return callR[Vec3](c, "getWorldPosition") }

// [server] Teleports the character.
//
// Parameters:
//   - p: the new position.
func (c Character) SetWorldPosition(p Vec3) { call(c, "setWorldPosition", p) }

// How fast the character is moving.
//
// Returns: the velocity, in meters per second.
func (c Character) Velocity() Vec3 { return callR[Vec3](c, "getVelocity") }

// The direction the character is looking.
//
// Returns: a unit vector.
func (c Character) Direction() Vec3 { return callR[Vec3](c, "getDirection") }

// The character's mass.
//
// Returns: the mass, in kilograms.
func (c Character) Mass() float64 { return callR[float64](c, "getMass") }

// How tall the character is.
//
// Returns: the height, in meters.
func (c Character) Height() float64 { return callR[float64](c, "getHeight") }

// How wide the character is.
//
// Returns: the radius, in meters.
func (c Character) Radius() float64 { return callR[float64](c, "getRadius") }

// The character's color.
//
// Returns: the color.
func (c Character) Color() Color { return callR[Color](c, "getColor") }

// [server] Paints the character.
//
// Parameters:
//   - col: the new color.
func (c Character) SetColor(col Color) { call(c, "setColor", col) }

// Whether the character stands on something.
//
// Returns: true when on the ground.
func (c Character) IsOnGround() bool { return callR[bool](c, "isOnGround") }

// Whether the character is crouching.
//
// Returns: true while crouching.
func (c Character) IsCrouching() bool { return callR[bool](c, "isCrouching") }

// Whether the character is sprinting.
//
// Returns: true while sprinting.
func (c Character) IsSprinting() bool { return callR[bool](c, "isSprinting") }

// Whether the character is swimming.
//
// Returns: true while swimming.
func (c Character) IsSwimming() bool { return callR[bool](c, "isSwimming") }

// Whether the character sits in a seat.
//
// Returns: true while seated.
func (c Character) IsSeated() bool { return callR[bool](c, "isSeated") }

// Whether the character is knocked over, ragdolling.
//
// Returns: true while tumbling.
func (c Character) IsTumbling() bool { return callR[bool](c, "isTumbling") }

// Whether the character is downed and needs reviving.
//
// Returns: true while downed.
func (c Character) IsDowned() bool { return callR[bool](c, "isDowned") }

// [server] Knocks the character over, or lets it get up.
//
// Parameters:
//   - v: true to knock it over.
func (c Character) SetTumbling(v bool) { call(c, "setTumbling", v) }

// [server] Downs the character, or revives it.
//
// Parameters:
//   - v: true to down it.
func (c Character) SetDowned(v bool) { call(c, "setDowned", v) }

// Scales how fast the character moves.
//
// Parameters:
//   - f: the scale; 1 is normal speed.
func (c Character) SetMovementSpeedFraction(f float64) { call(c, "setMovementSpeedFraction", f) }

// Shows a name above the character's head.
//
// Parameters:
//   - name: the text to show above the head.
//   - color: the name's color. Pass nil for the default.
func (c Character) SetNameTag(name string, color *Color) { call(c, "setNameTag", name, color) }

// Pushes the character.
//
// Parameters:
//   - impulse: the push's direction and strength.
func (c Character) ApplyImpulse(impulse Vec3) {
	atl.Cached("sm.physics.applyImpulse").Invoke(c, impulse)
}

// Which kind of character it is.
//
// Returns: the character type's uuid.
func (c Character) CharacterType() Uuid { return callR[Uuid](c, "getCharacterType") }

// The AI unit controlling the character.
//
// Returns: the unit, or an empty one for a player's character.
func (c Character) Unit() Unit { return callR[Unit](c, "getUnit") }

// The direction the character looks, smoothed for drawing.
//
// Returns: a unit vector.
func (c Character) SmoothViewDirection() Vec3 { return callR[Vec3](c, "getSmoothViewDirection") }

// Which way the ground under the character faces.
//
// Returns: the surface's normal.
func (c Character) SurfaceNormal() Vec3 { return callR[Vec3](c, "getSurfaceNormal") }

// Whether the character has its default color.
//
// Returns: true if it hasn't been painted.
func (c Character) IsDefaultColor() bool { return callR[bool](c, "isDefaultColor") }

// Whether the character is moving.
//
// Returns: true while moving.
func (c Character) IsMoving() bool { return callR[bool](c, "isMoving") }

// Whether the character is aiming, such as down a gun's sights.
//
// Returns: true while aiming.
func (c Character) IsAiming() bool { return callR[bool](c, "isAiming") }

// Whether the character is climbing.
//
// Returns: true while climbing.
func (c Character) IsClimbing() bool { return callR[bool](c, "isClimbing") }

// Whether the character is climbing a ladder.
//
// Returns: true while on a ladder.
func (c Character) IsLadderClimbing() bool { return callR[bool](c, "isLadderClimbing") }

// Whether the character is diving under water.
//
// Returns: true while diving.
func (c Character) IsDiving() bool { return callR[bool](c, "isDiving") }

// Whether the character is flying.
//
// Returns: true while flying.
func (c Character) IsFlying() bool { return callR[bool](c, "isFlying") }

// Whether the character is hovering.
//
// Returns: true while hovering.
func (c Character) IsHovering() bool { return callR[bool](c, "isHovering") }

// Whether this kind of character can swim.
//
// Returns: true if it can swim.
func (c Character) CanSwim() bool { return callR[bool](c, "getCanSwim") }

// [server] Makes the character swim or stop swimming.
//
// Parameters:
//   - v: true to swim.
func (c Character) SetSwimming(v bool) { call(c, "setSwimming", v) }

// [server] Makes the character dive or stop diving.
//
// Parameters:
//   - v: true to dive.
func (c Character) SetDiving(v bool) { call(c, "setDiving", v) }

// [server] Makes the character climb or stop climbing.
//
// Parameters:
//   - v: true to climb.
func (c Character) SetClimbing(v bool) { call(c, "setClimbing", v) }

// [server] Makes the character fly or stop flying.
//
// Parameters:
//   - v: true to fly.
func (c Character) SetFlying(v bool) { call(c, "setFlying", v) }

// [server] Makes the character hover or stop hovering.
//
// Parameters:
//   - v: true to hover.
func (c Character) SetHovering(v bool) { call(c, "setHovering", v) }

// [server] Whether the character can't be pushed.
//
// Returns: true if it can't be pushed.
func (c Character) Immovable() bool { return callR[bool](c, "getImmovable") }

// [server] Stops the character from being pushed, or allows it again.
//
// Parameters:
//   - v: true to make it immovable.
func (c Character) SetImmovable(v bool) { call(c, "setImmovable", v) }

// How fast the character walks.
//
// Returns: the speed, in meters per second.
func (c Character) MoveSpeed() float64 { return callR[float64](c, "getMoveSpeed") }

// How fast the character sprints.
//
// Returns: the speed, in meters per second.
func (c Character) SprintSpeed() float64 { return callR[float64](c, "getSprintSpeed") }

// How fast the character is moving right now.
//
// Returns: the speed, in meters per second.
func (c Character) CurrentMovementSpeed() float64 {
	return callR[float64](c, "getCurrentMovementSpeed")
}

// The scale SetMovementSpeedFraction() set.
//
// Returns: the scale; 1 is normal speed.
func (c Character) MovementSpeedFraction() float64 {
	return callR[float64](c, "getMovementSpeedFraction")
}

// How high the character jumps, as a scale.
//
// Returns: the scale; 1 is normal.
func (c Character) JumpSpeedFraction() float64 { return callR[float64](c, "getJumpSpeedFraction") }

// Scales how high the character jumps.
//
// Parameters:
//   - f: the scale; 1 is normal.
func (c Character) SetJumpSpeedFraction(f float64) { call(c, "setJumpSpeedFraction", f) }

// How far away AI units can hear the character moving.
//
// Returns: the distance, in meters.
func (c Character) MovementNoiseRadius() float64 {
	return callR[float64](c, "getCurrentMovementNoiseRadius")
}

// Sets the sounds and effects the character makes when it moves, such as footsteps.
//
// Parameters:
//   - effectSetPath: the effect set file's path.
func (c Character) SetMovementEffects(effectSetPath string) {
	call(c, "setMovementEffects", effectSetPath)
}

// The part the character is locked to, such as the seat it sits in.
//
// Returns: the interactable, or an empty one.
func (c Character) LockingInteractable() Interactable {
	return callR[Interactable](c, "getLockingInteractable")
}

// Locks the character to a part, such as seating it.
//
// Parameters:
//   - i: the interactable, or an empty one to unlock.
//
// Returns: true if it worked.
func (c Character) SetLockingInteractable(i Interactable) bool {
	return callR[bool](c, "setLockingInteractable", i)
}

// The harvestable the character is locked to.
//
// Returns: the harvestable, or an empty one.
func (c Character) LockingHarvestable() Harvestable {
	return callR[Harvestable](c, "getLockingHarvestable")
}

// Locks the character to a harvestable.
//
// Parameters:
//   - h: the harvestable, or an empty one to unlock.
//
// Returns: true if it worked.
func (c Character) SetLockingHarvestable(h Harvestable) bool {
	return callR[bool](c, "setLockingHarvestable", h)
}

// While tumbling: where the ragdoll body is.
//
// Returns: the position.
func (c Character) TumblingWorldPosition() Vec3 { return callR[Vec3](c, "getTumblingWorldPosition") }

// While tumbling: how the ragdoll body is rotated.
//
// Returns: the rotation.
func (c Character) TumblingWorldRotation() Quat { return callR[Quat](c, "getTumblingWorldRotation") }

// While tumbling: how fast the ragdoll body moves.
//
// Returns: the velocity.
func (c Character) TumblingLinearVelocity() Vec3 {
	return callR[Vec3](c, "getTumblingLinearVelocity")
}

// While tumbling: how fast the ragdoll body spins.
//
// Returns: the angular velocity.
func (c Character) TumblingAngularVelocity() Vec3 {
	return callR[Vec3](c, "getTumblingAngularVelocity")
}

// While tumbling: the size of the ragdoll body.
//
// Returns: its size along x, y and z.
func (c Character) TumblingExtent() Vec3 { return callR[Vec3](c, "getTumblingExtent") }

// Pushes the character's ragdoll body while it's tumbling.
//
// Parameters:
//   - impulse: the push's direction and strength.
//   - offset: where on the body to push. Pass nil for its center.
func (c Character) ApplyTumblingImpulse(impulse Vec3, offset *Vec3) {
	call(c, "applyTumblingImpulse", impulse, offset)
}

// Whether the character plays animations while tumbling.
//
// Parameters:
//   - allow: true to allow them.
func (c Character) SetAllowTumbleAnimations(allow bool) { call(c, "setAllowTumbleAnimations", allow) }

// [server] Data the character shares with other server scripts.
//
// Returns: the data table.
func (c Character) PublicData() atl.Value { return callR[atl.Value](c, "getPublicData") }

// [server] Sets the data the character shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (c Character) SetPublicData(t atl.Value) { call(c, "setPublicData", t) }

// [client] Data the character shares with other client scripts.
//
// Returns: the data table.
func (c Character) ClientPublicData() atl.Value { return callR[atl.Value](c, "getClientPublicData") }

// [client] Sets the data the character shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (c Character) SetClientPublicData(t atl.Value) { call(c, "setClientPublicData", t) }

// Where a bone of the character's third person model is.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position, in world space.
func (c Character) TpBonePosition(bone string) Vec3 { return callR[Vec3](c, "getTpBonePos", bone) }

// How a bone of the character's third person model is rotated.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the rotation.
func (c Character) TpBoneRotation(bone string) Quat { return callR[Quat](c, "getTpBoneRot", bone) }

// The animations playing on the character.
//
// Returns: each animation's name and blend weight.
func (c Character) ActiveAnimations() []ActiveAnimation {
	t := callR[atl.Value](c, "getActiveAnimations")
	if !t.Is(atl.TypeTable) {
		return nil
	}
	n := t.Len()
	out := make([]ActiveAnimation, 0, n)
	for i := 1; i <= n; i++ {
		e := t.Index(i)
		out = append(out, ActiveAnimation{atl.FieldAs[string](e, "name"), e.Number("weight")})
	}
	return out
}

// Facts about one of the character's animations.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: its name, duration and looping flag.
func (c Character) AnimationInfo(name string) AnimationInfo {
	return callR[AnimationInfo](c, "getAnimationInfo", name)
}

// Shows a frame of one of the character's animations. Call it every frame to play it.
//
// Parameters:
//   - name: the animation's name.
//   - time: how far into it, in seconds.
//   - weight: how strongly it's blended in, from 0 to 1. Pass nil for full strength.
//   - additive: true to add it on top of other animations instead of blending.
func (c Character) UpdateAnimation(name string, time float64, weight *float64, additive bool) {
	call(c, "updateAnimation", name, time, weight, additive)
}

// Whether an override animation is playing.
//
// Returns: true while one plays.
func (c Character) HasActiveOverrideAnimation() bool {
	return callR[bool](c, "hasActiveOverrideAnimation")
}

// Sets how strongly the walking animations show on the lower and upper body.
//
// Parameters:
//   - lower: the lower body's weight, from 0 to 1.
//   - upper: the upper body's weight, from 0 to 1.
func (c Character) SetMovementWeights(lower, upper float64) {
	call(c, "setMovementWeights", lower, upper)
}

// Runs a function when an animation reaches a point.
//
// Parameters:
//   - name: the animation's name.
//   - time: the point, in seconds.
//   - fn: called when it's reached.
func (c Character) OnAnimation(name string, time float64, fn func()) {
	call(c, "bindAnimationCallback", name, time, bindVoid(fn))
}

// Removes every function OnAnimation() added.
func (c Character) RemoveAnimationCallbacks() { call(c, "removeAnimationCallbacks") }

// Whether the character's model has loaded.
//
// Returns: true once it's loaded.
func (c Character) HasGraphics() bool { return callR[bool](c, "hasGraphics") }

// Whether the character is drawn.
//
// Returns: true if visible.
func (c Character) IsVisible() bool { return callR[bool](c, "isVisible") }

// Shows or hides the character.
//
// Parameters:
//   - visible: true to show it.
func (c Character) SetVisible(visible bool) { call(c, "setVisible", visible) }

// Adds a model to the character, such as a held item.
//
// Parameters:
//   - rend: the renderable's path.
func (c Character) AddRenderable(rend string) { call(c, "addRenderable", rend) }

// Removes a model AddRenderable() added.
//
// Parameters:
//   - rend: the renderable's path.
func (c Character) RemoveRenderable(rend string) { call(c, "removeRenderable", rend) }

// Replaces all of the character's models.
//
// Parameters:
//   - rends: the renderable paths.
func (c Character) OverrideRenderables(rends []string) { call(c, "overrideRenderableList", rends) }

// How brightly the character's glowing areas glow.
//
// Returns: the multiplier.
func (c Character) GlowMultiplier() float64 { return callR[float64](c, "getGlowMultiplier") }

// Sets how brightly the character's glowing areas glow.
//
// Parameters:
//   - v: the multiplier; 0 is off, 1 is full.
func (c Character) SetGlowMultiplier(v float64) { call(c, "setGlowMultiplier", v) }

// Sets which way is up for the character, for walking on walls or in odd gravity.
//
// Parameters:
//   - up: the up direction.
func (c Character) SetUpDirection(up Vec3) { call(c, "setUpDirection", up) }

// A player in the game (Lua's Player). The player stays the same while their Character can change,
// for example when they respawn.
type Player struct{ atl.Object }

// The player's id, unique in this game session.
//
// Returns: the id.
func (p Player) ID() int { return callR[int](p, "getId") }

// The player's name, as shown to others.
//
// Returns: the name.
func (p Player) Name() string { return callR[string](p, "getName") }

// The player's current character.
//
// Returns: the character, or an empty one while they have none, such as while respawning.
func (p Player) Character() Character { return callR[Character](p, "getCharacter") }

// The player's inventory.
//
// Returns: the inventory container.
func (p Player) Inventory() Container { return callR[Container](p, "getInventory") }

// The player's hotbar.
//
// Returns: the hotbar container.
func (p Player) Hotbar() Container { return callR[Container](p, "getHotbar") }

// Whether the player's character uses the male body.
//
// Returns: true for the male body.
func (p Player) IsMale() bool { return callR[bool](p, "isMale") }

// Whether the player's character uses the female body.
//
// Returns: true for the female body.
func (p Player) IsFemale() bool { return callR[bool](p, "isFemale") }

// [server] Data the player's script shares with other server scripts.
//
// Returns: the data table.
func (p Player) PublicData() atl.Value { return callR[atl.Value](p, "getPublicData") }

// [server] Sets the data the player's script shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (p Player) SetPublicData(t atl.Value) { call(p, "setPublicData", t) }

// [client] Data the player's script shares with other client scripts.
//
// Returns: the data table.
func (p Player) ClientPublicData() atl.Value { return callR[atl.Value](p, "getClientPublicData") }

// [client] Sets the data the player's script shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (p Player) SetClientPublicData(t atl.Value) { call(p, "setClientPublicData", t) }

// Whether the player is still in the game.
//
// Returns: false once they've left.
func (p Player) IsActive() bool { return callR[bool](p, "isActive") }

// The tool the player is holding.
//
// Returns: the tool's uuid.
func (p Player) CurrentToolUuid() Uuid { return callR[Uuid](p, "getCurrentToolUuid") }

// [server] The clothing item in one of the player's outfit slots.
//
// Parameters:
//   - index: the outfit slot.
//
// Returns: the item's uuid.
func (p Player) CustomizationUuid(index int) Uuid {
	return callR[Uuid](p, "getCustomizationUuid", index)
}

// [server] Gives the player a character to control, for example after spawning one with
// characters.Create().
//
// Parameters:
//   - c: the character to control; usually one made with characters.Create().
func (p Player) SetCharacter(c Character) { call(p, "setCharacter", c) }

// [server] Sends an event to the player's character script's client_onEvent.
//
// Parameters:
//   - event: the event's name.
func (p Player) SendCharacterEvent(event string) { call(p, "sendCharacterEvent", event) }

// The container holding what the player carries in their hands.
//
// Returns: the carry container.
func (p Player) Carry() Container { return callR[Container](p, "getCarry") }

// [server] The paint color of what the player carries.
//
// Returns: the color.
func (p Player) CarryColor() Color { return callR[Color](p, "getCarryColor") }

// [server] The data kept with what the player carries.
//
// Returns: the data.
func (p Player) CarryData() atl.Value { return callR[atl.Value](p, "getCarryData") }

// [server] Sets the data kept with what the player carries.
//
// Parameters:
//   - t: any Lua value describing what the player carries.
func (p Player) SetCarryData(t atl.Value) { call(p, "setCarryData", t) }

// [server] Places the player's lift, carrying a creation.
//
// Parameters:
//   - creation: the creation's bodies.
//   - position: where the lift goes.
//   - level: the lift's height.
//   - rotation: the lift's rotation step, from 0 to 3.
func (p Player) PlaceLift(creation []Body, position Vec3, level, rotation int) {
	call(p, "placeLift", atl.List(creation), position, level, rotation)
}

// [server] Removes the player's lift.
func (p Player) RemoveLift() { call(p, "removeLift") }

// A stack of items: which item (`Uuid`) and how many (`Quantity`).
type Item struct {
	Uuid     Uuid
	Quantity int
}

// Whether the stack holds nothing.
//
// Returns: true for an empty stack.
func (i Item) Empty() bool { return i.Quantity <= 0 || i.Uuid.IsNil() }

// Reads an item table ({uuid, quantity}). Called for you when the game returns one.
//
// Parameters:
//   - t: the Lua item table; nil gives an empty Item.
func (i *Item) FromLua(t atl.Value) {
	if t.IsNil() {
		*i = Item{}
		return
	}
	*i = Item{atl.FieldAs[Uuid](t, "uuid"), int(t.Number("quantity"))}
}

// Splits items into the uuid and quantity lists the engine takes.
func splitItems(items []Item) (atl.Value, atl.Value) {
	uuids, quantities := atl.Table(), atl.Table()
	for i, item := range items {
		uuids.SetIndex(i+1, item.Uuid)
		quantities.SetIndex(i+1, item.Quantity)
	}
	return uuids, quantities
}

// A set of item slots (Lua's Container): an inventory, a chest, a hotbar. Changes on the server go
// inside container.Transaction().
type Container struct{ atl.Object }

// How many slots the container has.
//
// Returns: the slot count.
func (c Container) Size() int { return callR[int](c, "getSize") }

// What's in one slot.
//
// Parameters:
//   - slot: the slot, starting at 0.
//
// Returns: the item and quantity.
func (c Container) Item(slot int) Item { return callR[Item](c, "getItem", slot) }

// Whether every slot is empty.
//
// Returns: true when empty.
func (c Container) IsEmpty() bool { return callR[bool](c, "isEmpty") }

// Whether every slot is in use.
//
// Returns: true when full.
func (c Container) IsFull() bool { return callR[bool](c, "isFull") }

// Whether some items would fit.
//
// Parameters:
//   - item: the item's uuid.
//   - quantity: how many.
//
// Returns: true if they fit.
func (c Container) CanCollect(item Uuid, quantity int) bool {
	return callR[bool](c, "canCollect", item, quantity)
}

// Whether the container holds enough of an item to take some out.
//
// Parameters:
//   - item: the item's uuid.
//   - quantity: how many.
//
// Returns: true if there are enough.
func (c Container) CanSpend(item Uuid, quantity int) bool {
	return callR[bool](c, "canSpend", item, quantity)
}

// Whether several kinds of item would all fit at once.
//
// Parameters:
//   - items: the items and quantities.
//
// Returns: true if they all fit.
func (c Container) CanCollectAll(items []Item) bool {
	uuids, quantities := splitItems(items)
	return callR[bool](c, "canCollectAll", uuids, quantities)
}

// How many of an item the container holds, across all slots.
//
// Parameters:
//   - item: the item's uuid.
//
// Returns: the total quantity.
func (c Container) Count(item Uuid) int {
	return atl.CallAs[int](atl.Cached("sm.container.totalQuantity"), c, item)
}

// The most items one slot can hold.
//
// Returns: the stack size.
func (c Container) MaxStackSize() int { return callR[int](c, "getMaxStackSize") }

// Each kind of item in the container, once.
//
// Returns: the item uuids.
func (c Container) UniqueItems() []Uuid {
	return atl.AsSlice[Uuid](atl.Cached("sm.container.uniqueItemUuids").Call(c))
}

// The item in each slot, in slot order.
//
// Returns: one uuid per slot; nil uuids for empty slots.
func (c Container) ItemUuids() []Uuid {
	return atl.AsSlice[Uuid](atl.Cached("sm.container.itemUuid").Call(c))
}

// How many items each slot holds, in slot order.
//
// Returns: one quantity per slot.
func (c Container) Quantities() []int {
	return atl.AsSlice[int](atl.Cached("sm.container.quantity").Call(c))
}

// The item in the first slot that isn't empty.
//
// Returns: the item and quantity, or an empty stack.
func (c Container) FirstItem() Item {
	return atl.CallAs[Item](atl.Cached("sm.container.getFirstItem"), c)
}

// A number that goes up every time the container changes, for noticing changes.
//
// Returns: the revision.
func (c Container) Revision() int { return callR[int](c, "getRevision") }

// [server] Whether the container changed after a tick. Compare with game.CurrentTick().
//
// Parameters:
//   - tick: the tick to compare with.
//
// Returns: true if it changed since then.
func (c Container) HasChanged(tick int) bool { return callR[bool](c, "hasChanged", tick) }

// [server] Whether items can be put in.
//
// Returns: true if allowed.
func (c Container) AllowCollect() bool { return callR[bool](c, "getAllowCollect") }

// [server] Whether items can be taken out.
//
// Returns: true if allowed.
func (c Container) AllowSpend() bool { return callR[bool](c, "getAllowSpend") }

// [server] Moves everything in the container into a player's hands.
//
// Parameters:
//   - player: the player whose hands the items go into.
//   - color: the paint color of what they carry.
func (c Container) MoveAllToCarry(player Player, color Color) {
	atl.Cached("sm.container.moveAllToCarryContainer").Invoke(c, player, color)
}

// [server] Puts items in. Call it inside container.Transaction().
//
// Parameters:
//   - item: the item's uuid.
//   - quantity: how many.
//   - mustCollectAll: true to put in nothing unless all of them fit.
//
// Returns: how many were put in.
func (c Container) Collect(item Uuid, quantity int, mustCollectAll bool) int {
	return callR[int](c, "collect", item, quantity, mustCollectAll)
}

// [server] Takes items out. Call it inside container.Transaction().
//
// Parameters:
//   - item: the item's uuid.
//   - quantity: how many.
//   - mustSpendAll: true to take nothing unless there are enough.
//
// Returns: how many were taken.
func (c Container) Spend(item Uuid, quantity int, mustSpendAll bool) int {
	return atl.CallAs[int](atl.Cached("sm.container.spend"), c, item, quantity, mustSpendAll)
}

// [server] Puts items into one slot. Call it inside container.Transaction().
//
// Parameters:
//   - slot: the slot, counting from 0.
//   - item: the item's uuid.
//   - quantity: how many.
//   - mustCollectAll: true to put in nothing unless all of them fit.
//
// Returns: how many were put in.
func (c Container) CollectToSlot(slot int, item Uuid, quantity int, mustCollectAll bool) int {
	return atl.CallAs[int](atl.Cached("sm.container.collectToSlot"), c, slot, item, quantity, mustCollectAll)
}

// [server] Takes items out of one slot. Call it inside container.Transaction().
//
// Parameters:
//   - slot: the slot, counting from 0.
//   - item: the item's uuid.
//   - quantity: how many.
//   - mustSpendAll: true to take nothing unless there are enough.
//
// Returns: how many were taken.
func (c Container) SpendFromSlot(slot int, item Uuid, quantity int, mustSpendAll bool) int {
	return atl.CallAs[int](atl.Cached("sm.container.spendFromSlot"), c, slot, item, quantity, mustSpendAll)
}

// [server] Swaps a slot with a slot of another container. Call it inside container.Transaction().
//
// Parameters:
//   - other: the other container.
//   - fromSlot: the slot in this container.
//   - toSlot: the slot in the other container.
//
// Returns: true if the swap happened.
func (c Container) Swap(other Container, fromSlot, toSlot int) bool {
	return atl.CallAs[bool](atl.Cached("sm.container.swap"), c, other, fromSlot, toSlot)
}

// [server] Moves everything to another container. Call it inside container.Transaction().
//
// Parameters:
//   - other: the container to move to.
func (c Container) MoveAllTo(other Container) { atl.Cached("sm.container.moveAll").Invoke(c, other) }

// [server] Sets one slot directly, outside a transaction.
//
// Parameters:
//   - slot: the slot, counting from 0.
//   - item: the item's uuid.
//   - quantity: how many.
//
// Returns: true if it worked.
func (c Container) SetItem(slot int, item Uuid, quantity int) bool {
	return callR[bool](c, "setItem", slot, item, quantity)
}

// [server] Empties every slot.
func (c Container) Clear() { call(c, "clear") }

// [server] Changes how many slots the container has.
//
// Parameters:
//   - size: the new slot count.
//   - stackSize: the new most items per slot. Pass nil to keep it.
func (c Container) Resize(size int, stackSize *int) { call(c, "resize", size, stackSize) }

// [server] Allows or forbids putting items in.
//
// Parameters:
//   - allow: true to allow it.
func (c Container) SetAllowCollect(allow bool) { call(c, "setAllowCollect", allow) }

// [server] Allows or forbids taking items out.
//
// Parameters:
//   - allow: true to allow it.
func (c Container) SetAllowSpend(allow bool) { call(c, "setAllowSpend", allow) }

// [server] Only lets some items be put in.
//
// Parameters:
//   - allowed: the items allowed; empty to allow anything.
func (c Container) SetFilters(allowed []Uuid) { call(c, "setFilters", atl.List(allowed)) }

// [server] Runs a function after every transaction that changed this container.
//
// Parameters:
//   - fn: called after each change.
func (c Container) OnTransaction(fn func()) { call(c, "bindOnTransaction", bindVoid(fn)) }

// A world: its terrain, its cells and everything in them (Lua's World). A game can have several,
// each run by its own WorldClass script.
type World struct{ atl.Object }

// The world's id.
//
// Returns: the id.
func (w World) ID() int { return callR[int](w, "getId") }

// Whether the world is indoors, such as a building interior with no sky.
//
// Returns: true for an indoor world.
func (w World) IsIndoor() bool { return callR[bool](w, "isIndoor") }

// [server] Destroys the world.
func (w World) Destroy() { call(w, "destroy") }

// The range of cell coordinates a world covers, from minX to maxX and minY to maxY.
type CellBounds struct {
	MinX, MaxX, MinY, MaxY int
}

// Which cells the world covers.
//
// Returns: the lowest and highest cell coordinates.
func (w World) CellBounds() CellBounds {
	r := callAll(w, "getCellBounds")
	return CellBounds{At[int](r, 0), At[int](r, 1), At[int](r, 2), At[int](r, 3)}
}

// Whether a cell is inside the world.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//
// Returns: true if it's inside.
func (w World) IsCellInBounds(x, y int) bool { return callR[bool](w, "isCellInBounds", x, y) }

// [server] Whether a cell is loaded on the server.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//
// Returns: true if loaded.
func (w World) IsCellLoadedServer(x, y int) bool { return callR[bool](w, "isCellLoadedServer", x, y) }

// [client] Whether a cell is loaded on this client.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//
// Returns: true if loaded.
func (w World) IsCellLoadedClient(x, y int) bool { return callR[bool](w, "isCellLoadedClient", x, y) }

// Binds a cell-loaded callback, or returns nil when none is given.
func cellCallback(fn func(x, y int)) *string {
	if fn == nil {
		return nil
	}
	name := BindCallback(func(a atl.Value) { fn(atl.As[int](a.Index(2)), atl.As[int](a.Index(3))) })
	return &name
}

// [server] Loads a cell, for example before spawning a player there.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - player: keeps the cell loaded until this player steps into it. Pass Player{} for none.
//   - onLoaded: called with the cell's coordinates once it's ready.
func (w World) LoadCell(x, y int, player Player, onLoaded func(x, y int)) {
	call(w, "loadCell", x, y, player, cellCallback(onLoaded))
}

// Loads a cell and keeps it loaded until the handle is released.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - onLoaded: called with the cell's coordinates once it's ready.
//
// Returns: the handle; Release() it to let the cell unload.
func (w World) LoadCellWithHandle(x, y int, onLoaded func(x, y int)) LoadCellHandle {
	return callR[LoadCellHandle](w, "loadCellWithHandle", x, y, cellCallback(onLoaded))
}

// [server] Loads a cell's navigation mesh for pathfinding and keeps it loaded until the handle is
// released.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - onLoaded: called with the cell's coordinates once it's ready.
//
// Returns: the handle.
func (w World) LoadNavMeshWithHandle(x, y int, onLoaded func(x, y int)) LoadCellHandle {
	return callR[LoadCellHandle](w, "loadNavMeshWithHandle", x, y, cellCallback(onLoaded))
}

// Reloads a cell.
//
// Parameters:
//   - x: the cell's x coordinate.
//   - y: the cell's y coordinate.
//   - onDone: called with the cell's coordinates, and false if the cell wasn't loaded.
func (w World) ReloadCell(x, y int, onDone func(x, y int, reloaded bool)) {
	var name *string
	if onDone != nil {
		n := BindCallback(func(a atl.Value) {
			onDone(atl.As[int](a.Index(2)), atl.As[int](a.Index(3)), a.Index(4).ToNumber() == 1)
		})
		name = &n
	}
	call(w, "reloadCell", x, y, name)
}

// Sets the data the terrain script's Create() receives.
//
// Parameters:
//   - data: any Lua value; the terrain script's Create() receives it as its data.
func (w World) SetTerrainScriptData(data atl.Value) { call(w, "setTerrainScriptData", data) }

// Which zone a position is in.
//
// Parameters:
//   - position: a point in world space, in meters.
//
// Returns: the zone's id, or nil if none.
func (w World) ZoneID(position Vec3) atl.Value { return callR[atl.Value](w, "getZoneId", position) }

// [server] Overrides the color of every light in the world.
//
// Parameters:
//   - c: the color every light uses instead of its own.
func (w World) SetLightColorOverride(c Color) { call(w, "setLightColorOverride", c) }

// [server] Gives every light in the world back its own color.
func (w World) ClearLightColorOverride() { call(w, "clearLightColorOverride") }

// A voxel terrain material and how dense it is, plus where it was found for the dominantMaterial
// functions.
type VoxelMaterial struct {
	Material int
	Density  int
	Position Vec3
}

// Reads a voxel material from the results.
func toVoxelMaterial(r []atl.Value) VoxelMaterial {
	return VoxelMaterial{At[int](r, 0), At[int](r, 1), At[Vec3](r, 2)}
}

// The most common voxel material in a sphere.
//
// Parameters:
//   - position: the sphere's center.
//   - radius: the sphere's radius, in meters.
//
// Returns: the material, its density and a position where it is.
func (w World) DominantMaterialInSphere(position Vec3, radius float64) VoxelMaterial {
	return toVoxelMaterial(callAll(w, "getDominantMaterialInSphere", position, radius))
}

// The most common voxel material in a capsule.
//
// Parameters:
//   - position: the capsule's center.
//   - radius: the capsule's radius, in meters.
//   - height: the capsule's height, in meters.
//
// Returns: the material, its density and a position where it is.
func (w World) DominantMaterialInCapsule(position Vec3, radius, height float64) VoxelMaterial {
	return toVoxelMaterial(callAll(w, "getDominantMaterialInCapsule", position, radius, height))
}

// The voxel material at a point.
//
// Parameters:
//   - worldPosition: a point in world space, in meters.
//
// Returns: the material and its density.
func (w World) VoxelMaterialAt(worldPosition Vec3) VoxelMaterial {
	return toVoxelMaterial(callAll(w, "getVoxelMaterialFromWorldPosition", worldPosition))
}

// How dense voxel terrain is at a point, and which way the density increases (`Gradient`).
type WeightedDensity struct {
	Density  float64
	Gradient Vec3
}

// How dense voxel terrain is at a point, smoothed between voxels.
//
// Parameters:
//   - point: a point in world space, in meters.
//
// Returns: the density and its gradient.
func (w World) WeightedVoxelDensityAt(point Vec3) WeightedDensity {
	r := callAll(w, "getWeightedVoxelDensityInWorldPoint", point)
	return WeightedDensity{At[float64](r, 0), At[Vec3](r, 1)}
}

// Whether a point is free of voxel terrain, seen from another point.
//
// Parameters:
//   - referencePosition: the point to look from.
//   - testPosition: the point to check.
//
// Returns: true if it's clear.
func (w World) IsVoxelTerrainPointClear(referencePosition, testPosition Vec3) bool {
	return callR[bool](w, "isVoxelTerrainPointClear", referencePosition, testPosition)
}

// [server] Adds voxel terrain in a sphere.
//
// Parameters:
//   - position: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - material: the material to add.
//   - player: the player doing it, if any.
func (w World) SphereVoxelDensityAddition(position Vec3, radius float64, material int, player Player) {
	call(w, "sphereVoxelDensityAddition", position, radius, material, player)
}

// Binds a voxel callback, or returns nil when none is given.
func voxelCallback(fn func(data atl.Value)) *string {
	if fn == nil {
		return nil
	}
	name := BindCallback(func(a atl.Value) { fn(a.Index(1)) })
	return &name
}

// [server] Digs out voxel terrain in a sphere.
//
// Parameters:
//   - position: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - filter: which materials may be removed, from sm.world.voxelFilter. Pass nil for all.
//   - strength: how strongly to dig. Pass nil for the default.
//   - onDone: called with what was removed: the densities and their average positions.
func (w World) SphereVoxelDensitySubtraction(position Vec3, radius float64, filter *int, strength *float64,
	onDone func(data atl.Value)) {
	call(w, "sphereVoxelDensitySubtraction", position, radius, filter, strength, voxelCallback(onDone))
}

// [server] Adds voxel terrain out from a surface.
//
// Parameters:
//   - position: where to add it.
//   - surfaceNormal: the direction the surface faces.
//   - maxDistance: how far out to add it, in meters.
//   - targetDensity: the density to fill up to.
//   - material: the material to add.
//   - filter: which materials may be changed. Pass nil for all.
//   - player: the player doing it, if any.
func (w World) VoxelDensityAddition(position, surfaceNormal Vec3, maxDistance float64, targetDensity, material int,
	filter *int, player Player) {
	call(w, "voxelDensityAddition", position, surfaceNormal, maxDistance, targetDensity, material, filter, player)
}

// [server] Digs out voxel terrain along a line.
//
// Parameters:
//   - position: where the line starts.
//   - direction: the line's direction and length.
//   - radius: how far around the line to dig, in meters.
//   - targetDensity: the density to dig down to.
//   - filter: which materials may be removed. Pass nil for all.
//   - destructionEffect: true to play the digging effect.
//   - onDone: called with what was removed.
func (w World) VoxelDensitySubtraction(position, direction Vec3, radius float64, targetDensity int, filter *int,
	destructionEffect bool, onDone func(data atl.Value)) {
	call(w, "voxelDensitySubtraction", position, direction, radius, targetDensity, filter, destructionEffect,
		voxelCallback(onDone))
}

// [server] Digs out voxel terrain along a line, with a different target density per material.
//
// Parameters:
//   - position: where the line starts.
//   - direction: the line's direction and length.
//   - radius: how far around the line to dig, in meters.
//   - targetDensities: the density to dig down to, per material.
//   - filter: which materials may be removed. Pass nil for all.
//   - destructionEffect: true to play the digging effect.
//   - onDone: called with what was removed.
func (w World) VoxelDensitySubtractionPerMaterial(position, direction Vec3, radius float64, targetDensities []int,
	filter *int, destructionEffect bool, onDone func(data atl.Value)) {
	call(w, "voxelDensitySubtraction", position, direction, radius, atl.List(targetDensities), filter,
		destructionEffect, voxelCallback(onDone))
}

// [server] Sets what loot mining drops in this world (see WorldClass.ServerOnMining()).
//
// Parameters:
//   - config: the mining config table.
func (w World) SetMiningConfig(config atl.Value) { call(w, "setMiningConfig", config) }

// Something placed by the world rather than built by players (Lua's Harvestable): trees, rocks,
// plants, and kinematics, which are harvestables a script can move.
type Harvestable struct{ atl.Object }

// The harvestable's id, unique while it exists.
//
// Returns: the id.
func (h Harvestable) ID() int { return callR[int](h, "getId") }

// Which kind of harvestable it is.
//
// Returns: its uuid.
func (h Harvestable) Uuid() Uuid { return callR[Uuid](h, "getUuid") }

// The harvestable's name, from its definition.
//
// Returns: the name.
func (h Harvestable) Name() string { return callR[string](h, "getName") }

// The harvestable's type, from its definition.
//
// Returns: the type.
func (h Harvestable) Type() string { return callR[string](h, "getType") }

// Where the harvestable is.
//
// Returns: the position.
func (h Harvestable) Position() Vec3 { return callR[Vec3](h, "getPosition") }

// How the harvestable is rotated.
//
// Returns: the rotation.
func (h Harvestable) Rotation() Quat { return callR[Quat](h, "getRotation") }

// How the harvestable is scaled.
//
// Returns: the scale along x, y and z.
func (h Harvestable) Scale() Vec3 { return callR[Vec3](h, "getScale") }

// The harvestable's color.
//
// Returns: the color.
func (h Harvestable) Color() Color { return callR[Color](h, "getColor") }

// Paints the harvestable.
//
// Parameters:
//   - c: the new color.
func (h Harvestable) SetColor(c Color) { call(h, "setColor", c) }

// [server] Destroys the harvestable.
func (h Harvestable) Destroy() { call(h, "destroy") }

// The world the harvestable is in.
//
// Returns: the world.
func (h Harvestable) World() World { return callR[World](h, "getWorld") }

// Moves a kinematic harvestable.
//
// Parameters:
//   - p: the new position.
func (h Harvestable) SetPosition(p Vec3) { call(h, "setPosition", p) }

// Rotates a kinematic harvestable.
//
// Parameters:
//   - q: the new rotation.
func (h Harvestable) SetRotation(q Quat) { call(h, "setRotation", q) }

// How fast the harvestable is moving.
//
// Returns: the velocity.
func (h Harvestable) Velocity() Vec3 { return callR[Vec3](h, "getVelocity") }

// How fast the harvestable is spinning.
//
// Returns: the angular velocity.
func (h Harvestable) AngularVelocity() Vec3 { return callR[Vec3](h, "getAngularVelocity") }

// The harvestable's mass.
//
// Returns: the mass, in kilograms.
func (h Harvestable) Mass() float64 { return callR[float64](h, "getMass") }

// The harvestable's physics material.
//
// Returns: the material's name.
func (h Harvestable) Material() string { return callR[string](h, "getMaterial") }

// The id of the harvestable's physics material.
//
// Returns: the material id.
func (h Harvestable) MaterialID() int { return callR[int](h, "getMaterialId") }

// The box aligned to the world axes that contains the harvestable.
//
// Returns: the box's minimum and maximum corners.
func (h Harvestable) Aabb() Aabb { return toAabb(callAll(h, "getAabb")) }

// The box the harvestable covers, in its own coordinates.
//
// Returns: the box's minimum and maximum corners.
func (h Harvestable) LocalAabb() Aabb { return toAabb(callAll(h, "getLocalAabb")) }

// Converts a point in the world to the harvestable's coordinates.
//
// Parameters:
//   - worldPoint: the point, in world space.
//
// Returns: the point, relative to the harvestable.
func (h Harvestable) TransformPoint(worldPoint Vec3) Vec3 {
	return callR[Vec3](h, "transformPoint", worldPoint)
}

// Converts a point in the harvestable's coordinates to the world.
//
// Parameters:
//   - localPoint: the point, relative to the harvestable.
//
// Returns: the point, in world space.
func (h Harvestable) TransformLocalPoint(localPoint Vec3) Vec3 {
	return callR[Vec3](h, "transformLocalPoint", localPoint)
}

// Converts a direction in the world to the harvestable's coordinates.
//
// Parameters:
//   - worldDir: the direction, in world space.
//
// Returns: the direction, relative to the harvestable.
func (h Harvestable) TransformDirection(worldDir Vec3) Vec3 {
	return callR[Vec3](h, "transformDirection", worldDir)
}

// Whether the harvestable is a kinematic, one a script can move.
//
// Returns: true for a kinematic.
func (h Harvestable) IsKinematic() bool { return callR[bool](h, "isKinematic") }

// Whether a kinematic was placed by its cell, rather than created by a script.
//
// Returns: true if the cell placed it.
func (h Harvestable) IsCellKinematic() bool { return callR[bool](h, "isCellKinematic") }

// A number that identifies a kinematic across reloads, for finding it again with
// harvestables.ByInitialHash().
//
// Returns: the hash.
func (h Harvestable) InitialHash() float64 { return callR[float64](h, "getInitialHash") }

// The script data from the harvestable's definition.
//
// Returns: the data table.
func (h Harvestable) Data() atl.Value { return callR[atl.Value](h, "getData") }

// [server] Sets the params of a harvestable created from a script.
//
// Parameters:
//   - data: any Lua value; the harvestable's script reads it as its params.
func (h Harvestable) SetParams(data atl.Value) { call(h, "setParams", data) }

// [server] Data the harvestable shares with other server scripts.
//
// Returns: the data table.
func (h Harvestable) PublicData() atl.Value { return callR[atl.Value](h, "getPublicData") }

// [server] Sets the data the harvestable shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (h Harvestable) SetPublicData(t atl.Value) { call(h, "setPublicData", t) }

// [client] Data the harvestable shares with other client scripts.
//
// Returns: the data table.
func (h Harvestable) ClientPublicData() atl.Value { return callR[atl.Value](h, "getClientPublicData") }

// [client] Sets the data the harvestable shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (h Harvestable) SetClientPublicData(t atl.Value) { call(h, "setClientPublicData", t) }

// Whether the harvestable has a seat.
//
// Returns: true if it has one.
func (h Harvestable) HasSeat() bool { return callR[bool](h, "hasSeat") }

// The character sitting in the harvestable's seat.
//
// Returns: the character, or an empty one.
func (h Harvestable) SeatCharacter() Character { return callR[Character](h, "getSeatCharacter") }

// Seats a character in the harvestable's seat.
//
// Parameters:
//   - c: the character, or an empty one to empty the seat.
func (h Harvestable) SetSeatCharacter(c Character) { call(h, "setSeatCharacter", c) }

// [client] Makes the harvestable shake, for visual effect only, such as a tree being hit.
//
// Parameters:
//   - shake: how strongly it shakes.
func (h Harvestable) ApplyShakeImpulse(shake float64) { call(h, "applyShakeImpulse", shake) }

// [client] Which frame of its animated texture the harvestable shows.
//
// Returns: the frame.
func (h Harvestable) UvFrameIndex() int { return callR[int](h, "getUvFrameIndex") }

// [client] Shows another frame of the harvestable's animated texture.
//
// Parameters:
//   - index: the frame to show, counting from 0 in the texture's frame strip.
func (h Harvestable) SetUvFrameIndex(index int) { call(h, "setUvFrameIndex", index) }

// [client] How strongly one of the harvestable's poses is applied.
//
// Parameters:
//   - index: which pose, counting from 0 as in the harvestable's animation file.
//
// Returns: the weight, from 0 to 1.
func (h Harvestable) PoseWeight(index int) float64 { return callR[float64](h, "getPoseWeight", index) }

// [client] Sets how strongly one of the harvestable's poses is applied, such as how grown a crop
// looks.
//
// Parameters:
//   - index: which pose, counting from 0 as in the harvestable's animation file.
//   - weight: the weight, from 0 to 1.
func (h Harvestable) SetPoseWeight(index int, weight float64) {
	call(h, "setPoseWeight", index, weight)
}

// [client] Shows or hides part of the harvestable's model.
//
// Parameters:
//   - name: the sub-mesh's name.
//   - visible: true to show it.
func (h Harvestable) SetSubMeshVisible(name string, visible bool) {
	call(h, "setSubMeshVisible", name, visible)
}

// [client] Shows or hides the harvestable's whole model.
//
// Parameters:
//   - visible: true to show it.
func (h Harvestable) SetAllSubMeshVisible(visible bool) { call(h, "setAllSubMeshVisible", visible) }

// The most bytes one network send may carry (method name, data and the game's framing):
// a string payload costs its length + the method name's length + 14. Typed messages
// split themselves up; raw sends over it raise a Lua error, so check those against it.
const NetworkPacketLimit = sys.NetworkPacketLimit

// A script's link between its server and client sides (`self.network`): call methods on the other
// side, and keep data synced to clients.
type Network struct{ atl.Object }

// [client] Calls a method on the server side. The method receives the data and the sending player.
//
// Parameters:
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (n Network) SendToServer(method string, data any) { call(n, "sendToServer", method, data) }

// [server] Calls a method on every client.
//
// Parameters:
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (n Network) SendToClients(method string, data any) { call(n, "sendToClients", method, data) }

// [server] Calls a method on one player's client.
//
// Parameters:
//   - player: the player whose client receives the call.
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (n Network) SendToClient(player Player, method string, data any) {
	call(n, "sendToClient", player, method, data)
}

// [server] Sends data to every client's client_onClientDataUpdate, including players who join
// later.
//
// Parameters:
//   - data: the value to send: any Lua value, such as a table, number or string.
//   - channel: the channel, 1 or 2; each keeps its latest value.
func (n Network) SetClientData(data any, channel int) { call(n, "setClientData", data, channel) }

// A visual or sound effect (Lua's Effect), such as sparks, smoke or an engine sound. Create one
// with the atl/sm/effect functions, then Start() it.
type Effect struct{ atl.Object }

// Starts playing the effect.
func (e Effect) Start() { call(e, "start") }

// Stops the effect, letting it fade out.
func (e Effect) Stop() { call(e, "stop") }

// Stops the effect at once.
func (e Effect) StopImmediate() { call(e, "stopImmediate") }

// Destroys the effect.
func (e Effect) Destroy() { call(e, "destroy") }

// Whether the effect is playing.
//
// Returns: true while it plays.
func (e Effect) IsPlaying() bool { return callR[bool](e, "isPlaying") }

// Whether the effect has finished.
//
// Returns: true once it's done.
func (e Effect) IsDone() bool { return callR[bool](e, "isDone") }

// Moves the effect.
//
// Parameters:
//   - p: the new position.
func (e Effect) SetPosition(p Vec3) { call(e, "setPosition", p) }

// Rotates the effect.
//
// Parameters:
//   - q: the new rotation.
func (e Effect) SetRotation(q Quat) { call(e, "setRotation", q) }

// Sets how fast the effect moves, for sounds that should sound like they're moving.
//
// Parameters:
//   - v: its velocity, in meters per second.
func (e Effect) SetVelocity(v Vec3) { call(e, "setVelocity", v) }

// Scales the effect.
//
// Parameters:
//   - s: the scale along x, y and z.
func (e Effect) SetScale(s Vec3) { call(e, "setScale", s) }

// Moves the effect relative to the object it's attached to.
//
// Parameters:
//   - p: the offset from the host, in the host's local space.
func (e Effect) SetOffsetPosition(p Vec3) { call(e, "setOffsetPosition", p) }

// Rotates the effect relative to the object it's attached to.
//
// Parameters:
//   - q: the rotation offset.
func (e Effect) SetOffsetRotation(q Quat) { call(e, "setOffsetRotation", q) }

// Sets one of the effect's parameters, such as an engine sound's "rpm".
//
// Parameters:
//   - name: the parameter's name.
//   - value: the new value.
func (e Effect) SetParameter(name string, value any) { call(e, "setParameter", name, value) }

// Whether the effect starts again by itself when it finishes.
//
// Parameters:
//   - on: true to repeat it.
func (e Effect) SetAutoPlay(on bool) { call(e, "setAutoPlay", on) }

// The effect's id.
//
// Returns: the id.
func (e Effect) ID() int { return callR[int](e, "getId") }

// [client] Where the effect is in the world.
//
// Returns: the position.
func (e Effect) WorldPosition() Vec3 { return callR[Vec3](e, "getWorldPosition") }

// Plays the effect only when the camera is near enough.
//
// Parameters:
//   - startDistance: it starts when the camera comes within this distance, in meters.
//   - stopDistance: it stops when the camera goes beyond this distance, in meters.
func (e Effect) SetStartStopDistance(startDistance, stopDistance float64) {
	call(e, "setStartStopDistance", startDistance, stopDistance)
}

// [client] Attaches the effect to an object so it follows it.
//
// Parameters:
//   - host: a Shape, Interactable, Character or Harvestable.
//   - bone: a bone of the host to follow. Pass "" to follow the host itself.
func (e Effect) SetHost(host atl.Wrapper, bone string) {
	if bone == "" {
		call(e, "setHost", host)
	} else {
		call(e, "setHost", host, bone)
	}
}

// [client] Whether the effect is attached to an object.
//
// Returns: true if attached.
func (e Effect) HasHost() bool { return callR[bool](e, "hasHost") }

// [client] Detaches the effect from its object.
func (e Effect) Detach() { call(e, "detach") }

// [client] Whether the effect keeps playing when its object is destroyed, instead of being
// destroyed with it.
//
// Parameters:
//   - detach: true to keep it playing.
func (e Effect) SetDetachOnHostDestroy(detach bool) { call(e, "setDetachOnHostDestroy", detach) }

// [client] Makes an attached effect ignore one axis of its object's rotation.
//
// Parameters:
//   - axis: the axis, from sm.effect.axis.
func (e Effect) SetHostAxisIgnore(axis int) { call(e, "setHostAxisIgnore", axis) }

// [client] Sets which world the effect plays in.
//
// Parameters:
//   - w: the world to play it in.
func (e Effect) SetWorld(w World) { call(e, "setWorld", w) }

// [client] Plays the effect in every world, for sounds that should be heard everywhere.
func (e Effect) SetWorldAny() { call(e, "setWorldAny") }

// [client] Plays the effect only at some times of day.
//
// Parameters:
//   - enabled: true to use the time window.
//   - startTime: when it starts, as a fraction of the day from 0 to 1.
//   - endTime: when it stops, as a fraction of the day from 0 to 1.
//   - inverse: true to play outside the window instead.
func (e Effect) SetTimeOfDay(enabled bool, startTime, endTime float64, inverse bool) {
	call(e, "setTimeOfDay", enabled, startTime, endTime, inverse)
}

// [client] For held sounds: whether the sound is playing its ending.
//
// Returns: true while it's ending.
func (e Effect) IsBreakSustaining() bool { return callR[bool](e, "isBreakSustaining") }

// [client] For held sounds: lets the sound play its ending before it stops.
func (e Effect) StopBreakSustain() { call(e, "stopBreakSustain") }

// The camera a camera effect controls: whether it's active, whether it blends in and out, and its
// position, rotation and field of view.
type CameraData struct {
	Active, HasBlendIn, HasBlendOut bool
	Position                        Vec3
	Rotation                        Quat
	Fov                             float64
}

// [client] Whether the effect controls the camera right now.
//
// Returns: true while it does.
func (e Effect) HasActiveCamera() bool { return callR[bool](e, "hasActiveCamera") }

// [client] Reads the camera the effect controls.
//
// Returns: the camera's state.
func (e Effect) CameraData() CameraData {
	t := callR[atl.Value](e, "getCameraData")
	if t.IsNil() {
		return CameraData{}
	}
	return CameraData{atl.FieldAs[bool](t, "active"), atl.FieldAs[bool](t, "hasBlendIn"),
		atl.FieldAs[bool](t, "hasBlendOut"), atl.FieldAs[Vec3](t, "cameraPosition"),
		atl.FieldAs[Quat](t, "cameraRotation"), t.Number("cameraFov")}
}

// [client] Makes the effect's events call a client script.
//
// Parameters:
//   - params: a value passed to each call. Pass nil for none.
//   - reference: the script table that receives the events. Pass nil for the running script.
func (e Effect) BindEventClientCallback(params, reference atl.Value) {
	call(e, "bindEventClientCallback", params, reference)
}

// Makes the effect's events call a server script.
//
// Parameters:
//   - params: a value passed to each call. Pass nil for none.
//   - reference: the script table that receives the events. Pass nil for the running script.
func (e Effect) BindEventServerCallback(params, reference atl.Value) {
	call(e, "bindEventServerCallback", params, reference)
}

// Removes the client event callback.
func (e Effect) ClearClientEventCallback() { call(e, "clearClientEventCallback") }

// Removes the server event callback.
func (e Effect) ClearServerEventCallback() { call(e, "clearServerEventCallback") }

// A tool a player holds (Lua's Tool), as a ToolClass script sees it: who holds it, how it's drawn
// and animated, and its crosshair.
type Tool struct{ atl.Object }

// The tool's id.
//
// Returns: the id.
func (t Tool) ID() int { return callR[int](t, "getId") }

// Which tool it is.
//
// Returns: the tool's uuid.
func (t Tool) Uuid() Uuid { return callR[Uuid](t, "getUuid") }

// The player holding the tool.
//
// Returns: the player.
func (t Tool) Owner() Player { return callR[Player](t, "getOwner") }

// Whether this client's player owns the tool.
//
// Returns: true on the owner's client.
func (t Tool) IsLocal() bool { return callR[bool](t, "isLocal") }

// Whether the tool is in the player's hands.
//
// Returns: true while equipped.
func (t Tool) IsEquipped() bool { return callR[bool](t, "isEquipped") }

// Whether the owner sees in first person.
//
// Returns: true in first person.
func (t Tool) IsInFirstPersonView() bool { return callR[bool](t, "isInFirstPersonView") }

// Whether the owner is crouching.
//
// Returns: true while crouching.
func (t Tool) IsCrouching() bool { return callR[bool](t, "isCrouching") }

// Whether the owner is sprinting.
//
// Returns: true while sprinting.
func (t Tool) IsSprinting() bool { return callR[bool](t, "isSprinting") }

// Whether the owner is on the ground.
//
// Returns: true when on the ground.
func (t Tool) IsOnGround() bool { return callR[bool](t, "isOnGround") }

// Where the tool is.
//
// Returns: the position.
func (t Tool) Position() Vec3 { return callR[Vec3](t, "getPosition") }

// The direction the tool aims.
//
// Returns: a unit vector.
func (t Tool) Direction() Vec3 { return callR[Vec3](t, "getDirection") }

// The direction the tool aims, smoothed for drawing.
//
// Returns: a unit vector.
func (t Tool) SmoothDirection() Vec3 { return callR[Vec3](t, "getSmoothDirection") }

// How fast the owner is moving.
//
// Returns: the velocity.
func (t Tool) MovementVelocity() Vec3 { return callR[Vec3](t, "getMovementVelocity") }

// The scale on the owner's movement speed.
//
// Returns: the scale; 1 is normal.
func (t Tool) MovementSpeedFraction() float64 { return callR[float64](t, "getMovementSpeedFraction") }

// [client] Sets the tool's first person models.
//
// Parameters:
//   - rends: the .rend file paths.
func (t Tool) SetFpRenderables(rends []string) { call(t, "setFpRenderables", rends) }

// [client] Sets the tool's third person models.
//
// Parameters:
//   - rends: the .rend file paths.
func (t Tool) SetTpRenderables(rends []string) { call(t, "setTpRenderables", rends) }

// [client] Colors the first person models.
//
// Parameters:
//   - c: the color.
func (t Tool) SetFpColor(c Color) { call(t, "setFpColor", c) }

// [client] Colors the third person models.
//
// Parameters:
//   - c: the color.
func (t Tool) SetTpColor(c Color) { call(t, "setTpColor", c) }

// [client] Shows a frame of a third person animation. Call it every frame to play it.
//
// Parameters:
//   - name: the animation's name.
//   - time: how far into it, in seconds.
//   - weight: how strongly it's blended in, from 0 to 1. Pass nil for full strength.
func (t Tool) UpdateAnimation(name string, time float64, weight *float64) {
	call(t, "updateAnimation", name, time, weight)
}

// [client] Shows a frame of a first person animation. Call it every frame to play it.
//
// Parameters:
//   - name: the animation's name.
//   - time: how far into it, in seconds.
//   - weight: how strongly it's blended in, from 0 to 1. Pass nil for full strength.
//   - looping: true if the animation repeats.
func (t Tool) UpdateFpAnimation(name string, time float64, weight *float64, looping bool) {
	call(t, "updateFpAnimation", name, time, weight, looping)
}

// [client] Replaces one of the owner's movement animations with one of the tool's.
//
// Parameters:
//   - movement: the movement, such as "idle" or "sprint".
//   - animation: the tool's animation to use.
func (t Tool) SetMovementAnimation(movement, animation string) {
	call(t, "setMovementAnimation", movement, animation)
}

// [client] Slows the owner down while the tool is held, as with heavy tools.
//
// Parameters:
//   - slowDown: true to slow them down.
func (t Tool) SetMovementSlowDown(slowDown bool) { call(t, "setMovementSlowDown", slowDown) }

// [client] Stops the owner from sprinting while the tool is held.
//
// Parameters:
//   - block: true to stop sprinting.
func (t Tool) SetBlockSprint(block bool) { call(t, "setBlockSprint", block) }

// [client] Sets how visible the crosshair is.
//
// Parameters:
//   - alpha: the opacity, from 0 to 1.
func (t Tool) SetCrossHairAlpha(alpha float64) { call(t, "setCrossHairAlpha", alpha) }

// [client] Sets the crosshair's color.
//
// Parameters:
//   - c: the color.
func (t Tool) SetCrossHairColor(c Color) { call(t, "setCrossHairColor", c) }

// [client] Sets the crosshair's shape.
//
// Parameters:
//   - typ: the crosshair type.
func (t Tool) SetCrossHairType(typ int) { call(t, "setCrossHairType", typ) }

// [client] Sets how spread out the crosshair is, to show a gun's accuracy.
//
// Parameters:
//   - dispersion: the spread, from 0 to 1.
func (t Tool) SetDispersionFraction(dispersion float64) { call(t, "setDispersionFraction", dispersion) }

// [client] Blends the third person camera toward the tool's own view, such as aiming over the
// shoulder.
//
// Parameters:
//   - distance: the camera's distance.
//   - fov: the field of view, in degrees.
//   - offset: the camera's offset.
//   - weight: how far to blend, from 0 to 1.
func (t Tool) UpdateCamera(distance, fov float64, offset Vec3, weight float64) {
	call(t, "updateCamera", distance, fov, offset, weight)
}

// [client] Where a bone of the first person model is.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position.
func (t Tool) FpBonePosition(bone string) Vec3 { return callR[Vec3](t, "getFpBonePos", bone) }

// [client] Where a bone of the third person model is.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position.
func (t Tool) TpBonePosition(bone string) Vec3 { return callR[Vec3](t, "getTpBonePos", bone) }

// [client] The direction a bone of the first person model points.
//
// Parameters:
//   - bone: the bone's name.
//   - worldSpace: true for world space, false for the model's own space.
//
// Returns: the direction.
func (t Tool) FpBoneDirection(bone string, worldSpace bool) Vec3 {
	return callR[Vec3](t, "getFpBoneDir", bone, worldSpace)
}

// [client] How a bone of the first person model is rotated.
//
// Parameters:
//   - bone: the bone's name.
//   - worldSpace: true for world space, false for the model's own space.
//
// Returns: the rotation.
func (t Tool) FpBoneRotation(bone string, worldSpace bool) Quat {
	return callR[Quat](t, "getFpBoneRot", bone, worldSpace)
}

// [client] The direction a bone of the third person model points, in world space.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the direction.
func (t Tool) TpBoneDirection(bone string) Vec3 { return callR[Vec3](t, "getTpBoneDir", bone) }

// [client] How a bone of the third person model is rotated, in world space.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the rotation.
func (t Tool) TpBoneRotation(bone string) Quat { return callR[Quat](t, "getTpBoneRot", bone) }

// [client] Rotates a bone of the animation skeleton.
//
// Parameters:
//   - bone: the bone's name.
//   - rotation: the rotation, as angles around x, y and z.
//   - weight: how strongly to apply it, from 0 to 1. Pass nil for full strength.
func (t Tool) UpdateJoint(bone string, rotation Vec3, weight *float64) {
	call(t, "updateJoint", bone, rotation, weight)
}

// [client] Facts about a third person animation.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: its name, duration and looping flag.
func (t Tool) AnimationInfo(name string) AnimationInfo {
	return callR[AnimationInfo](t, "getAnimationInfo", name)
}

// [client] Facts about a first person animation.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: its name, duration and looping flag.
func (t Tool) FpAnimationInfo(name string) AnimationInfo {
	return callR[AnimationInfo](t, "getFpAnimationInfo", name)
}

// [client] Moves the movement animation set with SetMovementAnimation() forward.
//
// Parameters:
//   - time: how far into it, in seconds.
//   - weight: how strongly it's blended in. Pass nil for full strength.
func (t Tool) UpdateMovementAnimation(time float64, weight *float64) {
	call(t, "updateMovementAnimation", time, weight)
}

// [client] Which way the owner moves, relative to where they look.
//
// Returns: the direction.
func (t Tool) RelativeMoveDirection() Vec3 { return callR[Vec3](t, "getRelativeMoveDirection") }

// [client] Blends the first person camera toward the tool's own view, such as aiming down sights.
//
// Parameters:
//   - fov: the field of view, in degrees.
//   - offset: the camera's offset.
//   - weight: how far to blend, from 0 to 1.
//   - bobbing: how much the view bobs while walking.
func (t Tool) UpdateFpCamera(fov float64, offset Vec3, weight, bobbing float64) {
	call(t, "updateFpCamera", fov, offset, weight, bobbing)
}

// How far the third person and first person cameras are blended toward the tool's views.
type CameraWeights struct {
	ThirdPerson, FirstPerson float64
}

// [client] How far the cameras are blended toward the tool's views (UpdateCamera(),
// UpdateFpCamera()).
//
// Returns: the third and first person weights.
func (t Tool) CameraWeights() CameraWeights {
	r := callAll(t, "getCameraWeights")
	return CameraWeights{At[float64](r, 0), At[float64](r, 1)}
}

// Keeps a cell loaded for as long as it's held. Returned by World.LoadCellWithHandle().
type LoadCellHandle struct{ atl.Object }

// [server] Lets the cell unload again.
//
// Returns: true if the handle was still holding the cell.
func (h LoadCellHandle) Release() bool { return callR[bool](h, "release") }

// A lift that holds creations up for building (Lua's Lift), a player's own or one nobody owns.
type Lift struct{ atl.Object }

// The lift's id.
//
// Returns: the id.
func (l Lift) ID() int { return callR[int](l, "getId") }

// How high the lift is raised.
//
// Returns: the level.
func (l Lift) Level() int { return callR[int](l, "getLevel") }

// Where the lift is.
//
// Returns: the position.
func (l Lift) WorldPosition() Vec3 { return callR[Vec3](l, "getWorldPosition") }

// Whether the lift carries a creation.
//
// Returns: true if it carries something.
func (l Lift) HasBodies() bool { return callR[bool](l, "hasBodies") }

// [server] Removes the lift.
func (l Lift) Destroy() { call(l, "destroy") }

// A portal with two openings, A and B, that moves characters and creations between them, within a
// world or between worlds (Lua's Portal). Server only.
type Portal struct{ atl.Object }

// The portal's id.
//
// Returns: the id.
func (p Portal) ID() int { return callR[int](p, "getId") }

// [server] Whether opening A has been placed.
//
// Returns: true if it's placed.
func (p Portal) HasOpeningA() bool { return callR[bool](p, "hasOpeningA") }

// [server] Whether opening B has been placed.
//
// Returns: true if it's placed.
func (p Portal) HasOpeningB() bool { return callR[bool](p, "hasOpeningB") }

// [server] Places opening A.
//
// Parameters:
//   - position: where it goes.
//   - rotation: how it's rotated.
//   - world: the world it's in. Pass World{} for the current world.
func (p Portal) SetOpeningA(position Vec3, rotation Quat, world World) {
	call(p, "setOpeningA", position, rotation, world)
}

// [server] Places opening B.
//
// Parameters:
//   - position: where it goes.
//   - rotation: how it's rotated.
//   - world: the world it's in. Pass World{} for the current world.
func (p Portal) SetOpeningB(position Vec3, rotation Quat, world World) {
	call(p, "setOpeningB", position, rotation, world)
}

// [server] Where opening A is.
//
// Returns: the position.
func (p Portal) PositionA() Vec3 { return callR[Vec3](p, "getPositionA") }

// [server] Where opening B is.
//
// Returns: the position.
func (p Portal) PositionB() Vec3 { return callR[Vec3](p, "getPositionB") }

// [server] How opening A is rotated.
//
// Returns: the rotation.
func (p Portal) RotationA() Quat { return callR[Quat](p, "getRotationA") }

// [server] How opening B is rotated.
//
// Returns: the rotation.
func (p Portal) RotationB() Quat { return callR[Quat](p, "getRotationB") }

// [server] The world opening A is in.
//
// Returns: the world.
func (p Portal) WorldA() World { return callR[World](p, "getWorldA") }

// [server] The world opening B is in.
//
// Returns: the world.
func (p Portal) WorldB() World { return callR[World](p, "getWorldB") }

// [server] The characters and bodies in opening A.
//
// Returns: what's in it.
func (p Portal) ContentsA() []Target { return callList[Target](p, "getContentsA") }

// [server] The characters and bodies in opening B.
//
// Returns: what's in it.
func (p Portal) ContentsB() []Target { return callList[Target](p, "getContentsB") }

// [server] Moves what's in opening A to opening B.
//
// Parameters:
//   - filter: which kinds of object to move, from sm.areaTrigger.filter. Pass nil for all.
//
// Returns: true if the transfer happened.
func (p Portal) TransferAToB(filter *int) bool { return callR[bool](p, "transferAToB", filter) }

// [server] Moves what's in opening B to opening A.
//
// Parameters:
//   - filter: which kinds of object to move, from sm.areaTrigger.filter. Pass nil for all.
//
// Returns: true if the transfer happened.
func (p Portal) TransferBToA(filter *int) bool { return callR[bool](p, "transferBToA", filter) }

// [server] Moves opening A's map marker.
//
// Parameters:
//   - offset: the marker's offset from the opening.
func (p Portal) SetAMarkerOffset(offset Vec3) { call(p, "setAMarkerOffset", offset) }

// [server] Moves opening B's map marker.
//
// Parameters:
//   - offset: the marker's offset from the opening.
func (p Portal) SetBMarkerOffset(offset Vec3) { call(p, "setBMarkerOffset", offset) }

// [server] Whether the map shows a marker for the way from A to B.
//
// Parameters:
//   - allowed: true to show it.
func (p Portal) SetAToBMarkerAllowed(allowed bool) { call(p, "setAToBMarkerAllowed", allowed) }

// [server] Whether the map shows a marker for the way from B to A.
//
// Parameters:
//   - allowed: true to show it.
func (p Portal) SetBToAMarkerAllowed(allowed bool) { call(p, "setBToAMarkerAllowed", allowed) }

// Data a script keeps with its object between loads (ScriptClass.Storage()). Server only.
type Storage struct{ atl.Object }

// [server] Reads the saved data.
//
// Returns: the data, or nil if nothing was saved.
func (s Storage) Load() atl.Value { return callR[atl.Value](s, "load") }

// [server] Saves data, to be read again with Load() next time the object loads.
//
// Parameters:
//   - data: the value to save: any Lua value, such as a table, number or string.
func (s Storage) Save(data any) { call(s, "save", data) }

// A value that can be one of several kinds of object, such as a collision's other object or a
// projectile's shooter. Test the kind with TargetIs and convert with TargetAs.
type Target struct{ atl.Object }

// What kind of object it is.
//
// Returns: the type's name, such as "Shape", "Character" or "Player", or "nil".
func (t Target) Kind() string {
	if t.Value().IsNil() {
		return "nil"
	}
	return atl.CallAs[string](atl.Cached("type"), t)
}

// The object types a Target can be tested for, by their Lua type() name.
type Typed interface {
	atl.Wrapper
	luaType() string
}

func (Shape) luaType() string                  { return "Shape" }
func (Body) luaType() string                   { return "Body" }
func (Interactable) luaType() string           { return "Interactable" }
func (Character) luaType() string              { return "Character" }
func (Player) luaType() string                 { return "Player" }
func (Harvestable) luaType() string            { return "Harvestable" }
func (Joint) luaType() string                  { return "Joint" }
func (Tool) luaType() string                   { return "Tool" }
func (Unit) luaType() string                   { return "Unit" }
func (ScriptableObject) luaType() string       { return "ScriptableObject" }
func (ClientScriptableObject) luaType() string { return "ClientScriptableObject" }
func (Lift) luaType() string                   { return "Lift" }
func (Portal) luaType() string                 { return "Portal" }
func (World) luaType() string                  { return "World" }
func (Container) luaType() string              { return "Container" }
func (PathNode) luaType() string               { return "PathNode" }

// Whether a target, such as an object inside a trigger or hit by a raycast, is of type T:
// sm.TargetIs[sm.Character](t).
//
// Parameters:
//   - t: the target.
//
// Returns: true if t is a T.
func TargetIs[T Typed](t Target) bool {
	var zero T
	return t.Kind() == zero.luaType()
}

// The target as a T, after TargetIs has confirmed its type: sm.TargetAs[sm.Character](t).
//
// Parameters:
//   - t: the target.
//
// Returns: the target as a T.
func TargetAs[T any](t Target) T { return atl.As[T](t.Value()) }

// The AI that controls a creature's character (Lua's Unit). A UnitClass script drives it. Most
// calls are server only.
type Unit struct{ atl.Object }

// [server] The unit's id.
//
// Returns: the id.
func (u Unit) ID() int { return callR[int](u, "getId") }

// [server] The character the unit controls.
//
// Returns: the character.
func (u Unit) Character() Character { return callR[Character](u, "getCharacter") }

// [server] The direction the unit faces.
//
// Returns: the direction.
func (u Unit) FacingDirection() Vec3 { return callR[Vec3](u, "getCurrentFacingDirection") }

// [server] The direction the unit moves.
//
// Returns: the direction.
func (u Unit) MovementDirection() Vec3 { return callR[Vec3](u, "getCurrentMovementDirection") }

// [server] Turns the unit to face a direction.
//
// Parameters:
//   - d: the direction to face, in world space.
func (u Unit) SetFacingDirection(d Vec3) { call(u, "setFacingDirection", d) }

// [server] Makes the unit move in a direction.
//
// Parameters:
//   - d: the direction to move in, in world space.
func (u Unit) SetMovementDirection(d Vec3) { call(u, "setMovementDirection", d) }

// [server] Sets how the unit moves.
//
// Parameters:
//   - typ: "stand", "walk", "sprint", "crouch" and so on.
func (u Unit) SetMovementType(typ string) { call(u, "setMovementType", typ) }

// [server] Makes the unit jump.
//
// Parameters:
//   - jump: true to jump.
func (u Unit) SetWantsJump(jump bool) { call(u, "setWantsJump", jump) }

// [server] Makes the unit crouch.
//
// Parameters:
//   - crouch: true to crouch.
func (u Unit) SetWantsCrouch(crouch bool) { call(u, "setWantsCrouch", crouch) }

// [server] Sets up the rays the unit uses to feel for obstacles while moving.
//
// Parameters:
//   - count: how many rays.
//   - maxAngle: how far apart they spread.
//   - startLength: how long they are when standing still.
//   - endLength: how long they are at full speed.
func (u Unit) SetWhiskerData(count int, maxAngle, startLength, endLength float64) {
	call(u, "setWhiskerData", count, maxAngle, startLength, endLength)
}

// [server] Scales how well the unit hears noise.
//
// Parameters:
//   - noiseScale: the scale; 1 is normal.
func (u Unit) SetHearingData(noiseScale float64) { call(u, "setHearingData", noiseScale) }

// [server] Sends an event to the character script's client_onEvent.
//
// Parameters:
//   - event: the event's name.
func (u Unit) SendCharacterEvent(event string) { call(u, "sendCharacterEvent", event) }

// [server] Data the unit shares with other server scripts.
//
// Returns: the data table.
func (u Unit) PublicData() atl.Value { return callR[atl.Value](u, "getPublicData") }

// [server] Sets the data the unit shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (u Unit) SetPublicData(t atl.Value) { call(u, "setPublicData", t) }

// One of the unit's containers.
//
// Parameters:
//   - index: which container.
//
// Returns: the container, or an empty one.
func (u Unit) Container(index int) Container { return callR[Container](u, "getContainer", index) }

// [server] Gives the unit a container.
//
// Parameters:
//   - index: which container slot to fill.
//   - size: how many item slots it has.
//   - stackSize: the most items per slot. Pass nil for each item's own stack size.
//
// Returns: the new container.
func (u Unit) AddContainer(index, size int, stackSize *int) Container {
	return callR[Container](u, "addContainer", index, size, stackSize)
}

// [server] Removes one of the unit's containers.
//
// Parameters:
//   - index: which container.
func (u Unit) RemoveContainer(index int) { call(u, "removeContainer", index) }

// [server] Creates one of the game's built-in AI behaviours, such as walking a path.
//
// Parameters:
//   - name: the behaviour's name.
//
// Returns: the behaviour.
func (u Unit) CreateState(name string) AiState { return callR[AiState](u, "createState", name) }

// [server] Destroys the unit.
func (u Unit) Destroy() { call(u, "destroy") }

// One of the game's built-in AI behaviours, made with Unit.CreateState(). Drive it from
// server_onUnitUpdate and copy what it wants into the unit with the Unit setters. Server only.
type AiState struct{ atl.Object }

// [server] Starts the behaviour.
func (a AiState) Start() { call(a, "start") }

// [server] Stops the behaviour.
func (a AiState) Stop() { call(a, "stop") }

// [server] Moves the behaviour forward; call it from the unit's server_onFixedUpdate.
//
// Parameters:
//   - dt: the time since the last tick, in seconds.
func (a AiState) OnFixedUpdate(dt float64) { call(a, "onFixedUpdate", dt) }

// [server] Moves the behaviour forward; call it from the unit's server_onUnitUpdate.
//
// Parameters:
//   - dt: the time since the last update, in seconds.
func (a AiState) OnUnitUpdate(dt float64) { call(a, "onUnitUpdate", dt) }

// Whether the behaviour has finished, and why.
type AiStateDone struct {
	Done   bool
	Reason string
}

// [server] Whether the behaviour has finished, and why.
//
// Returns: done, and the reason, such as "finished" or "failed".
func (a AiState) IsDone() AiStateDone {
	r := callAll(a, "isDone")
	return AiStateDone{At[bool](r, 0), At[string](r, 1)}
}

// [server] The direction the behaviour wants the unit to face.
//
// Returns: the direction.
func (a AiState) FacingDirection() Vec3 { return callR[Vec3](a, "getFacingDirection") }

// [server] The direction the behaviour wants the unit to move.
//
// Returns: the direction.
func (a AiState) MovementDirection() Vec3 { return callR[Vec3](a, "getMovementDirection") }

// [server] How the behaviour wants the unit to move.
//
// Returns: the movement type, such as "walk".
func (a AiState) MovementType() string { return callR[string](a, "getMovementType") }

// [server] Whether the behaviour wants the unit to jump.
//
// Returns: true to jump.
func (a AiState) WantsJump() bool { return callR[bool](a, "getWantsJump") }

// [server] Whether the behaviour wants the unit to crouch.
//
// Returns: true to crouch.
func (a AiState) WantsCrouch() bool { return callR[bool](a, "getWantsCrouch") }

// A point that units travel between when pathfinding (pathnodes.Create()). Server only.
type PathNode struct{ atl.Object }

// [server] Where the node is.
//
// Returns: the position.
func (p PathNode) Position() Vec3 { return callR[Vec3](p, "getPosition") }

// [server] Links this node to another, so units can travel between them.
//
// Parameters:
//   - to: the other node.
func (p PathNode) Connect(to PathNode) { call(p, "connect", to) }

// [server] Removes the node.
func (p PathNode) Destroy() { call(p, "destroy") }

// A script that runs without a part or character in the world (Lua's ScriptableObject).
type ScriptableObject struct{ atl.Object }

// The object's id.
//
// Returns: the id.
func (s ScriptableObject) ID() int { return callR[int](s, "getId") }

// The world the object is in.
//
// Returns: the world.
func (s ScriptableObject) World() World { return callR[World](s, "getWorld") }

// The values the object was created with.
//
// Returns: the params table.
func (s ScriptableObject) Data() atl.Value { return callR[atl.Value](s, "getData") }

// [server] Data the object shares with other server scripts.
//
// Returns: the data table.
func (s ScriptableObject) PublicData() atl.Value { return callR[atl.Value](s, "getPublicData") }

// [server] Sets the data the object shares with other server scripts.
//
// Parameters:
//   - t: the data table.
func (s ScriptableObject) SetPublicData(t atl.Value) { call(s, "setPublicData", t) }

// [client] Data the object shares with other client scripts.
//
// Returns: the data table.
func (s ScriptableObject) ClientPublicData() atl.Value {
	return callR[atl.Value](s, "getClientPublicData")
}

// [client] Sets the data the object shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (s ScriptableObject) SetClientPublicData(t atl.Value) { call(s, "setClientPublicData", t) }

// [server] Destroys the object.
func (s ScriptableObject) Destroy() { call(s, "destroy") }

// A scriptable object that exists on one client only (clientscriptableobjects.Create()). Client
// only.
type ClientScriptableObject struct{ atl.Object }

// The object's id.
//
// Returns: the id.
func (s ClientScriptableObject) ID() int { return callR[int](s, "getId") }

// The world the object is in.
//
// Returns: the world.
func (s ClientScriptableObject) World() World { return callR[World](s, "getWorld") }

// The values the object was created with.
//
// Returns: the params table.
func (s ClientScriptableObject) Data() atl.Value { return callR[atl.Value](s, "getData") }

// Data the object shares with other client scripts.
//
// Returns: the data table.
func (s ClientScriptableObject) ClientPublicData() atl.Value {
	return callR[atl.Value](s, "getClientPublicData")
}

// Sets the data the object shares with other client scripts.
//
// Parameters:
//   - t: the data table.
func (s ClientScriptableObject) SetClientPublicData(t atl.Value) { call(s, "setClientPublicData", t) }

// Destroys the object.
func (s ClientScriptableObject) Destroy() { call(s, "destroy") }

// A projectile hit, as *_onProjectile callbacks receive it: where it hit and from which direction
// (`Position`, `Normal`, `Velocity`), how long it flew (`AirTime`), what it was (`Projectile`,
// `Uuid`, `Mass`), who fired it (`Shooter`), its `Damage`, and any `CustomData` sent with it.
type ProjectileHit struct {
	Position   Vec3
	AirTime    float64
	Velocity   Vec3
	Projectile string
	Shooter    Target
	Damage     int
	CustomData atl.Value
	Normal     Vec3
	Uuid       Uuid
	Mass       float64
}

// Builds a ProjectileHit from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - a: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the ProjectileHit.
func ProjectileHitFromArgs(a atl.Value, i int) ProjectileHit {
	return ProjectileHit{atl.As[Vec3](a.Index(i)), a.Index(i + 1).ToNumber(),
		atl.As[Vec3](a.Index(i + 2)), a.Index(i + 3).String(),
		atl.As[Target](a.Index(i + 4)), int(a.Index(i + 5).ToNumber()),
		a.Index(i + 6), atl.As[Vec3](a.Index(i + 7)),
		atl.As[Uuid](a.Index(i + 8)), a.Index(i + 9).ToNumber()}
}

// A melee hit, as *_onMelee callbacks receive it: where it hit (`Position`, `Normal`), who
// attacked (`Attacker`), its `Damage`, how hard it pushed (`Power`) and its `Direction`.
type MeleeHit struct {
	Position  Vec3
	Attacker  Target
	Damage    int
	Power     float64
	Direction Vec3
	Normal    Vec3
}

// Builds a MeleeHit from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - a: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the MeleeHit.
func MeleeHitFromArgs(a atl.Value, i int) MeleeHit {
	return MeleeHit{atl.As[Vec3](a.Index(i)), atl.As[Target](a.Index(i + 1)), int(a.Index(i + 2).ToNumber()),
		a.Index(i + 3).ToNumber(), atl.As[Vec3](a.Index(i + 4)), atl.As[Vec3](a.Index(i + 5))}
}

// A collision, as *_onCollision callbacks receive it: what was hit (`Other`), where (`Position`,
// `Normal`), and how fast each side was moving at that point.
type CollisionHit struct {
	Other              Target
	Position           Vec3
	SelfPointVelocity  Vec3
	OtherPointVelocity Vec3
	Normal             Vec3
}

// Builds a CollisionHit from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - a: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the CollisionHit.
func CollisionHitFromArgs(a atl.Value, i int) CollisionHit {
	return CollisionHit{atl.As[Target](a.Index(i)), atl.As[Vec3](a.Index(i + 1)), atl.As[Vec3](a.Index(i + 2)),
		atl.As[Vec3](a.Index(i + 3)), atl.As[Vec3](a.Index(i + 4))}
}

// A projectile hit as WorldClass callbacks receive it: a ProjectileHit plus the object that was
// hit (`Target`).
type WorldProjectileHit struct {
	ProjectileHit
	Target Target
}

// Builds a WorldProjectileHit from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - a: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the WorldProjectileHit.
func WorldProjectileHitFromArgs(a atl.Value, i int) WorldProjectileHit {
	server := a.Number("n")-float64(i-1) >= 10
	var h WorldProjectileHit
	h.Position = atl.As[Vec3](a.Index(i))
	h.AirTime = a.Index(i + 1).ToNumber()
	h.Velocity = atl.As[Vec3](a.Index(i + 2))
	h.Projectile = a.Index(i + 3).String()
	h.Shooter = atl.As[Target](a.Index(i + 4))
	h.Damage = int(a.Index(i + 5).ToNumber())
	j := i + 6
	if server {
		h.CustomData = a.Index(j)
		j++
	}
	h.Normal = atl.As[Vec3](a.Index(j))
	h.Target = atl.As[Target](a.Index(j + 1))
	h.Uuid = atl.As[Uuid](a.Index(j + 2))
	return h
}

// A melee hit as WorldClass callbacks receive it: a MeleeHit plus the object that was hit
// (`Target`).
type WorldMeleeHit struct {
	MeleeHit
	Target Target
}

// Builds a WorldMeleeHit from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - a: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the WorldMeleeHit.
func WorldMeleeHitFromArgs(a atl.Value, i int) WorldMeleeHit {
	var h WorldMeleeHit
	h.Position = atl.As[Vec3](a.Index(i))
	h.Attacker = atl.As[Target](a.Index(i + 1))
	h.Target = atl.As[Target](a.Index(i + 2))
	h.Damage = int(a.Index(i + 3).ToNumber())
	h.Power = a.Index(i + 4).ToNumber()
	h.Direction = atl.As[Vec3](a.Index(i + 5))
	h.Normal = atl.As[Vec3](a.Index(i + 6))
	return h
}

// A collision between two objects as WorldClass callbacks receive it: the two objects (`A`, `B`),
// where, how fast each was moving at that point, and the contact normal.
type WorldCollision struct {
	A, B                           Target
	Position                       Vec3
	PointVelocityA, PointVelocityB Vec3
	Normal                         Vec3
}

// Builds a WorldCollision from a callback's arguments. The callback dispatcher calls it for you; use it only
// when reading the arguments of a Lua callback yourself.
//
// Parameters:
//   - v: the callback's argument list.
//   - i: the 1-based index of the first argument that belongs to the hit.
//
// Returns: the WorldCollision.
func WorldCollisionFromArgs(v atl.Value, i int) WorldCollision {
	return WorldCollision{atl.As[Target](v.Index(i)), atl.As[Target](v.Index(i + 1)), atl.As[Vec3](v.Index(i + 2)),
		atl.As[Vec3](v.Index(i + 3)), atl.As[Vec3](v.Index(i + 4)), atl.As[Vec3](v.Index(i + 5))}
}

// Whether the code is running on the server side.
//
// Returns: true on the server.
func IsServer() bool { return atl.CallAs[bool](atl.Cached("sm.isServerMode")) }

// Whether this computer hosts the game, as opposed to a client that joined.
//
// Returns: true on the host.
func IsHost() bool { return atl.Cached("sm.isHost").Truthy() }
