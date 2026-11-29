// The core Scrap Mechanic API: game object types (Shape, Body, Interactable, Character,
// Player, World, ...) and the sm.* namespaces that operate on them.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "callback.hpp"
#include "math.hpp"

namespace sm {

using atl::Optional;
using atl::Value;
using atl::Vector;

class Shape;
class Body;
class Interactable;
class Joint;
class Character;
class Player;
class Container;
class World;
class Harvestable;
class Network;
class Effect;
class Tool;
class Unit;
class Lift;
class Target;
class AiState;
class LoadCellHandle;
class AreaTrigger;

/// An axis-aligned bounding box.
struct Aabb {
    Vec3 min, max;
};

/// The positive-xyz and negative-xyz sticky directions of a shape or joint.
struct Sticky {
    Vec3 positive, negative;
};

/// A terrain color (TerrainScript, sm::terrainTile).
struct TerrainColor {
    double r = 0, g = 0, b = 0;
};
/// The 8 ground material weights at a terrain point.
struct MaterialWeights {
    double weights[8] = {};
};
/// One mining loot spawn (WorldClass::server_onMining).
struct MineSpawn {
    Vec3 position;
    int spawnId = 0;
};

/// How a shape is destroyed (`type` is an sm.shape.destructionType value).
struct Destruction {
    int attackLevel = 0;
    Optional<int> type;
    Optional<Vec3> position;
    Optional<Vec3> normal;
};

namespace detail {
/// Binds fn as a callback and returns the method name the engine should call.
template <class F> String callbackName(F fn) {
    int id;
    return atl::detail::bindCallback(atl::move(fn), &id);
}
/// Reads sticky directions from either two results or one table.
inline Sticky toSticky(const Vector<Value> &r) {
    if (r.size() >= 2) return {r[0].as<Vec3>(), r[1].as<Vec3>()};
    if (r.size() == 1 && r[0].is(atl::Type::Table)) return {r[0][1].as<Vec3>(), r[0][2].as<Vec3>()};
    return {};
}
/// Reads a bounding box from two results.
inline Aabb toAabb(const Vector<Value> &r) {
    return {r.size() > 0 ? r[0].as<Vec3>() : Vec3{}, r.size() > 1 ? r[1].as<Vec3>() : Vec3{}};
}
} // namespace detail

/// For engine APIs that take the name of a callback method: returns the name of a
/// method on the running script's class that calls `fn(args)` (args[1] is the first
/// argument). Released with the script, like GUI callbacks.
template <class F> String bindCallback(F fn) { return detail::callbackName(atl::move(fn)); }

/// Information about an animation: name, length in seconds, and whether it loops.
struct AnimationInfo {
    String name;
    double duration = 0;
    bool looping = false;
    /// Reads the game's animation info table.
    static AnimationInfo from(const Value &t) {
        if (t.isNil()) return {};
        return {t.get<String>("name"), t.number("duration"), t.get<bool>("looping")};
    }
};
/// An animation that is playing, and its blend weight.
struct ActiveAnimation {
    String name;
    double weight = 0;
};


/// A block or part in the world (Lua Shape).
class Shape : public atl::Object {
public:
    ATL_OBJECT(Shape)

    /// The shape's unique id.
    int id() const { return call<int>("getId"); }
    /// The shape's item uuid.
    Uuid uuid() const { return call<Uuid>("getShapeUuid"); }
    /// The body the shape belongs to.
    Body body() const;
    /// The shape's interactable, or empty for a plain block.
    Interactable interactable() const;

    /// Position and rotation in the world, and relative to the body.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    Quat worldRotation() const { return call<Quat>("getWorldRotation"); }
    Vec3 localPosition() const { return call<Vec3>("getLocalPosition"); }
    Quat localRotation() const { return call<Quat>("getLocalRotation"); }
    /// Velocity in meters per second.
    Vec3 velocity() const { return call<Vec3>("getVelocity"); }
    /// The shape's forward (at), up and right directions in the world.
    Vec3 at() const { return call<Vec3>("getAt"); }
    Vec3 up() const { return call<Vec3>("getUp"); }
    Vec3 right() const { return call<Vec3>("getRight"); }
    /// The shape's local x, y and z axes in world space.
    Vec3 xAxis() const { return call<Vec3>("getXAxis"); }
    Vec3 yAxis() const { return call<Vec3>("getYAxis"); }
    Vec3 zAxis() const { return call<Vec3>("getZAxis"); }
    /// Size in blocks.
    Vec3 boundingBox() const { return call<Vec3>("getBoundingBox"); }
    /// The bounding box in body-local coordinates.
    Aabb localAabb() const;
    /// Mass in kilograms.
    double mass() const { return call<double>("getMass"); }
    /// The physics material name.
    String material() const { return call<String>("getMaterial"); }
    /// The paint color.
    Color color() const { return call<Color>("getColor"); }
    /// [server] Paints the shape.
    void setColor(Color c) const { call("setColor", c); }
    /// True while the shape burns.
    bool burning() const { return call<bool>("getBurning"); }
    /// [server] Sets the shape on fire or puts it out.
    void setBurning(bool b) const { call("setBurning", b); }

    /// World point / direction to shape-local.
    Vec3 transformPoint(Vec3 worldPoint) const { return call<Vec3>("transformPoint", worldPoint); }
    Vec3 transformDirection(Vec3 worldDir) const { return call<Vec3>("transformDirection", worldDir); }
    /// Shape-local point / direction to world.
    Vec3 transformLocalPoint(Vec3 localPoint) const { return call<Vec3>("transformLocalPoint", localPoint); }
    Vec3 transformLocalDirection(Vec3 localDir) const { return call<Vec3>("transformLocalDirection", localDir); }

    /// Joints attached to the shape, optionally only those it's the parent of.
    Vector<Joint> joints(bool onlyChildJoints = false) const;
    /// [server] Shapes touching this one.
    Vector<Shape> neighbours() const { return call<Vector<Shape>>("getNeighbours"); }

    /// Positions and directions smoothed between physics ticks, for rendering.
    Vec3 interpolatedWorldPosition() const { return call<Vec3>("getInterpolatedWorldPosition"); }
    Vec3 interpolatedAt() const { return call<Vec3>("getInterpolatedAt"); }
    Vec3 interpolatedUp() const { return call<Vec3>("getInterpolatedUp"); }
    Vec3 interpolatedRight() const { return call<Vec3>("getInterpolatedRight"); }
    /// A world rotation in shape-local terms.
    Quat transformRotation(Quat worldRotation) const { return call<Quat>("transformRotation", worldRotation); }
    /// The local position of the shape's block nearest to a world position.
    Vec3 closestBlockLocalPosition(Vec3 worldPosition) const {
        return call<Vec3>("getClosestBlockLocalPosition", worldPosition);
    }

    /// Buoyancy of the shape's material.
    double buoyancy() const { return call<double>("getBuoyancy"); }
    /// The physics material id.
    int materialId() const { return call<int>("getMaterialId"); }
    /// [client] Overrides the physics material.
    void setPhysicsMaterial(int material) const { call("setPhysicsMaterial", material); }
    /// Turns collision sounds on or off.
    void setCollisionSoundEnabled(bool on) const { call("setCollisionSoundEnabled", on); }
    /// True for a harvested item.
    bool isHarvest() const { return call<bool>("getIsHarvest"); }
    /// True if the item stacks.
    bool isStackable() const { return call<bool>("getIsStackable"); }
    /// The sticky directions.
    Sticky sticky() const { return detail::toSticky(v_.methodAll("getSticky")); }
    /// True when the shape is structurally weakened.
    bool compromised() const { return call<bool>("getCompromised"); }
    /// [server] Weakens or restores the shape.
    void setCompromised(bool on) const { call("setCompromised", on); }
    /// [server] Back to the shape's default color.
    void removeColor() const { call("removeColor"); }
    /// [client] Shakes the shape visually.
    void applyShakeImpulse(double shake) const { call("applyShakeImpulse", shake); }

    /// The shapes and joints of the multi-shape item this shape belongs to.
    Vector<Shape> multiShapeShapes() const { return call<Vector<Shape>>("getMultiShapeShapes"); }
    Vector<Joint> multiShapeJoints() const;

    /// True for pipe parts.
    bool isPipe() const { return call<bool>("isPipe"); }
    /// Pipe connection offsets, optionally for one direction only.
    Vector<Vec3> pipeOffsets(Optional<int> direction = atl::none) const {
        return call<Vector<Vec3>>("getPipeOffsets", direction);
    }
    /// [server] Pipes connected to this one.
    Vector<Shape> pipedNeighbours() const { return call<Vector<Shape>>("getPipedNeighbours"); }
    /// The output container index from the shapeset, for pipe graphs.
    int outputContainerIndex() const { return call<int>("getShapeOutputContainerIndex"); }

    /// [server] Applies an impulse (sm.physics.applyImpulse), in local space unless worldSpace.
    void applyImpulse(Vec3 impulse, bool worldSpace = false, Vec3 offset = {}) const;
    /// [server] Destroys the shape with an attack level.
    void destroy(int attackLevel = 0) const { call("destroyShape", attackLevel); }
    /// [server] Destroys the shape with full destruction details.
    void destroy(const Destruction &d) const { call("destroyShape", d.attackLevel, d.type, d.position, d.normal); }
    /// [server] Removes the blocks of a block shape in the box at `localPosition` (a corner) of `size`.
    void destroyBlock(Vec3 localPosition, Vec3 size = {1, 1, 1}, const Destruction &d = {}) const {
        call("destroyBlock", localPosition, size, d.attackLevel, d.type, d.position, d.normal);
    }
    /// [server] Replaces the shape with another item, keeping its position.
    void replace(const Uuid &uuid) const { call("replaceShape", uuid); }
    /// [server] Creates a joint on this shape at grid `localPosition`, facing `direction`.
    Joint createJoint(const Uuid &uuid, Vec3 localPosition, Vec3 direction) const;
};


/// A rigid body: shapes connected without joints (Lua Body).
class Body : public atl::Object {
public:
    ATL_OBJECT(Body)

    /// The body's id.
    int id() const { return call<int>("getId"); }
    /// [server] The id of the creation (bodies connected by joints) it belongs to.
    int creationId() const { return call<int>("getCreationId"); }
    /// The world the body is in.
    World world() const;
    /// Position of the body's origin.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    /// Center of mass in world space.
    Vec3 centerOfMass() const { return call<Vec3>("getCenterOfMassPosition"); }
    /// Linear / angular velocity.
    Vec3 velocity() const { return call<Vec3>("getVelocity"); }
    Vec3 angularVelocity() const { return call<Vec3>("getAngularVelocity"); }
    /// Mass in kilograms.
    double mass() const { return call<double>("getMass"); }
    /// Bounding box in body-local / world coordinates.
    Aabb localAabb() const;
    Aabb worldAabb() const;

    /// The body's shapes, interactables and joints.
    Vector<Shape> shapes() const { return call<Vector<Shape>>("getShapes"); }
    Vector<Interactable> interactables() const;
    Vector<Joint> joints() const;
    /// The bodies, shapes and joints of the whole creation.
    Vector<Body> creationBodies() const { return call<Vector<Body>>("getCreationBodies"); }
    Vector<Shape> creationShapes() const { return call<Vector<Shape>>("getCreationShapes"); }
    Vector<Joint> creationJoints() const;
    /// [server] Characters seated in the body.
    Vector<Character> seatedCharacters() const;
    /// Number of shapes.
    int shapeCount() const { return call<int>("getShapeCount"); }
    /// Shape by index.
    Shape shape(int index) const { return call<Shape>("getShape", index); }
    /// Shapes of one item type.
    Vector<Shape> shapesByUuid(const Uuid &uuid) const { return call<Vector<Shape>>("getShapesByUuid", uuid); }
    /// True if the body changed after `tick` (compare with game::currentTick()).
    bool hasChanged(int tick) const { return call<bool>("hasChanged", tick); }
    /// The lift the body is on (empty if none).
    Lift lift() const;

    /// True for a ghost (non-colliding) body.
    bool isGhost() const { return call<bool>("isGhost"); }
    /// True when held by a virtual lift.
    bool isOnVirtualLift() const { return call<bool>("isOnVirtualLift"); }
    /// Permission flags: whether the body can be connected to, lifted, or made dynamic.
    bool isConnectable() const { return call<bool>("isConnectable"); }
    bool isLiftable() const { return call<bool>("isLiftable"); }
    bool isConvertibleToDynamic() const { return call<bool>("isConvertibleToDynamic"); }
    /// [server] Sets those permission flags.
    void setConnectable(bool v) const { call("setConnectable", v); }
    void setLiftable(bool v) const { call("setLiftable", v); }
    void setConvertibleToDynamic(bool v) const { call("setConvertibleToDynamic", v); }

    /// True if the body is static / dynamic.
    bool isStatic() const { return call<bool>("isStatic"); }
    bool isDynamic() const { return call<bool>("isDynamic"); }
    /// True when on a lift.
    bool isOnLift() const { return call<bool>("isOnLift"); }
    /// Permission flags: building, destruction, erasing, painting and use.
    bool isBuildable() const { return call<bool>("isBuildable"); }
    bool isDestructable() const { return call<bool>("isDestructable"); }
    bool isErasable() const { return call<bool>("isErasable"); }
    bool isPaintable() const { return call<bool>("isPaintable"); }
    bool isUsable() const { return call<bool>("isUsable"); }
    /// [server] Sets those permission flags.
    void setBuildable(bool v) const { call("setBuildable", v); }
    void setDestructable(bool v) const { call("setDestructable", v); }
    void setErasable(bool v) const { call("setErasable", v); }
    void setPaintable(bool v) const { call("setPaintable", v); }
    void setUsable(bool v) const { call("setUsable", v); }

    /// World point to body-local.
    Vec3 transformPoint(Vec3 worldPoint) const { return call<Vec3>("transformPoint", worldPoint); }
    /// Body-local point to world.
    Vec3 transformLocalPoint(Vec3 localPoint) const { return call<Vec3>("transformLocalPoint", localPoint); }
    /// World space to the body's local space.
    Vec3 transformWorldPoint(Vec3 worldPoint) const { return call<Vec3>("transformWorldPoint", worldPoint); }

    /// [server] Applies an impulse (sm.physics.applyImpulse), in local space unless worldSpace.
    void applyImpulse(Vec3 impulse, bool worldSpace = false, Vec3 offset = {}) const;
    /// [server] Applies a torque (sm.physics.applyTorque), in local space unless worldSpace.
    void applyTorque(Vec3 torque, bool worldSpace = false) const;
    /// [server] Adds a block. `forceAccept` skips the overlap check.
    Shape createBlock(const Uuid &uuid, Vec3 size, Vec3 localPosition, bool forceAccept = false) const {
        return call<Shape>("createBlock", uuid, size, localPosition, forceAccept);
    }
    /// [server] Adds a part oriented by its z and x axes.
    Shape createPart(const Uuid &uuid, Vec3 localPosition, Vec3 zAxis, Vec3 xAxis, bool forceAccept = false) const {
        return call<Shape>("createPart", uuid, localPosition, zAxis, xAxis, forceAccept);
    }
    /// [server] Adds a wedge.
    void createWedge(const Uuid &uuid, Vec3 size, Vec3 localPosition, Vec3 zAxis, Vec3 xAxis, bool forceAccept = false) const {
        call("createWedge", uuid, size, localPosition, zAxis, xAxis, forceAccept);
    }
    /// [server] Destroys the whole creation.
    void destroyCreation() const { call("destroyCreation"); }
};

/// Connection types between interactables, combinable with |.
enum class Connection : int {
    None = 0,
    Logic = 1,
    Power = 2,
    Bearing = 4,
    Seated = 8,
    Piston = 16,
    Gasoline = 256,
    Electricity = 512,
    Water = 1024,
    Ammo = 2048,
};
/// Combines connection flags.
inline constexpr Connection operator|(Connection a, Connection b) {
    return static_cast<Connection>(static_cast<int>(a) | static_cast<int>(b));
}

/// The scripted, connectable side of a part (Lua Interactable).
class Interactable : public atl::Object {
public:
    ATL_OBJECT(Interactable)

    /// The interactable's id.
    int id() const { return call<int>("getId"); }
    /// The shape and body it belongs to.
    Shape shape() const { return call<Shape>("getShape"); }
    Body body() const { return call<Body>("getBody"); }
    /// The interactable type, e.g. "engine".
    String type() const { return call<String>("getType"); }
    /// True when active (on).
    bool isActive() const { return call<bool>("isActive"); }
    /// [server] Turns the interactable on or off.
    void setActive(bool on) const { call("setActive", on); }
    /// The output power value.
    double power() const { return call<double>("getPower"); }
    /// [server] Sets the output power.
    void setPower(double p) const { call("setPower", p); }
    /// Interactables connected as inputs / outputs, optionally of one connection type.
    Vector<Interactable> parents(Optional<Connection> filter = atl::none) const {
        return call<Vector<Interactable>>("getParents", filter);
    }
    Vector<Interactable> children(Optional<Connection> filter = atl::none) const {
        return call<Vector<Interactable>>("getChildren", filter);
    }
    /// The only parent, or empty.
    Interactable singleParent() const { return call<Interactable>("getSingleParent"); }
    /// [server] Connects an output to `child`.
    bool connect(const Interactable &child) const { return call<bool>("connect", child); }
    /// [server] Removes a connection to `child`.
    bool disconnect(const Interactable &child) const { return call<bool>("disconnect", child); }
    /// [server] Data other scripts can read.
    Value publicData() const { return call<Value>("getPublicData"); }
    /// [server] Sets data other scripts can read.
    void setPublicData(const Value &t) const { call("setPublicData", t); }

    /// True if the part has a seat.
    bool hasSeat() const { return call<bool>("hasSeat"); }
    /// The character in the seat.
    Character seatCharacter() const;
    /// [client] Visual state: UV frame, glow, animations and sub-mesh visibility.
    void setUvFrameIndex(int index) const { call("setUvFrameIndex", index); }
    void setGlowMultiplier(double v) const { call("setGlowMultiplier", v); }
    void setAnimEnabled(StringView name, bool on) const { call("setAnimEnabled", name, on); }
    void setAnimProgress(StringView name, double progress) const { call("setAnimProgress", name, progress); }
    void setSubMeshVisible(StringView name, bool visible) const { call("setSubMeshVisible", name, visible); }
    /// A container of the interactable by index.
    Container container(int index = 0) const;
    /// [server] Adds a container of `size` slots.
    Container addContainer(int index, int size, Optional<int> stackSize = atl::none) const;
    /// [server] Removes a container.
    void removeContainer(int index) const { call("removeContainer", index); }

    /// How many parents / children may connect.
    int maxParentCount() const { return call<int>("getMaxParentCount"); }
    int maxChildCount() const { return call<int>("getMaxChildCount"); }
    /// The connection types accepted as input / produced as output.
    Connection inputType() const { return call<Connection>("getConnectionInputType"); }
    Connection outputType() const { return call<Connection>("getConnectionOutputType"); }
    /// True if the output includes all of `flags`.
    bool hasOutputType(Connection flags) const { return call<bool>("hasOutputType", flags); }
    /// Connection colors (normal / highlighted).
    Color connectionColor() const { return call<Color>("getColorNormal"); }
    Color connectionHighlightColor() const { return call<Color>("getColorHighlight"); }
    /// Connected joints: all of them, bearings only, pistons only.
    Vector<Joint> joints() const;
    Vector<Joint> bearings() const;
    Vector<Joint> pistons() const;
    /// [server] Connects to a joint (e.g. a bearing) as its controller.
    void connectToJoint(const Joint &child) const;
    /// Data attached to a connected joint.
    Value jointCustomData(const Joint &joint) const;
    /// [server] Attaches data to a connected joint.
    void setJointCustomData(const Joint &joint, const Value &data) const;
    /// True if the interactable had updates after `tick`.
    bool hasChanged(int tick) const { return call<bool>("hasChanged", tick); }

    /// [client] Data other client scripts can read.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    /// [client] Sets data other client scripts can read.
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }
    /// Params for an interactable created from a script.
    void setParams(const Value &data) const { call("setParams", data); }
    /// [server] Data kept when the part is carried.
    Value carryData() const { return call<Value>("getCarryData"); }
    /// [server] Sets data kept when the part is carried.
    void setCarryData(const Value &data) const { call("setCarryData", data); }
    /// [server] Runs when the interactable is destroyed by damage.
    void onDamageDestruction(atl::Function<void()> fn) const {
        call("bindDamageDestruction", detail::callbackName([fn](const Value &) { fn(); }));
    }

    /// Requests to seat `character` (empty to unseat).
    void setSeatCharacter(const Character &character) const;
    /// Interactables the seat controls (the hotbar of a seat).
    Vector<Interactable> seatInteractables() const { return call<Vector<Interactable>>("getSeatInteractables"); }
    /// Presses / releases a seat hotbar slot.
    bool pressSeatInteractable(int index) const { return call<bool>("pressSeatInteractable", index); }
    bool releaseSeatInteractable(int index) const { return call<bool>("releaseSeatInteractable", index); }

    /// True for a driver's seat with steering.
    bool hasSteering() const { return call<bool>("hasSteering"); }
    /// Steering input: A = -1, D = 1.
    double steeringAngle() const { return call<double>("getSteeringAngle"); }
    /// Throttle input: W = 1, S = -1.
    double steeringPower() const { return call<double>("getSteeringPower"); }
    /// True while sprinting in the seat.
    bool steeringSprint() const { return call<bool>("getSteeringSprint"); }
    /// Sets / clears steering flags.
    void setSteeringFlag(int flags) const { call("setSteeringFlag", flags); }
    void unsetSteeringFlag(int flags) const { call("unsetSteeringFlag", flags); }
    /// Steering settings of a connected bearing.
    struct SteeringJoint {
        double leftAngleSpeed = 0, rightAngleSpeed = 0, leftAngleLimit = 0, rightAngleLimit = 0;
        bool unlocked = false;
    };
    /// Reads a bearing's steering settings.
    SteeringJoint steeringJoint(const Joint &joint) const;
    /// [client] Writes a bearing's steering settings.
    void setSteeringJoint(const Joint &joint, const SteeringJoint &s) const;
    /// Read a single steering setting of a bearing.
    double steeringJointLeftAngleLimit(const Joint &joint) const;
    double steeringJointRightAngleLimit(const Joint &joint) const;
    double steeringJointLeftAngleSpeed(const Joint &joint) const;
    double steeringJointRightAngleSpeed(const Joint &joint) const;
    bool steeringJointUnlocked(const Joint &joint) const;
    /// [client] Write a single steering setting of a bearing.
    void setSteeringJointLeftAngleLimit(const Joint &joint, double v) const;
    void setSteeringJointRightAngleLimit(const Joint &joint, double v) const;
    void setSteeringJointLeftAngleSpeed(const Joint &joint, double v) const;
    void setSteeringJointRightAngleSpeed(const Joint &joint, double v) const;
    void setSteeringJointUnlocked(const Joint &joint, bool unlocked) const;

    /// [client] Gyro / turret seats: aim direction, force and maximum speed.
    void setGyroDirection(Vec3 direction) const { call("setGyroDirection", direction); }
    void setGyroForce(double force) const { call("setGyroForce", force); }
    void setGyroMaxSpeed(double speed) const { call("setGyroMaxSpeed", speed); }

    /// [server] Overrides / restores the light color.
    void setLightOverrideColor(Color c) const { call("setLightOverrideColor", c); }
    void clearLightOverrideColor() const { call("clearLightOverrideColor"); }

    /// The current glow multiplier.
    double glowMultiplier() const { return call<double>("getGlowMultiplier"); }
    /// [client] The current UV frame.
    int uvFrameIndex() const { return call<int>("getUvFrameIndex"); }
    /// [client] Reads / writes an animation pose weight.
    double poseWeight(int index) const { return call<double>("getPoseWeight", index); }
    void setPoseWeight(int index, double weight) const { call("setPoseWeight", index, weight); }
    /// [client] True if the animation exists.
    bool hasAnim(StringView name) const { return call<bool>("hasAnim", name); }
    /// [client] An animation's length in seconds.
    double animDuration(StringView name) const { return call<double>("getAnimDuration", name); }
    /// [client] True if an animation loops.
    bool isAnimLooping(StringView name) const { return call<bool>("isAnimLooping", name); }
    /// A bone's position, local / in the world.
    Vec3 localBonePosition(StringView bone) const { return call<Vec3>("getLocalBonePosition", bone); }
    Vec3 worldBonePosition(StringView bone) const { return call<Vec3>("getWorldBonePosition", bone); }
};

/// A joint: bearing, piston, spring or similar (Lua Joint).
class Joint : public atl::Object {
public:
    ATL_OBJECT(Joint)

    /// The joint's id.
    int id() const { return call<int>("getId"); }
    /// The joint type, e.g. "bearing" or "piston".
    String type() const { return call<String>("getType"); }
    /// The shape the joint is placed on.
    Shape shapeA() const { return call<Shape>("getShapeA"); }
    /// The shape on the joint's far side; empty when nothing is attached.
    Shape shapeB() const { return call<Shape>("getShapeB"); }
    /// The joint's item uuid.
    Uuid uuid() const { return call<Uuid>("getShapeUuid"); }
    /// Position and rotation, in the world / on the body.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    Quat worldRotation() const { return call<Quat>("getWorldRotation"); }
    Vec3 localPosition() const { return call<Vec3>("getLocalPosition"); }
    Quat localRotation() const { return call<Quat>("getLocalRotation"); }
    /// The joint's local axes in world space.
    Vec3 xAxis() const { return call<Vec3>("getXAxis"); }
    Vec3 yAxis() const { return call<Vec3>("getYAxis"); }
    Vec3 zAxis() const { return call<Vec3>("getZAxis"); }
    /// Size in blocks.
    Vec3 boundingBox() const { return call<Vec3>("getBoundingBox"); }
    /// Paint color.
    Color color() const { return call<Color>("getColor"); }
    /// [server] Paints the joint.
    void setColor(Color c) const { call("setColor", c); }
    /// The sticky directions.
    Sticky sticky() const { return detail::toSticky(v_.methodAll("getSticky")); }
    /// The shapes and joints of its multi-shape item.
    Vector<Shape> multiShapeShapes() const { return call<Vector<Shape>>("getMultiShapeShapes"); }
    Vector<Joint> multiShapeJoints() const { return call<Vector<Joint>>("getMultiShapeJoints"); }
    /// A bearing's angle in radians and angular speed.
    double angle() const { return call<double>("getAngle"); }
    double angularVelocity() const { return call<double>("getAngularVelocity"); }
    /// Angular velocity as a vector.
    Vec3 angularVelocityVector() const { return call<Vec3>("getAngularVelocityVector"); }
    /// The impulse the motor applied last tick.
    double appliedImpulse() const { return call<double>("getAppliedImpulse"); }
    /// True if the bearing turns freely.
    bool bearingEnabled() const { return call<bool>("getBearingEnabled"); }
    /// A piston's current length.
    double length() const { return call<double>("getLength"); }
    /// True if the joint is reversed.
    bool isReversed() const { return call<bool>("isReversed"); }
    /// [server] Adds a block / part on the joint's far side.
    void createBlock(const Uuid &uuid, Vec3 size, Vec3 localPosition, bool forceCreate = false) const {
        call("createBlock", uuid, size, localPosition, forceCreate);
    }
    void createPart(const Uuid &uuid, Vec3 localPosition, Vec3 zAxis, Vec3 xAxis, bool forceCreate = false) const {
        call("createPart", uuid, localPosition, zAxis, xAxis, forceCreate);
    }
    /// Bearings: spins at `velocity` with up to `maxImpulse`.
    void setMotorVelocity(double velocity, double maxImpulse) const { call("setMotorVelocity", velocity, maxImpulse); }
    /// Bearings: turns to `angle`.
    void setTargetAngle(double angle, double velocity, double maxImpulse) const {
        call("setTargetAngle", angle, velocity, maxImpulse);
    }
    /// [server] Pistons: extends to `length`.
    void setTargetLength(double length, double velocity, double maxImpulse) const {
        call("setTargetLength", length, velocity, maxImpulse);
    }
};

/// A character: a player's body or a creature (Lua Character).
class Character : public atl::Object {
public:
    ATL_OBJECT(Character)

    /// The character's id.
    int id() const { return call<int>("getId"); }
    /// The controlling player; empty for non-player characters.
    Player player() const;
    /// True for a player's character.
    bool isPlayer() const { return call<bool>("isPlayer"); }
    /// The world the character is in.
    World world() const;

    /// Position in the world.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    /// [server] Teleports the character.
    void setWorldPosition(Vec3 p) const { call("setWorldPosition", p); }
    /// Velocity.
    Vec3 velocity() const { return call<Vec3>("getVelocity"); }
    /// Look direction.
    Vec3 direction() const { return call<Vec3>("getDirection"); }
    /// Mass, height and radius.
    double mass() const { return call<double>("getMass"); }
    double height() const { return call<double>("getHeight"); }
    double radius() const { return call<double>("getRadius"); }
    /// Color.
    Color color() const { return call<Color>("getColor"); }
    /// [server] Paints the character.
    void setColor(Color c) const { call("setColor", c); }

    /// Movement state.
    bool isOnGround() const { return call<bool>("isOnGround"); }
    bool isCrouching() const { return call<bool>("isCrouching"); }
    bool isSprinting() const { return call<bool>("isSprinting"); }
    bool isSwimming() const { return call<bool>("isSwimming"); }
    bool isSeated() const { return call<bool>("isSeated"); }
    bool isTumbling() const { return call<bool>("isTumbling"); }
    bool isDowned() const { return call<bool>("isDowned"); }
    /// [server] Knocks the character over / lets it get up.
    void setTumbling(bool v) const { call("setTumbling", v); }
    /// [server] Downs the character or revives it.
    void setDowned(bool v) const { call("setDowned", v); }
    /// Scales movement speed (1 is normal).
    void setMovementSpeedFraction(double f) const { call("setMovementSpeedFraction", f); }
    /// Shows a name tag above the character.
    void setNameTag(StringView name, Optional<Color> color = atl::none) const { call("setNameTag", name, color); }
    /// Pushes the character.
    void applyImpulse(Vec3 impulse) const;

    /// The character type's uuid.
    Uuid characterType() const { return call<Uuid>("getCharacterType"); }
    /// The AI unit controlling the character, if any.
    Unit unit() const;
    /// The look direction, smoothed.
    Vec3 smoothViewDirection() const { return call<Vec3>("getSmoothViewDirection"); }
    /// The normal of the surface the character stands on.
    Vec3 surfaceNormal() const { return call<Vec3>("getSurfaceNormal"); }
    /// True if the character has its default color.
    bool isDefaultColor() const { return call<bool>("isDefaultColor"); }
    /// More movement state.
    bool isMoving() const { return call<bool>("isMoving"); }
    bool isAiming() const { return call<bool>("isAiming"); }
    bool isClimbing() const { return call<bool>("isClimbing"); }
    bool isLadderClimbing() const { return call<bool>("isLadderClimbing"); }
    bool isDiving() const { return call<bool>("isDiving"); }
    bool isFlying() const { return call<bool>("isFlying"); }
    bool isHovering() const { return call<bool>("isHovering"); }
    /// True if the character type can swim.
    bool canSwim() const { return call<bool>("getCanSwim"); }
    /// [server] Forces a movement state.
    void setSwimming(bool v) const { call("setSwimming", v); }
    void setDiving(bool v) const { call("setDiving", v); }
    void setClimbing(bool v) const { call("setClimbing", v); }
    void setFlying(bool v) const { call("setFlying", v); }
    void setHovering(bool v) const { call("setHovering", v); }
    /// [server] Whether the character can be pushed.
    bool immovable() const { return call<bool>("getImmovable"); }
    /// [server] Makes the character immovable or movable.
    void setImmovable(bool v) const { call("setImmovable", v); }

    /// Base walking and sprinting speeds.
    double moveSpeed() const { return call<double>("getMoveSpeed"); }
    double sprintSpeed() const { return call<double>("getSprintSpeed"); }
    /// The current movement speed.
    double currentMovementSpeed() const { return call<double>("getCurrentMovementSpeed"); }
    /// The movement speed scale.
    double movementSpeedFraction() const { return call<double>("getMovementSpeedFraction"); }
    /// Reads / writes the jump height scale.
    double jumpSpeedFraction() const { return call<double>("getJumpSpeedFraction"); }
    void setJumpSpeedFraction(double f) const { call("setJumpSpeedFraction", f); }
    /// How far the character's movement can be heard by AI.
    double movementNoiseRadius() const { return call<double>("getCurrentMovementNoiseRadius"); }
    /// Sets the effect set used for footsteps and other movement sounds.
    void setMovementEffects(StringView effectSetPath) const { call("setMovementEffects", effectSetPath); }

    /// The interactable / harvestable the character is locked to (e.g. a seat or ladder),
    /// and setting it. The setters return true on success.
    Interactable lockingInteractable() const;
    bool setLockingInteractable(const Interactable &i) const;
    Harvestable lockingHarvestable() const;
    bool setLockingHarvestable(const Harvestable &h) const;

    /// The tumbling (ragdoll) body's position, rotation, velocities and size.
    Vec3 tumblingWorldPosition() const { return call<Vec3>("getTumblingWorldPosition"); }
    Quat tumblingWorldRotation() const { return call<Quat>("getTumblingWorldRotation"); }
    Vec3 tumblingLinearVelocity() const { return call<Vec3>("getTumblingLinearVelocity"); }
    Vec3 tumblingAngularVelocity() const { return call<Vec3>("getTumblingAngularVelocity"); }
    Vec3 tumblingExtent() const { return call<Vec3>("getTumblingExtent"); }
    /// Pushes the tumbling body.
    void applyTumblingImpulse(Vec3 impulse, Optional<Vec3> offset = atl::none) const {
        call("applyTumblingImpulse", impulse, offset);
    }
    /// Whether tumbling plays animations.
    void setAllowTumbleAnimations(bool allow) const { call("setAllowTumbleAnimations", allow); }

    /// [server] Data other server scripts can read.
    Value publicData() const { return call<Value>("getPublicData"); }
    /// [server] Sets data other server scripts can read.
    void setPublicData(const Value &t) const { call("setPublicData", t); }
    /// [client] Data other client scripts can read.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    /// [client] Sets data other client scripts can read.
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }

    /// A bone's third person position / rotation.
    Vec3 tpBonePosition(StringView bone) const { return call<Vec3>("getTpBonePos", bone); }
    Quat tpBoneRotation(StringView bone) const { return call<Quat>("getTpBoneRot", bone); }
    /// The animations playing now.
    Vector<ActiveAnimation> activeAnimations() const {
        Vector<ActiveAnimation> out;
        Value t = call<Value>("getActiveAnimations");
        if (!t.is(atl::Type::Table)) return out;
        for (int i = 1, n = t.length(); i <= n; i++) out.push({t[i].get<String>("name"), t[i].number("weight")});
        return out;
    }
    /// Information about an animation.
    AnimationInfo animationInfo(StringView name) const { return AnimationInfo::from(call<Value>("getAnimationInfo", name)); }
    /// Plays an animation at `time` with an optional blend weight.
    void updateAnimation(StringView name, double time, Optional<double> weight = atl::none, bool additive = false) const {
        call("updateAnimation", name, time, weight, additive);
    }
    /// True while an override animation plays.
    bool hasActiveOverrideAnimation() const { return call<bool>("hasActiveOverrideAnimation"); }
    /// Blend weights of the lower and upper body movement animations.
    void setMovementWeights(double lower, double upper) const { call("setMovementWeights", lower, upper); }
    /// Calls fn when animation `name` reaches `time`.
    void onAnimation(StringView name, double time, atl::Function<void()> fn) const {
        call("bindAnimationCallback", name, time, detail::callbackName([fn](const Value &) { fn(); }));
    }
    /// Removes every onAnimation callback.
    void removeAnimationCallbacks() const { call("removeAnimationCallbacks"); }

    /// True once the character's graphics are loaded.
    bool hasGraphics() const { return call<bool>("hasGraphics"); }
    /// Visibility.
    bool isVisible() const { return call<bool>("isVisible"); }
    void setVisible(bool visible) const { call("setVisible", visible); }
    /// Adds / removes a renderable on the character.
    void addRenderable(StringView rend) const { call("addRenderable", rend); }
    void removeRenderable(StringView rend) const { call("removeRenderable", rend); }
    /// Replaces the character's renderables.
    void overrideRenderables(const Vector<String> &rends) const { call("overrideRenderableList", rends); }
    /// Reads / writes the glow multiplier.
    double glowMultiplier() const { return call<double>("getGlowMultiplier"); }
    void setGlowMultiplier(double v) const { call("setGlowMultiplier", v); }
    /// Sets which way is up for the character.
    void setUpDirection(Vec3 up) const { call("setUpDirection", up); }
};

/// A connected player (Lua Player).
class Player : public atl::Object {
public:
    ATL_OBJECT(Player)

    /// The player's id.
    int id() const { return call<int>("getId"); }
    /// The player's display name.
    String name() const { return call<String>("getName"); }
    /// The player's current character.
    Character character() const { return call<Character>("getCharacter"); }
    /// The player's inventory and hotbar.
    Container inventory() const;
    Container hotbar() const;
    /// The character's body type.
    bool isMale() const { return call<bool>("isMale"); }
    bool isFemale() const { return call<bool>("isFemale"); }
    /// [server] Data other scripts can read.
    Value publicData() const { return call<Value>("getPublicData"); }
    /// [server] Sets data other scripts can read.
    void setPublicData(const Value &t) const { call("setPublicData", t); }
    /// [client] Data other client scripts can read.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    /// [client] Sets data other client scripts can read.
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }

    /// True until the player has left.
    bool isActive() const { return call<bool>("isActive"); }
    /// The uuid of the tool the player holds.
    Uuid currentToolUuid() const { return call<Uuid>("getCurrentToolUuid"); }
    /// [server] The uuid of customization slot `index`.
    Uuid customizationUuid(int index) const { return call<Uuid>("getCustomizationUuid", index); }
    /// [server] Gives the player a character.
    void setCharacter(const Character &c) const { call("setCharacter", c); }
    /// [server] Fires client_onEvent on the player's character.
    void sendCharacterEvent(StringView event) const { call("sendCharacterEvent", event); }

    /// The container of the item the player carries.
    Container carry() const;
    /// [server] The carried item's color.
    Color carryColor() const { return call<Color>("getCarryColor"); }
    /// [server] Data of the carried item.
    Value carryData() const { return call<Value>("getCarryData"); }
    /// [server] Sets the carried item's data.
    void setCarryData(const Value &t) const { call("setCarryData", t); }

    /// [server] Places the player's lift, carrying `creation`, at `level` with `rotation` (0..3).
    void placeLift(const Vector<Body> &creation, Vec3 position, int level, int rotation) const {
        call("placeLift", creation, position, level, rotation);
    }
    /// [server] Removes the player's lift.
    void removeLift() const { call("removeLift"); }
};


/// An item stack: uuid and quantity.
struct Item {
    Uuid uuid;
    int quantity = 0;
    /// True for no item.
    bool empty() const { return quantity <= 0 || uuid.isNil(); }
};

/// An item container: inventory, chest, hotbar... (Lua Container).
class Container : public atl::Object {
public:
    ATL_OBJECT(Container)

    /// Number of slots.
    int size() const { return call<int>("getSize"); }
    /// The item in a slot.
    Item item(int slot) const {
        Value t = call<Value>("getItem", slot);
        return {t.get<Uuid>("uuid"), static_cast<int>(t.number("quantity"))};
    }
    /// True if every / no slot is free.
    bool isEmpty() const { return call<bool>("isEmpty"); }
    bool isFull() const { return call<bool>("isFull"); }
    /// True if `quantity` of `item` fit / can be taken.
    bool canCollect(const Uuid &item, int quantity) const { return call<bool>("canCollect", item, quantity); }
    bool canSpend(const Uuid &item, int quantity) const { return call<bool>("canSpend", item, quantity); }
    /// True if all of these items fit at once.
    bool canCollectAll(const Vector<Item> &items) const {
        Vector<Uuid> uuids;
        Vector<int> quantities;
        for (const Item &i : items) {
            uuids.push(i.uuid);
            quantities.push(i.quantity);
        }
        return call<bool>("canCollectAll", uuids, quantities);
    }
    /// Total quantity of an item.
    int count(const Uuid &item) const { return ATL_GLOBAL("sm.container.totalQuantity").call<int>(v_, item); }
    /// Largest stack per slot.
    int maxStackSize() const { return call<int>("getMaxStackSize"); }
    /// Each item type present, once.
    Vector<Uuid> uniqueItems() const { return ATL_GLOBAL("sm.container.uniqueItemUuids").call<Vector<Uuid>>(v_); }
    /// Every slot's uuid / quantity, in slot order.
    Vector<Uuid> itemUuids() const { return ATL_GLOBAL("sm.container.itemUuid").call<Vector<Uuid>>(v_); }
    Vector<int> quantities() const { return ATL_GLOBAL("sm.container.quantity").call<Vector<int>>(v_); }
    /// The first non-empty slot's item.
    Item firstItem() const {
        Value t = ATL_GLOBAL("sm.container.getFirstItem").call(v_);
        if (t.isNil()) return {};
        return {t.get<Uuid>("uuid"), static_cast<int>(t.number("quantity"))};
    }
    /// Network revision, bumped on every change.
    int revision() const { return call<int>("getRevision"); }
    /// [server] True if the container changed after `tick`.
    bool hasChanged(int tick) const { return call<bool>("hasChanged", tick); }
    /// [server] Whether items can be put in / taken out.
    bool allowCollect() const { return call<bool>("getAllowCollect"); }
    bool allowSpend() const { return call<bool>("getAllowSpend"); }
    /// [server] Moves everything into `player`'s carry container, painted `color`.
    void moveAllToCarry(const Player &player, Color color) const {
        ATL_GLOBAL("sm.container.moveAllToCarryContainer").call<void>(v_, player, color);
    }

    /// [server] Adds / removes items; returns how many were moved. Use inside container::transaction.
    int collect(const Uuid &item, int quantity, bool mustCollectAll = false) const {
        return call<int>("collect", item, quantity, mustCollectAll);
    }
    int spend(const Uuid &item, int quantity, bool mustSpendAll = true) const {
        return ATL_GLOBAL("sm.container.spend").call<int>(v_, item, quantity, mustSpendAll);
    }
    /// [server] Adds to / takes from one slot.
    int collectToSlot(int slot, const Uuid &item, int quantity, bool mustCollectAll = true) const {
        return ATL_GLOBAL("sm.container.collectToSlot").call<int>(v_, slot, item, quantity, mustCollectAll);
    }
    int spendFromSlot(int slot, const Uuid &item, int quantity, bool mustSpendAll = true) const {
        return ATL_GLOBAL("sm.container.spendFromSlot").call<int>(v_, slot, item, quantity, mustSpendAll);
    }
    /// [server] Swaps slots with another container.
    bool swap(const Container &other, int fromSlot, int toSlot) const {
        return ATL_GLOBAL("sm.container.swap").call<bool>(v_, other, fromSlot, toSlot);
    }
    /// [server] Moves everything to another container.
    void moveAllTo(const Container &other) const { ATL_GLOBAL("sm.container.moveAll").call<void>(v_, other); }

    /// [server] Direct edits, outside transactions: set a slot, clear, resize, and allow collecting / spending.
    bool setItem(int slot, const Uuid &item, int quantity) const { return call<bool>("setItem", slot, item, quantity); }
    void clear() const { call("clear"); }
    void resize(int size, Optional<int> stackSize = atl::none) const { call("resize", size, stackSize); }
    void setAllowCollect(bool allow) const { call("setAllowCollect", allow); }
    void setAllowSpend(bool allow) const { call("setAllowSpend", allow); }
    /// [server] Only these items may be put in (empty: anything).
    void setFilters(const Vector<Uuid> &allowed) const { call("setFilters", allowed); }
    /// [server] Runs after every transaction that changed this container.
    void onTransaction(atl::Function<void()> fn) const {
        int id;
        String name = atl::detail::bindCallback([fn](const Value &) { fn(); }, &id);
        call("bindOnTransaction", name);
    }
};

/// A world: terrain, cells and everything in them (Lua World).
class World : public atl::Object {
public:
    ATL_OBJECT(World)

    /// The world's id.
    int id() const { return call<int>("getId"); }
    /// True for an indoor world.
    bool isIndoor() const { return call<bool>("isIndoor"); }
    /// [server] Destroys the world.
    void destroy() const { call("destroy"); }

    /// The range of cell coordinates the world covers.
    struct CellBounds {
        int minX = 0, maxX = 0, minY = 0, maxY = 0;
    };
    /// Reads the world's cell bounds.
    CellBounds cellBounds() const {
        auto r = v_.methodAll("getCellBounds");
        auto at = [&](size_t i) { return i < r.size() ? static_cast<int>(r[i].toNumber()) : 0; };
        return {at(0), at(1), at(2), at(3)};
    }
    /// True if the cell is inside the bounds.
    bool isCellInBounds(int x, int y) const { return call<bool>("isCellInBounds", x, y); }
    /// [server] True if the cell is loaded on the server.
    bool isCellLoadedServer(int x, int y) const { return call<bool>("isCellLoadedServer", x, y); }
    /// [client] True if the cell is loaded on this client.
    bool isCellLoadedClient(int x, int y) const { return call<bool>("isCellLoadedClient", x, y); }
    /// [server] Loads a cell until `player` (if any) steps into it; `onLoaded(x, y)` runs when it's ready.
    void loadCell(int x, int y, const Player &player = {}, atl::Function<void(int, int)> onLoaded = {}) const;
    /// Keeps a cell loaded until the handle is released (or garbage collected).
    LoadCellHandle loadCellWithHandle(int x, int y, atl::Function<void(int, int)> onLoaded = {}) const;
    /// [server] Same, with its nav mesh.
    LoadCellHandle loadNavMeshWithHandle(int x, int y, atl::Function<void(int, int)> onLoaded = {}) const;
    /// Reloads a cell. `onDone(x, y, reloaded)` gets false if the cell wasn't active.
    void reloadCell(int x, int y, atl::Function<void(int, int, bool)> onDone = {}) const {
        Optional<String> name;
        if (onDone)
            name = detail::callbackName([onDone](const Value &a) {
                onDone(a[2].as<int>(), a[3].as<int>(), a[4].toNumber() == 1);
            });
        call("reloadCell", x, y, name);
    }
    /// Data for the terrain generation script (Create's `data`).
    void setTerrainScriptData(const Value &data) const { call("setTerrainScriptData", data); }
    /// The zone id at a position (nil if none).
    Value zoneId(Vec3 position) const { return call<Value>("getZoneId", position); }

    /// [server] Overrides every light controller's color in the world.
    void setLightColorOverride(Color c) const { call("setLightColorOverride", c); }
    /// [server] Removes the light color override.
    void clearLightColorOverride() const { call("clearLightColorOverride"); }

    /// A voxel material and density, and (for dominantMaterial queries) a position.
    struct VoxelMaterial {
        int material = 0;
        int density = 0;
        Vec3 position;
    };
    /// The most common voxel material in a sphere / capsule.
    VoxelMaterial dominantMaterialInSphere(Vec3 position, double radius) const {
        auto r = v_.methodAll("getDominantMaterialInSphere", position, radius);
        return toVoxelMaterial(r);
    }
    VoxelMaterial dominantMaterialInCapsule(Vec3 position, double radius, double height) const {
        auto r = v_.methodAll("getDominantMaterialInCapsule", position, radius, height);
        return toVoxelMaterial(r);
    }
    /// The voxel material at a point.
    VoxelMaterial voxelMaterialAt(Vec3 worldPosition) const {
        auto r = v_.methodAll("getVoxelMaterialFromWorldPosition", worldPosition);
        return toVoxelMaterial(r);
    }
    /// Voxel density and its gradient at a point.
    struct WeightedDensity {
        double density = 0;
        Vec3 gradient;
    };
    /// Reads the interpolated voxel density at a point.
    WeightedDensity weightedVoxelDensityAt(Vec3 point) const {
        auto r = v_.methodAll("getWeightedVoxelDensityInWorldPoint", point);
        return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].as<Vec3>() : Vec3{}};
    }
    /// True if `testPosition` is free of voxel terrain, as seen from `referencePosition`.
    bool isVoxelTerrainPointClear(Vec3 referencePosition, Vec3 testPosition) const {
        return call<bool>("isVoxelTerrainPointClear", referencePosition, testPosition);
    }
    /// [server] Adds voxels in a sphere.
    void sphereVoxelDensityAddition(Vec3 position, double radius, int material, const Player &player = {}) const {
        call("sphereVoxelDensityAddition", position, radius, material, player);
    }
    /// [server] Removes voxels in a sphere. `filter` is sm.world.voxelFilter; `onDone(data)` gets { remDensities, avgPositions }.
    void sphereVoxelDensitySubtraction(Vec3 position, double radius, Optional<int> filter = atl::none,
                                       Optional<double> strength = atl::none,
                                       atl::Function<void(Value data)> onDone = {}) const {
        call("sphereVoxelDensitySubtraction", position, radius, filter, strength, voxelCallback(atl::move(onDone)));
    }
    /// [server] Adds voxels along `surfaceNormal` up to `maxDistance`.
    void voxelDensityAddition(Vec3 position, Vec3 surfaceNormal, double maxDistance, int targetDensity, int material,
                              Optional<int> filter = atl::none, const Player &player = {}) const {
        call("voxelDensityAddition", position, surfaceNormal, maxDistance, targetDensity, material, filter, player);
    }
    /// [server] Removes voxels around the line `position` + `direction` within `radius`.
    void voxelDensitySubtraction(Vec3 position, Vec3 direction, double radius, int targetDensity,
                                 Optional<int> filter = atl::none, bool destructionEffect = true,
                                 atl::Function<void(Value data)> onDone = {}) const {
        call("voxelDensitySubtraction", position, direction, radius, targetDensity, filter, destructionEffect,
             voxelCallback(atl::move(onDone)));
    }
    /// [server] Same, with a target density per material.
    void voxelDensitySubtraction(Vec3 position, Vec3 direction, double radius, const Vector<int> &targetDensities,
                                 Optional<int> filter = atl::none, bool destructionEffect = true,
                                 atl::Function<void(Value data)> onDone = {}) const {
        call("voxelDensitySubtraction", position, direction, radius, targetDensities, filter, destructionEffect,
             voxelCallback(atl::move(onDone)));
    }
    /// [server] Mining loot config (see WorldClass::server_onMining).
    void setMiningConfig(const Value &config) const { call("setMiningConfig", config); }

private:
    /// Reads a voxel material from the results.
    static VoxelMaterial toVoxelMaterial(const Vector<Value> &r) {
        return {r.size() > 0 ? static_cast<int>(r[0].toNumber()) : 0, r.size() > 1 ? static_cast<int>(r[1].toNumber()) : 0,
                r.size() > 2 ? r[2].as<Vec3>() : Vec3{}};
    }
    /// Binds a voxel callback, or returns nil when none is given.
    static Optional<String> voxelCallback(atl::Function<void(Value)> fn) {
        if (!fn) return atl::none;
        return detail::callbackName([fn](const Value &a) { fn(a[1]); });
    }
};

/// A tree, rock, plant or kinematic object (Lua Harvestable).
class Harvestable : public atl::Object {
public:
    ATL_OBJECT(Harvestable)

    /// The harvestable's id.
    int id() const { return call<int>("getId"); }
    /// Its item uuid, name and type.
    Uuid uuid() const { return call<Uuid>("getUuid"); }
    String name() const { return call<String>("getName"); }
    String type() const { return call<String>("getType"); }
    /// Position, rotation and scale.
    Vec3 position() const { return call<Vec3>("getPosition"); }
    Quat rotation() const { return call<Quat>("getRotation"); }
    Vec3 scale() const { return call<Vec3>("getScale"); }
    /// Color.
    Color color() const { return call<Color>("getColor"); }
    /// Paints the harvestable.
    void setColor(Color c) const { call("setColor", c); }
    /// [server] Destroys the harvestable.
    void destroy() const { call("destroy"); }

    /// The world it's in.
    World world() const { return call<World>("getWorld"); }
    /// Moves / rotates a kinematic harvestable.
    void setPosition(Vec3 p) const { call("setPosition", p); }
    void setRotation(Quat q) const { call("setRotation", q); }
    /// Velocity and angular velocity.
    Vec3 velocity() const { return call<Vec3>("getVelocity"); }
    Vec3 angularVelocity() const { return call<Vec3>("getAngularVelocity"); }
    /// Mass in kilograms.
    double mass() const { return call<double>("getMass"); }
    /// The physics material name and id.
    String material() const { return call<String>("getMaterial"); }
    int materialId() const { return call<int>("getMaterialId"); }
    /// World-space / local-space bounds.
    Aabb aabb() const { return detail::toAabb(v_.methodAll("getAabb")); }
    Aabb localAabb() const { return detail::toAabb(v_.methodAll("getLocalAabb")); }
    /// World point to local / local point to world / world direction to local.
    Vec3 transformPoint(Vec3 worldPoint) const { return call<Vec3>("transformPoint", worldPoint); }
    Vec3 transformLocalPoint(Vec3 localPoint) const { return call<Vec3>("transformLocalPoint", localPoint); }
    Vec3 transformDirection(Vec3 worldDir) const { return call<Vec3>("transformDirection", worldDir); }

    /// True for a kinematic (scripted, movable) harvestable.
    bool isKinematic() const { return call<bool>("isKinematic"); }
    /// True for a kinematic placed by a cell (vs. created from a script).
    bool isCellKinematic() const { return call<bool>("isCellKinematic"); }
    /// Identifies a kinematic across reloads (harvestables::byInitialHash).
    double initialHash() const { return call<double>("getInitialHash"); }

    /// The script data from the harvestable's definition.
    Value data() const { return call<Value>("getData"); }
    /// [server] Sets the params of a harvestable created from a script.
    void setParams(const Value &data) const { call("setParams", data); }
    /// [server] Data other scripts can read.
    Value publicData() const { return call<Value>("getPublicData"); }
    /// [server] Sets data other scripts can read.
    void setPublicData(const Value &t) const { call("setPublicData", t); }
    /// [client] Data other client scripts can read.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    /// [client] Sets data other client scripts can read.
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }

    /// Seats (kinematics with a seat component): whether there is one, who sits in it, and seating a character.
    bool hasSeat() const { return call<bool>("hasSeat"); }
    Character seatCharacter() const;
    void setSeatCharacter(const Character &c) const;

    /// [client] Shakes the harvestable visually.
    void applyShakeImpulse(double shake) const { call("applyShakeImpulse", shake); }
    /// [client] Reads / writes the UV frame.
    int uvFrameIndex() const { return call<int>("getUvFrameIndex"); }
    void setUvFrameIndex(int index) const { call("setUvFrameIndex", index); }
    /// [client] Reads / writes an animation pose weight.
    double poseWeight(int index) const { return call<double>("getPoseWeight", index); }
    void setPoseWeight(int index, double weight) const { call("setPoseWeight", index, weight); }
    /// [client] Shows or hides one / every sub-mesh.
    void setSubMeshVisible(StringView name, bool visible) const { call("setSubMeshVisible", name, visible); }
    void setAllSubMeshVisible(bool visible) const { call("setAllSubMeshVisible", visible); }
};

/// The most bytes one network send may carry (method name, data and the game's framing):
/// a string payload costs its length + the method name's length + 14. Typed messages
/// split themselves up; raw sends over it raise a Lua error, so check those against it.
inline constexpr size_t kNetworkPacketLimit = ATL_NETWORK_PACKET_LIMIT;

/// A script's network channel between its server and client sides (self.network).
class Network : public atl::Object {
public:
    ATL_OBJECT(Network)
    /// Same as kNetworkPacketLimit.
    static constexpr size_t kPacketLimit = kNetworkPacketLimit;

    /// [client] Calls `method(data, sender)` on the server side.
    template <class T = atl::Nil> void sendToServer(StringView method, const T &data = {}) const {
        call("sendToServer", method, data);
    }
    /// [server] Calls `method(data)` on every client.
    template <class T = atl::Nil> void sendToClients(StringView method, const T &data = {}) const {
        call("sendToClients", method, data);
    }
    /// [server] Calls `method(data)` on one player's client.
    template <class T = atl::Nil> void sendToClient(const Player &player, StringView method, const T &data = {}) const {
        call("sendToClient", player, method, data);
    }
    /// [server] Syncs `data` to client_onClientDataUpdate on every client, including players who join later.
    template <class T> void setClientData(const T &data, int channel = 1) const { call("setClientData", data, channel); }
};


/// A visual or sound effect (Lua Effect).
class Effect : public atl::Object {
public:
    ATL_OBJECT(Effect)

    /// Starts playing.
    void start() const { call("start"); }
    /// Stops, letting the effect finish / stops at once.
    void stop() const { call("stop"); }
    void stopImmediate() const { call("stopImmediate"); }
    /// Destroys the effect.
    void destroy() const { call("destroy"); }
    /// True while playing.
    bool isPlaying() const { return call<bool>("isPlaying"); }
    /// True once finished.
    bool isDone() const { return call<bool>("isDone"); }
    /// Sets position, rotation, velocity and scale.
    void setPosition(Vec3 p) const { call("setPosition", p); }
    void setRotation(Quat q) const { call("setRotation", q); }
    void setVelocity(Vec3 v) const { call("setVelocity", v); }
    void setScale(Vec3 s) const { call("setScale", s); }
    /// Offset from the host.
    void setOffsetPosition(Vec3 p) const { call("setOffsetPosition", p); }
    void setOffsetRotation(Quat q) const { call("setOffsetRotation", q); }
    /// Sets an effect parameter.
    template <class T> void setParameter(StringView name, const T &value) const { call("setParameter", name, value); }
    /// Whether the effect restarts by itself when done.
    void setAutoPlay(bool on) const { call("setAutoPlay", on); }

    /// The effect's id.
    int id() const { return call<int>("getId"); }
    /// [client] The effect's position in the world.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    /// Starts when the camera is within `startDistance`, stops beyond `stopDistance`.
    void setStartStopDistance(double startDistance, double stopDistance) const {
        call("setStartStopDistance", startDistance, stopDistance);
    }

    /// [client] Attaches to a Shape, Interactable, Character or Harvestable, optionally to a bone.
    template <class Host> void setHost(const Host &host, StringView bone = {}) const {
        if (bone.empty()) call("setHost", host);
        else call("setHost", host, bone);
    }
    /// [client] True if attached to a host.
    bool hasHost() const { return call<bool>("hasHost"); }
    /// [client] Detaches from the host.
    void detach() const { call("detach"); }
    /// [client] Whether to detach instead of being destroyed with the host.
    void setDetachOnHostDestroy(bool detach) const { call("setDetachOnHostDestroy", detach); }
    /// [client] A rotation axis (sm.effect.axis...) that hosted effects ignore.
    void setHostAxisIgnore(int axis) const { call("setHostAxisIgnore", axis); }

    /// [client] The world the effect plays in.
    void setWorld(const World &w) const { call("setWorld", w); }
    /// [client] Plays in every world, for global sounds.
    void setWorldAny() const { call("setWorldAny"); }
    /// [client] Only active between `startTime` and `endTime` (0..1 time of day), or outside it if `inverse`.
    void setTimeOfDay(bool enabled, double startTime, double endTime, bool inverse = false) const {
        call("setTimeOfDay", enabled, startTime, endTime, inverse);
    }

    /// [client] Sustained sounds: whether the sound is finishing, and letting it finish before it's destroyed.
    bool isBreakSustaining() const { return call<bool>("isBreakSustaining"); }
    void stopBreakSustain() const { call("stopBreakSustain"); }

    /// [client] The camera an effect controls (camera effects).
    struct CameraData {
        bool active = false, hasBlendIn = false, hasBlendOut = false;
        Vec3 position;
        Quat rotation;
        double fov = 0;
    };
    /// [client] True while the effect controls the camera.
    bool hasActiveCamera() const { return call<bool>("hasActiveCamera"); }
    /// [client] Reads the effect's camera.
    CameraData cameraData() const {
        Value t = call<Value>("getCameraData");
        if (t.isNil()) return {};
        return {t.get<bool>("active"),         t.get<bool>("hasBlendIn"),    t.get<bool>("hasBlendOut"),
                t.get<Vec3>("cameraPosition"), t.get<Quat>("cameraRotation"), t.number("cameraFov")};
    }

    /// [client] Effect event callbacks: `reference` is the script table that receives them
    /// (default: the running script), `params` is passed through.
    void bindEventClientCallback(const Value &params = {}, const Value &reference = {}) const {
        call("bindEventClientCallback", params, reference);
    }
    void bindEventServerCallback(const Value &params = {}, const Value &reference = {}) const {
        call("bindEventServerCallback", params, reference);
    }
    /// Removes the client / server event callbacks.
    void clearClientEventCallback() const { call("clearClientEventCallback"); }
    void clearServerEventCallback() const { call("clearServerEventCallback"); }
};
/// A tool a player holds (Lua Tool).
class Tool : public atl::Object {
public:
    ATL_OBJECT(Tool)

    /// The tool's id.
    int id() const { return call<int>("getId"); }
    /// The tool's item uuid.
    Uuid uuid() const { return call<Uuid>("getUuid"); }
    /// The player holding it.
    Player owner() const { return call<Player>("getOwner"); }
    /// True on the owner's client.
    bool isLocal() const { return call<bool>("isLocal"); }
    /// True while equipped.
    bool isEquipped() const { return call<bool>("isEquipped"); }
    /// The owner's view and movement state.
    bool isInFirstPersonView() const { return call<bool>("isInFirstPersonView"); }
    bool isCrouching() const { return call<bool>("isCrouching"); }
    bool isSprinting() const { return call<bool>("isSprinting"); }
    bool isOnGround() const { return call<bool>("isOnGround"); }
    /// Position and aim direction of the tool.
    Vec3 position() const { return call<Vec3>("getPosition"); }
    Vec3 direction() const { return call<Vec3>("getDirection"); }
    /// Aim direction, smoothed.
    Vec3 smoothDirection() const { return call<Vec3>("getSmoothDirection"); }
    /// The owner's movement velocity.
    Vec3 movementVelocity() const { return call<Vec3>("getMovementVelocity"); }
    /// The owner's movement speed scale.
    double movementSpeedFraction() const { return call<double>("getMovementSpeedFraction"); }

    /// [client] Sets the first / third person renderables (paths to .rend files) and their colors.
    void setFpRenderables(const Vector<String> &rends) const { call("setFpRenderables", rends); }
    void setTpRenderables(const Vector<String> &rends) const { call("setTpRenderables", rends); }
    void setFpColor(Color c) const { call("setFpColor", c); }
    void setTpColor(Color c) const { call("setTpColor", c); }
    /// [client] Plays a third person animation; `time` is seconds into it.
    void updateAnimation(StringView name, double time, Optional<double> weight = atl::none) const {
        call("updateAnimation", name, time, weight);
    }
    /// [client] Plays a first person animation.
    void updateFpAnimation(StringView name, double time, Optional<double> weight = atl::none, bool looping = false) const {
        call("updateFpAnimation", name, time, weight, looping);
    }
    /// [client] Replaces a movement animation (e.g. "idle") with one of the tool's.
    void setMovementAnimation(StringView movement, StringView animation) const {
        call("setMovementAnimation", movement, animation);
    }
    /// [client] Slows the owner down while held.
    void setMovementSlowDown(bool slowDown) const { call("setMovementSlowDown", slowDown); }
    /// [client] Prevents sprinting while held.
    void setBlockSprint(bool block) const { call("setBlockSprint", block); }
    /// [client] Crosshair alpha, color, type and spread.
    void setCrossHairAlpha(double alpha) const { call("setCrossHairAlpha", alpha); }
    void setCrossHairColor(Color c) const { call("setCrossHairColor", c); }
    void setCrossHairType(int type) const { call("setCrossHairType", type); }
    void setDispersionFraction(double dispersion) const { call("setDispersionFraction", dispersion); }
    /// [client] Blends the camera toward a tool-specific view (aiming, ...).
    void updateCamera(double distance, double fov, Vec3 offset, double weight) const {
        call("updateCamera", distance, fov, offset, weight);
    }
    /// [client] A bone's first / third person position.
    Vec3 fpBonePosition(StringView bone) const { return call<Vec3>("getFpBonePos", bone); }
    Vec3 tpBonePosition(StringView bone) const { return call<Vec3>("getTpBonePos", bone); }

    /// [client] Bones: first-person local (or world) space, third-person world space.
    Vec3 fpBoneDirection(StringView bone, bool worldSpace = false) const { return call<Vec3>("getFpBoneDir", bone, worldSpace); }
    Quat fpBoneRotation(StringView bone, bool worldSpace = false) const { return call<Quat>("getFpBoneRot", bone, worldSpace); }
    Vec3 tpBoneDirection(StringView bone) const { return call<Vec3>("getTpBoneDir", bone); }
    Quat tpBoneRotation(StringView bone) const { return call<Quat>("getTpBoneRot", bone); }
    /// [client] Rotates a bone of the animation skeleton.
    void updateJoint(StringView bone, Vec3 rotation, Optional<double> weight = atl::none) const {
        call("updateJoint", bone, rotation, weight);
    }
    /// [client] Information about a third person animation.
    AnimationInfo animationInfo(StringView name) const { return AnimationInfo::from(call<Value>("getAnimationInfo", name)); }
    /// [client] Information about a first person animation.
    AnimationInfo fpAnimationInfo(StringView name) const {
        return AnimationInfo::from(call<Value>("getFpAnimationInfo", name));
    }
    /// [client] Advances the movement animation set with setMovementAnimation.
    void updateMovementAnimation(double time, Optional<double> weight = atl::none) const {
        call("updateMovementAnimation", time, weight);
    }
    /// [client] Movement direction relative to where the player looks.
    Vec3 relativeMoveDirection() const { return call<Vec3>("getRelativeMoveDirection"); }
    /// [client] Blends the first person camera toward a tool-specific view.
    void updateFpCamera(double fov, Vec3 offset, double weight, double bobbing) const {
        call("updateFpCamera", fov, offset, weight, bobbing);
    }
    /// Weights of the third / first person camera settings.
    struct CameraWeights {
        double thirdPerson = 0, firstPerson = 0;
    };
    /// [client] Current weights of the tool's camera settings (updateCamera / updateFpCamera).
    CameraWeights cameraWeights() const {
        auto r = v_.methodAll("getCameraWeights");
        return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
    }
};


inline Body Shape::body() const { return call<Body>("getBody"); }
inline Interactable Shape::interactable() const { return call<Interactable>("getInteractable"); }
inline Vector<Joint> Shape::joints(bool onlyChildJoints) const { return call<Vector<Joint>>("getJoints", onlyChildJoints); }
inline Aabb Shape::localAabb() const {
    auto r = v_.methodAll("getLocalAabb");
    return {r[0].as<Vec3>(), r[1].as<Vec3>()};
}
inline void Shape::applyImpulse(Vec3 impulse, bool worldSpace, Vec3 offset) const {
    ATL_GLOBAL("sm.physics.applyImpulse").call<void>(*this, impulse, worldSpace, offset);
}

inline World Body::world() const { return call<World>("getWorld"); }
inline Aabb Body::localAabb() const {
    auto r = v_.methodAll("getLocalAabb");
    return {r[0].as<Vec3>(), r[1].as<Vec3>()};
}
inline Aabb Body::worldAabb() const {
    auto r = v_.methodAll("getWorldAabb");
    return {r[0].as<Vec3>(), r[1].as<Vec3>()};
}
inline Vector<Interactable> Body::interactables() const { return call<Vector<Interactable>>("getInteractables"); }
inline Vector<Joint> Body::joints() const { return call<Vector<Joint>>("getJoints"); }
inline Vector<Character> Body::seatedCharacters() const { return call<Vector<Character>>("getAllSeatedCharacter"); }
inline void Body::applyImpulse(Vec3 impulse, bool worldSpace, Vec3 offset) const {
    ATL_GLOBAL("sm.physics.applyImpulse").call<void>(*this, impulse, worldSpace, offset);
}
inline void Body::applyTorque(Vec3 torque, bool worldSpace) const {
    ATL_GLOBAL("sm.physics.applyTorque").call<void>(*this, torque, worldSpace);
}

inline Character Interactable::seatCharacter() const { return call<Character>("getSeatCharacter"); }
inline Container Interactable::container(int index) const { return call<Container>("getContainer", index); }
inline Container Interactable::addContainer(int index, int size, Optional<int> stackSize) const {
    return call<Container>("addContainer", index, size, stackSize);
}
inline Vector<Joint> Interactable::joints() const { return call<Vector<Joint>>("getJoints"); }
inline Vector<Joint> Interactable::bearings() const { return call<Vector<Joint>>("getBearings"); }
inline Vector<Joint> Interactable::pistons() const { return call<Vector<Joint>>("getPistons"); }
inline void Interactable::connectToJoint(const Joint &child) const { call("connectToJoint", child); }
inline Value Interactable::jointCustomData(const Joint &joint) const { return call<Value>("getJointCustomData", joint); }
inline void Interactable::setJointCustomData(const Joint &joint, const Value &data) const {
    call("setJointCustomData", joint, data);
}
inline void Interactable::setSeatCharacter(const Character &character) const { call("setSeatCharacter", character); }
inline Interactable::SteeringJoint Interactable::steeringJoint(const Joint &joint) const {
    auto r = v_.methodAll("getSteeringJointSettings", joint);
    auto at = [&](size_t i) { return i < r.size() ? r[i].toNumber() : 0; };
    return {at(0), at(1), at(2), at(3), r.size() > 4 && r[4].truthy()};
}
inline void Interactable::setSteeringJoint(const Joint &joint, const SteeringJoint &s) const {
    call("setSteeringJointSettings", joint, s.leftAngleSpeed, s.rightAngleSpeed, s.leftAngleLimit, s.rightAngleLimit,
         s.unlocked);
}
inline double Interactable::steeringJointLeftAngleLimit(const Joint &j) const {
    return call<double>("getSteeringJointLeftAngleLimit", j);
}
inline double Interactable::steeringJointRightAngleLimit(const Joint &j) const {
    return call<double>("getSteeringJointRightAngleLimit", j);
}
inline double Interactable::steeringJointLeftAngleSpeed(const Joint &j) const {
    return call<double>("getSteeringJointLeftAngleSpeed", j);
}
inline double Interactable::steeringJointRightAngleSpeed(const Joint &j) const {
    return call<double>("getSteeringJointRightAngleSpeed", j);
}
inline bool Interactable::steeringJointUnlocked(const Joint &j) const { return call<bool>("getSteeringJointUnlocked", j); }
inline void Interactable::setSteeringJointLeftAngleLimit(const Joint &j, double v) const {
    call("setSteeringJointLeftAngleLimit", j, v);
}
inline void Interactable::setSteeringJointRightAngleLimit(const Joint &j, double v) const {
    call("setSteeringJointRightAngleLimit", j, v);
}
inline void Interactable::setSteeringJointLeftAngleSpeed(const Joint &j, double v) const {
    call("setSteeringJointLeftAngleSpeed", j, v);
}
inline void Interactable::setSteeringJointRightAngleSpeed(const Joint &j, double v) const {
    call("setSteeringJointRightAngleSpeed", j, v);
}
inline void Interactable::setSteeringJointUnlocked(const Joint &j, bool unlocked) const {
    call("setSteeringJointUnlocked", j, unlocked);
}

inline Vector<Joint> Shape::multiShapeJoints() const { return call<Vector<Joint>>("getMultiShapeJoints"); }
inline Joint Shape::createJoint(const Uuid &uuid, Vec3 localPosition, Vec3 direction) const {
    return call<Joint>("createJoint", uuid, localPosition, direction);
}
inline Vector<Joint> Body::creationJoints() const { return call<Vector<Joint>>("getCreationJoints"); }

inline Player Character::player() const { return call<Player>("getPlayer"); }
inline World Character::world() const { return call<World>("getWorld"); }
inline void Character::applyImpulse(Vec3 impulse) const {
    ATL_GLOBAL("sm.physics.applyImpulse").call<void>(*this, impulse);
}
inline Interactable Character::lockingInteractable() const { return call<Interactable>("getLockingInteractable"); }
inline bool Character::setLockingInteractable(const Interactable &i) const {
    return call<bool>("setLockingInteractable", i);
}
inline Harvestable Character::lockingHarvestable() const { return call<Harvestable>("getLockingHarvestable"); }
inline bool Character::setLockingHarvestable(const Harvestable &h) const { return call<bool>("setLockingHarvestable", h); }

inline Character Harvestable::seatCharacter() const { return call<Character>("getSeatCharacter"); }
inline void Harvestable::setSeatCharacter(const Character &c) const { call("setSeatCharacter", c); }

inline Container Player::inventory() const { return call<Container>("getInventory"); }
inline Container Player::hotbar() const { return call<Container>("getHotbar"); }
inline Container Player::carry() const { return call<Container>("getCarry"); }

/// The handle from World::loadCellWithHandle; the cell stays loaded until released.
class LoadCellHandle : public atl::Object {
public:
    ATL_OBJECT(LoadCellHandle)
    /// [server] Releases the cell; returns true if it was held.
    bool release() const { return call<bool>("release"); }
};

namespace detail {
/// Binds a cell-loaded callback, or returns nil when none is given.
inline Optional<String> cellCallback(atl::Function<void(int, int)> fn) {
    if (!fn) return atl::none;
    return callbackName([fn](const Value &a) { fn(a[2].as<int>(), a[3].as<int>()); });
}
} // namespace detail

inline void World::loadCell(int x, int y, const Player &player, atl::Function<void(int, int)> onLoaded) const {
    call("loadCell", x, y, player, detail::cellCallback(atl::move(onLoaded)));
}
inline LoadCellHandle World::loadCellWithHandle(int x, int y, atl::Function<void(int, int)> onLoaded) const {
    return call<LoadCellHandle>("loadCellWithHandle", x, y, detail::cellCallback(atl::move(onLoaded)));
}
inline LoadCellHandle World::loadNavMeshWithHandle(int x, int y, atl::Function<void(int, int)> onLoaded) const {
    return call<LoadCellHandle>("loadNavMeshWithHandle", x, y, detail::cellCallback(atl::move(onLoaded)));
}

/// A player's or non-player lift (Lua Lift).
class Lift : public atl::Object {
public:
    ATL_OBJECT(Lift)

    /// The lift's id.
    int id() const { return call<int>("getId"); }
    /// Its height level.
    int level() const { return call<int>("getLevel"); }
    /// Its position.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    /// True if it carries bodies.
    bool hasBodies() const { return call<bool>("hasBodies"); }
    /// [server] Removes the lift.
    void destroy() const { call("destroy"); }
};

inline Lift Body::lift() const { return ATL_GLOBAL("sm.body.getLift").call<Lift>(*this); }

/// A two-opening portal between (or within) worlds. All [server].
class Portal : public atl::Object {
public:
    ATL_OBJECT(Portal)

    /// The portal's id.
    int id() const { return call<int>("getId"); }
    /// [server] True if opening A / B is placed.
    bool hasOpeningA() const { return call<bool>("hasOpeningA"); }
    bool hasOpeningB() const { return call<bool>("hasOpeningB"); }
    /// [server] Places opening A / B.
    void setOpeningA(Vec3 position, Quat rotation, const World &world = {}) const {
        call("setOpeningA", position, rotation, world);
    }
    void setOpeningB(Vec3 position, Quat rotation, const World &world = {}) const {
        call("setOpeningB", position, rotation, world);
    }
    /// [server] Positions, rotations and worlds of the two openings.
    Vec3 positionA() const { return call<Vec3>("getPositionA"); }
    Vec3 positionB() const { return call<Vec3>("getPositionB"); }
    Quat rotationA() const { return call<Quat>("getRotationA"); }
    Quat rotationB() const { return call<Quat>("getRotationB"); }
    World worldA() const { return call<World>("getWorldA"); }
    World worldB() const { return call<World>("getWorldB"); }
    /// [server] Characters and bodies in each opening.
    Vector<Target> contentsA() const;
    Vector<Target> contentsB() const;
    /// [server] Moves what's in one opening to the other (filter: sm.areaTrigger.filter).
    bool transferAToB(Optional<int> filter = atl::none) const { return call<bool>("transferAToB", filter); }
    bool transferBToA(Optional<int> filter = atl::none) const { return call<bool>("transferBToA", filter); }
    /// [server] Map markers: offsets, and whether each direction shows one.
    void setAMarkerOffset(Vec3 offset) const { call("setAMarkerOffset", offset); }
    void setBMarkerOffset(Vec3 offset) const { call("setBMarkerOffset", offset); }
    void setAToBMarkerAllowed(bool allowed) const { call("setAToBMarkerAllowed", allowed); }
    void setBToAMarkerAllowed(bool allowed) const { call("setBToAMarkerAllowed", allowed); }
};

/// Server-side save data of a script (ScriptClass::storage()). All [server].
class Storage : public atl::Object {
public:
    ATL_OBJECT(Storage)
    /// [server] The saved data, or nil.
    Value load() const { return call<Value>("load"); }
    /// [server] Saves data for the next time the object loads.
    template <class T> void save(const T &data) const { call("save", data); }
};

/// A value that may be one of several object types (a collision's "other",
/// a projectile's shooter, ...). Test with is<T>(), convert with as<T>().
class Target : public atl::Object {
public:
    ATL_OBJECT(Target)

    /// Lua's type(): "Shape", "Character", "Player", "Harvestable", "Unit", ...
    String kind() const { return v_.isNil() ? String("nil") : ATL_GLOBAL("type").call<String>(v_); }
    /// True if the value is a T.
    template <class T> bool is() const;
    /// The value as a T.
    template <class T> T as() const { return T(v_); }
};

namespace detail {
/// The Lua type() name of each object type, for Target::is.
template <class T> inline constexpr const char *typeName = nullptr;
template <> inline constexpr const char *typeName<Shape> = "Shape";
template <> inline constexpr const char *typeName<Body> = "Body";
template <> inline constexpr const char *typeName<Interactable> = "Interactable";
template <> inline constexpr const char *typeName<Character> = "Character";
template <> inline constexpr const char *typeName<Player> = "Player";
template <> inline constexpr const char *typeName<Harvestable> = "Harvestable";
template <> inline constexpr const char *typeName<Joint> = "Joint";
template <> inline constexpr const char *typeName<Tool> = "Tool";
} // namespace detail

template <class T> bool Target::is() const {
    static_assert(detail::typeName<T> != nullptr, "Target::is<T>: unsupported type");
    return kind() == StringView(detail::typeName<T>);
}

/// The AI driving a creature (Lua Unit). Most calls are [server].
class Unit : public atl::Object {
public:
    ATL_OBJECT(Unit)

    /// [server] The unit's id.
    int id() const { return call<int>("getId"); }
    /// [server] The character it controls.
    Character character() const { return call<Character>("getCharacter"); }
    /// [server] The current facing / movement direction.
    Vec3 facingDirection() const { return call<Vec3>("getCurrentFacingDirection"); }
    Vec3 movementDirection() const { return call<Vec3>("getCurrentMovementDirection"); }
    /// [server] Sets the direction to face / move in.
    void setFacingDirection(Vec3 d) const { call("setFacingDirection", d); }
    void setMovementDirection(Vec3 d) const { call("setMovementDirection", d); }
    /// [server] Sets how to move: "stand", "walk", "sprint", "crouch", ...
    void setMovementType(StringView type) const { call("setMovementType", type); }
    /// [server] Requests a jump / crouch.
    void setWantsJump(bool jump) const { call("setWantsJump", jump); }
    void setWantsCrouch(bool crouch) const { call("setWantsCrouch", crouch); }
    /// [server] Configures the obstacle-sensing rays used for movement.
    void setWhiskerData(int count, double maxAngle, double startLength, double endLength) const {
        call("setWhiskerData", count, maxAngle, startLength, endLength);
    }
    /// [server] Scales how well the unit hears noise.
    void setHearingData(double noiseScale) const { call("setHearingData", noiseScale); }
    /// [server] Fires client_onEvent on the unit's character.
    void sendCharacterEvent(StringView event) const { call("sendCharacterEvent", event); }
    /// [server] Data other scripts can read, and setting it.
    Value publicData() const { return call<Value>("getPublicData"); }
    void setPublicData(const Value &t) const { call("setPublicData", t); }
    /// A container of the unit by index.
    Container container(int index = 0) const { return call<Container>("getContainer", index); }
    /// [server] Adds a container of `size` slots.
    Container addContainer(int index, int size, Optional<int> stackSize = atl::none) const {
        return call<Container>("addContainer", index, size, stackSize);
    }
    /// [server] Removes a container.
    void removeContainer(int index) const { call("removeContainer", index); }
    /// [server] Creates a built-in AI behaviour by name (see AiState).
    AiState createState(StringView name) const;
    /// [server] Destroys the unit.
    void destroy() const { call("destroy"); }
};

/// A built-in AI behaviour from Unit::createState. Drive it from server_onUnitUpdate. All [server].
class AiState : public atl::Object {
public:
    ATL_OBJECT(AiState)

    /// [server] Starts / stops the behaviour.
    void start() const { call("start"); }
    void stop() const { call("stop"); }
    /// [server] Advances the behaviour; call from the matching unit callback.
    void onFixedUpdate(double dt) const { call("onFixedUpdate", dt); }
    void onUnitUpdate(double dt) const { call("onUnitUpdate", dt); }
    /// Whether the behaviour has finished, and why.
    struct Done {
        bool done = false;
        String reason;
        explicit operator bool() const { return done; }
    };
    /// [server] Whether it's done, and why (e.g. "finished" / "failed").
    Done isDone() const {
        auto r = v_.methodAll("isDone");
        return {r.size() > 0 && r[0].truthy(), r.size() > 1 ? r[1].toString() : String()};
    }
    /// [server] What the state wants the unit to do; apply it with the Unit setters.
    Vec3 facingDirection() const { return call<Vec3>("getFacingDirection"); }
    Vec3 movementDirection() const { return call<Vec3>("getMovementDirection"); }
    String movementType() const { return call<String>("getMovementType"); }
    bool wantsJump() const { return call<bool>("getWantsJump"); }
    bool wantsCrouch() const { return call<bool>("getWantsCrouch"); }
};

inline AiState Unit::createState(StringView name) const { return call<AiState>("createState", name); }
inline Unit Character::unit() const { return call<Unit>("getUnit"); }

/// A navigation node for sm.pathfinder (pathNodes::create). All [server].
class PathNode : public atl::Object {
public:
    ATL_OBJECT(PathNode)

    /// [server] The node's position.
    Vec3 position() const { return call<Vec3>("getPosition"); }
    /// [server] Links this node to another.
    void connect(const PathNode &to) const { call("connect", to); }
    /// [server] Removes the node.
    void destroy() const { call("destroy"); }
};

/// A scriptable object: a script with no body in the world (Lua ScriptableObject).
class ScriptableObject : public atl::Object {
public:
    ATL_OBJECT(ScriptableObject)

    /// The object's id.
    int id() const { return call<int>("getId"); }
    /// The world it's in.
    World world() const { return call<World>("getWorld"); }
    /// The `params` it was created with.
    Value data() const { return call<Value>("getData"); }
    /// [server] Data other server scripts can read.
    Value publicData() const { return call<Value>("getPublicData"); }
    /// [server] Sets data other server scripts can read.
    void setPublicData(const Value &t) const { call("setPublicData", t); }
    /// [client] Data other client scripts can read.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    /// [client] Sets data other client scripts can read.
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }
    /// [server] Destroys the object.
    void destroy() const { call("destroy"); }
};

/// A scriptable object that only exists on one client (clientScriptableObjects::create). All [client].
class ClientScriptableObject : public atl::Object {
public:
    ATL_OBJECT(ClientScriptableObject)

    /// The object's id.
    int id() const { return call<int>("getId"); }
    /// The world it's in.
    World world() const { return call<World>("getWorld"); }
    /// The `params` it was created with.
    Value data() const { return call<Value>("getData"); }
    /// Data other client scripts can read, and setting it.
    Value clientPublicData() const { return call<Value>("getClientPublicData"); }
    void setClientPublicData(const Value &t) const { call("setClientPublicData", t); }
    /// Destroys the object.
    void destroy() const { call("destroy"); }
};

inline Vector<Target> Portal::contentsA() const { return call<Vector<Target>>("getContentsA"); }
inline Vector<Target> Portal::contentsB() const { return call<Vector<Target>>("getContentsB"); }

namespace detail {
template <> inline constexpr const char *typeName<Unit> = "Unit";
template <> inline constexpr const char *typeName<ScriptableObject> = "ScriptableObject";
template <> inline constexpr const char *typeName<ClientScriptableObject> = "ClientScriptableObject";
template <> inline constexpr const char *typeName<Lift> = "Lift";
template <> inline constexpr const char *typeName<Portal> = "Portal";
template <> inline constexpr const char *typeName<World> = "World";
template <> inline constexpr const char *typeName<Container> = "Container";
template <> inline constexpr const char *typeName<PathNode> = "PathNode";
} // namespace detail

/// A projectile hit, as passed to *_onProjectile callbacks.
struct ProjectileHit {
    Vec3 position;
    double airTime = 0;
    Vec3 velocity;
    String projectile;
    Target shooter;
    int damage = 0;
    Value customData;
    Vec3 normal;
    Uuid uuid;
    double mass = 0;

    /// Builds the struct from callback arguments starting at index i.
    static ProjectileHit fromArgs(const Value &a, int i) {
        return {a[i].as<Vec3>(),       a[i + 1].toNumber(),
                a[i + 2].as<Vec3>(),   a[i + 3].toString(),
                a[i + 4].as<Target>(), static_cast<int>(a[i + 5].toNumber()),
                a[i + 6],              a[i + 7].as<Vec3>(),
                a[i + 8].as<Uuid>(),   a[i + 9].toNumber()};
    }
};

/// A melee hit, as passed to *_onMelee callbacks.
struct MeleeHit {
    Vec3 position;
    Target attacker;
    int damage = 0;
    double power = 0;
    Vec3 direction;
    Vec3 normal;

    /// Builds the struct from callback arguments starting at index i.
    static MeleeHit fromArgs(const Value &a, int i) {
        return {a[i].as<Vec3>(), a[i + 1].as<Target>(), static_cast<int>(a[i + 2].toNumber()),
                a[i + 3].toNumber(), a[i + 4].as<Vec3>(), a[i + 5].as<Vec3>()};
    }
};

/// A collision, as passed to *_onCollision callbacks.
struct CollisionHit {
    Target other;
    Vec3 position;
    Vec3 selfPointVelocity;
    Vec3 otherPointVelocity;
    Vec3 normal;

    /// Builds the struct from callback arguments starting at index i.
    static CollisionHit fromArgs(const Value &a, int i) {
        return {a[i].as<Target>(), a[i + 1].as<Vec3>(), a[i + 2].as<Vec3>(), a[i + 3].as<Vec3>(), a[i + 4].as<Vec3>()};
    }
};

/// A projectile hit as passed to WorldClass callbacks, with the object that was hit.
struct WorldProjectileHit : ProjectileHit {
    Target target;
    /// Builds the struct from callback arguments starting at index i (server calls carry customData).
    static WorldProjectileHit fromArgs(const Value &a, int i) {
        bool server = a.number("n") - (i - 1) >= 10;
        WorldProjectileHit h;
        h.position = a[i].as<Vec3>();
        h.airTime = a[i + 1].toNumber();
        h.velocity = a[i + 2].as<Vec3>();
        h.projectile = a[i + 3].toString();
        h.shooter = a[i + 4].as<Target>();
        h.damage = static_cast<int>(a[i + 5].toNumber());
        int j = i + 6;
        if (server) h.customData = a[j++];
        h.normal = a[j].as<Vec3>();
        h.target = a[j + 1].as<Target>();
        h.uuid = a[j + 2].as<Uuid>();
        return h;
    }
};

/// A melee hit as passed to WorldClass callbacks, with the object that was hit.
struct WorldMeleeHit : MeleeHit {
    Target target;
    /// Builds the struct from callback arguments starting at index i.
    static WorldMeleeHit fromArgs(const Value &a, int i) {
        WorldMeleeHit h;
        h.position = a[i].as<Vec3>();
        h.attacker = a[i + 1].as<Target>();
        h.target = a[i + 2].as<Target>();
        h.damage = static_cast<int>(a[i + 3].toNumber());
        h.power = a[i + 4].toNumber();
        h.direction = a[i + 5].as<Vec3>();
        h.normal = a[i + 6].as<Vec3>();
        return h;
    }
};

/// A collision between two objects, as passed to WorldClass callbacks.
struct WorldCollision {
    Target a, b;
    Vec3 position;
    Vec3 pointVelocityA, pointVelocityB;
    Vec3 normal;

    /// Builds the struct from callback arguments starting at index i.
    static WorldCollision fromArgs(const Value &v, int i) {
        return {v[i].as<Target>(),     v[i + 1].as<Target>(), v[i + 2].as<Vec3>(),
                v[i + 3].as<Vec3>(),   v[i + 4].as<Vec3>(),   v[i + 5].as<Vec3>()};
    }
};

/// True when running on the server side.
inline bool isServer() { return ATL_GLOBAL("sm.isServerMode").call<bool>(); }
/// True when this game instance hosts the session.
inline bool isHost() { return ATL_GLOBAL("sm.isHost").truthy(); }

/// Writing to the game log. `fmt` uses "{}" placeholders, as atl::format.
namespace log {
/// Logs an info line.
template <class... A> void info(StringView fmt, const A &...args) {
    ATL_GLOBAL("sm.log.info").call<void>(atl::format(fmt, args...));
}
/// Logs a warning.
template <class... A> void warn(StringView fmt, const A &...args) {
    ATL_GLOBAL("sm.log.warning").call<void>(atl::format(fmt, args...));
}
/// Logs an error.
template <class... A> void error(StringView fmt, const A &...args) {
    ATL_GLOBAL("sm.log.error").call<void>(atl::format(fmt, args...));
}
}

/// Game state and settings (sm.game).
namespace game {
/// The server's tick counter.
inline int serverTick() { return ATL_GLOBAL("sm.game.getServerTick").call<int>(); }
/// The current tick (40 per second).
inline int currentTick() { return ATL_GLOBAL("sm.game.getCurrentTick").call<int>(); }
/// The time of day, 0..1, where 0.5 is noon.
inline double timeOfDay() { return ATL_GLOBAL("sm.game.getTimeOfDay").call<double>(); }
/// [client] Sets the time of day.
inline void setTimeOfDay(double t) { ATL_GLOBAL("sm.game.setTimeOfDay").call<void>(t); }
/// The game difficulty.
inline int difficulty() { return ATL_GLOBAL("sm.game.getDifficulty").call<int>(); }

// Game rule switches. Reading works anywhere; changing them is server-only.

/// Whether creature aggression is enabled.
inline bool aggroEnabled() { return ATL_GLOBAL("sm.game.getEnableAggro").call<bool>(); }
/// [server] Enables or disables creature aggression.
inline void setAggroEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableAggro").call<void>(on); }
/// Whether ammo consumption is enabled.
inline bool ammoConsumptionEnabled() { return ATL_GLOBAL("sm.game.getEnableAmmoConsumption").call<bool>(); }
/// [server] Enables or disables ammo consumption.
inline void setAmmoConsumptionEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableAmmoConsumption").call<void>(on); }
/// Whether fuel consumption is enabled.
inline bool fuelConsumptionEnabled() { return ATL_GLOBAL("sm.game.getEnableFuelConsumption").call<bool>(); }
/// [server] Enables or disables fuel consumption.
inline void setFuelConsumptionEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableFuelConsumption").call<void>(on); }
/// Whether build restrictions are enabled.
inline bool restrictionsEnabled() { return ATL_GLOBAL("sm.game.getEnableRestrictions").call<bool>(); }
/// [server] Enables or disables build restrictions.
inline void setRestrictionsEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableRestrictions").call<void>(on); }
/// Whether upgrades are enabled.
inline bool upgradeEnabled() { return ATL_GLOBAL("sm.game.getEnableUpgrade").call<bool>(); }
/// [server] Enables or disables upgrades.
inline void setUpgradeEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableUpgrade").call<void>(on); }
/// Whether recipes are enabled.
inline bool recipesEnabled() { return ATL_GLOBAL("sm.game.getRecipesEnabled").call<bool>(); }
/// [server] Enables or disables recipes.
inline void setRecipesEnabled(bool on) { ATL_GLOBAL("sm.game.setEnableRecipes").call<void>(on); }
/// Whether the limited inventory is enabled.
inline bool limitedInventory() { return ATL_GLOBAL("sm.game.getLimitedInventory").call<bool>(); }
/// [server] Enables or disables the limited inventory.
inline void setLimitedInventory(bool on) { ATL_GLOBAL("sm.game.setLimitedInventory").call<void>(on); }
/// A game setting by name, as a boolean / number / string.
inline bool settingBool(StringView name) { return ATL_GLOBAL("sm.game.getSettingBoolean").call<bool>(name); }
inline double settingNumber(StringView name) { return ATL_GLOBAL("sm.game.getSettingValue").call<double>(name); }
inline String settingString(StringView name) { return ATL_GLOBAL("sm.game.getSettingString").call<String>(name); }

/// [server] Kicks a player.
inline void kick(const Player &p) { ATL_GLOBAL("sm.game.kickPlayer").call<void>(p); }
/// [server] Bans a player.
inline void ban(const Player &p) { ATL_GLOBAL("sm.game.banPlayer").call<void>(p); }
/// [server] Holds off autosaving while something (named `reason`) is mid-change.
inline void pauseSaving(StringView reason, int ticks) { ATL_GLOBAL("sm.game.pauseSaving").call<void>(reason, ticks); }
/// [server] Allows autosaving again.
inline void resumeSaving(StringView reason) { ATL_GLOBAL("sm.game.resumeSaving").call<void>(reason); }
/// Exits to the main menu.
inline void exitToMenu() { ATL_GLOBAL("sm.game.exitToMenu").call<void>(); }
/// Exits to the main menu and plays the end credits.
inline void exitToMenuWithEndCredits() { ATL_GLOBAL("sm.game.exitToMenuWithEndCredits").call<void>(); }
/// [client] The tutorials the user has seen (a table you define).
inline Value loadWatchedTutorials() { return ATL_GLOBAL("sm.game.loadWatchedTutorials").call(); }
/// [client] Saves the tutorials the user has seen.
inline void saveWatchedTutorials(const Value &watched) { ATL_GLOBAL("sm.game.saveWatchedTutorials").call<void>(watched); }
} // namespace game

namespace gui {
/// Posts a chat message.
inline void chat(StringView message) { ATL_GLOBAL("sm.gui.chatMessage").call<void>(message); }
/// Shows centered alert text for `seconds`, optionally after any queued alerts.
inline void alert(StringView text, double seconds = 4, bool queued = false) {
    ATL_GLOBAL("sm.gui.displayAlertText").call<void>(text, seconds, queued);
}
/// The key bound to an input action (e.g. "Use"), formatted for interaction text.
inline String keyBinding(StringView action, bool colored = true) {
    return ATL_GLOBAL("sm.gui.getKeyBinding").call<String>(action, colored);
}
/// Sets the interaction text: "[key] label", e.g. gui::interaction("Use", "Toggle").
inline void interaction(StringView action, StringView label) {
    ATL_GLOBAL("sm.gui.setInteractionText").call<void>("", keyBinding(action), label);
}
/// Sets the interaction text from raw parts (sm.gui.setInteractionText).
inline void setInteractionText(StringView text1, StringView binding1 = {}, StringView text2 = {},
                               StringView binding2 = {}, StringView text3 = {}) {
    ATL_GLOBAL("sm.gui.setInteractionText").call<void>(text1, binding1, text2, binding2, text3);
}
} // namespace gui

/// Sounds (sm.audio).
namespace audio {
/// Plays a sound, at a position or globally.
inline void play(StringView sound, Optional<Vec3> position = atl::none) {
    ATL_GLOBAL("sm.audio.play").call<void>(sound, position);
}
/// [client] Reads / writes an FMOD global parameter.
inline double globalParameter(StringView name) { return ATL_GLOBAL("sm.audio.getGlobalParameter").call<double>(name); }
inline void setGlobalParameter(StringView name, double value) {
    ATL_GLOBAL("sm.audio.setGlobalParameter").call<void>(name, value);
}
} // namespace audio

/// Effects (sm.effect).
namespace effect {
/// Options for effect::play.
struct PlayOptions {
    Optional<Vec3> velocity;
    Optional<Quat> rotation;
    Optional<Vec3> scale;
    Value parameters;
};
/// Plays a one-shot effect at a position.
inline void play(StringView name, Vec3 position, const PlayOptions &o = {}) {
    ATL_GLOBAL("sm.effect.playEffect").call<void>(name, position, o.velocity, o.rotation, o.scale, o.parameters);
}
/// Creates an effect you control (see Effect).
inline Effect create(StringView name) { return ATL_GLOBAL("sm.effect.createEffect").call<Effect>(name); }
/// Creates an effect attached to a host, optionally to a bone.
template <class Host> Effect createOn(StringView name, const Host &host, StringView bone = {}) {
    if (bone.empty()) return ATL_GLOBAL("sm.effect.createEffect").call<Effect>(name, host);
    return ATL_GLOBAL("sm.effect.createEffect").call<Effect>(name, host, bone);
}
/// [client] Creates a screen-space, first-person or sky effect.
inline Effect create2D(StringView name) { return ATL_GLOBAL("sm.effect.createEffect2D").call<Effect>(name); }
inline Effect createFirstPerson(StringView name) { return ATL_GLOBAL("sm.effect.createEffectFirstPerson").call<Effect>(name); }
inline Effect createSky(StringView name) { return ATL_GLOBAL("sm.effect.createEffectSky").call<Effect>(name); }
/// [client] The radius of influence of `name` with these parameters.
inline double estimateSize(StringView name, const Value &parameters = Value::table()) {
    return ATL_GLOBAL("sm.effect.estimateSize").call<double>(name, parameters);
}
/// Options for effect::playHosted.
struct HostedOptions {
    StringView bone;
    Value parameters;
    Optional<int> axis;
    Optional<double> startTime;
    Optional<Vec3> offsetPosition;
    Optional<Quat> offsetRotation;
    Optional<Vec3> scale;
};
/// [client] A fire-and-forget effect that follows `host` (Shape, Interactable, Character or Harvestable).
template <class Host> void playHosted(StringView name, const Host &host, const HostedOptions &o = {}) {
    Optional<StringView> bone;
    if (!o.bone.empty()) bone = o.bone;
    ATL_GLOBAL("sm.effect.playHostedEffect")
        .call<void>(name, host, bone, o.parameters, o.axis, o.startTime, o.offsetPosition, o.offsetRotation, o.scale);
}
} // namespace effect

/// Physics queries and forces (sm.physics).
namespace physics {
/// What a raycast hit. `type` is "body", "character", "terrainSurface", "areaTrigger", ...
/// point/normal are in world space; pointLocal/normalLocal relative to what was hit.
struct RaycastHit {
    String type;
    Vec3 point;
    Vec3 normal;
    Vec3 pointLocal; 
    Vec3 normalLocal;
    Vec3 origin;
    Vec3 direction;
    double fraction = 0;
    Value raw;

    /// True if the hit type is t.
    bool is(StringView t) const { return type == t; }
    /// The object that was hit, when the type matches.
    Shape shape() const { return raw.method<Shape>("getShape"); }
    Body body() const { return raw.method<Body>("getBody"); }
    Character character() const { return raw.method<Character>("getCharacter"); }
    Harvestable harvestable() const { return raw.method<Harvestable>("getHarvestable"); }
    Joint joint() const { return raw.method<Joint>("getJoint"); }
    AreaTrigger areaTrigger() const;
    /// A lift hit, and whether its top was hit.
    struct LiftHit {
        Lift lift;
        bool isTop = false;
    };
    /// Reads a lift hit.
    LiftHit lift() const {
        auto r = raw.methodAll("getLiftData");
        return {r.size() > 0 ? r[0].as<Lift>() : Lift(), r.size() > 1 && r[1].truthy()};
    }
    /// The material name of a hit terrain asset.
    String terrainAssetMaterial() const { return raw.method<String>("getTerrainAssetMaterialName"); }
};

/// Optional raycast settings: a body to ignore and an sm.physics.filter mask.
struct RaycastOptions {
    Body ignore;
    Optional<int> mask;
};
/// Converts the engine's (hit, result) pair to a RaycastHit; none on a miss.
inline Optional<RaycastHit> toHit(const Vector<Value> &r) {
    if (r.size() < 2 || !r[0].truthy()) return atl::none;
    const Value &res = r[1];
    RaycastHit hit;
    hit.type = res.get<String>("type");
    hit.point = res.get<Vec3>("pointWorld");
    hit.normal = res.get<Vec3>("normalWorld");
    hit.pointLocal = res.get<Vec3>("pointLocal");
    hit.normalLocal = res.get<Vec3>("normalLocal");
    hit.origin = res.get<Vec3>("originWorld");
    hit.direction = res.get<Vec3>("directionWorld");
    hit.fraction = res.number("fraction");
    hit.raw = res;
    return hit;
}

/// Casts a ray from `from` to `to`; none on a miss.
inline Optional<RaycastHit> raycast(Vec3 from, Vec3 to, const RaycastOptions &o = {}) {
    return toHit(ATL_GLOBAL("sm.physics.raycast").callAll(from, to, o.ignore, o.mask));
}
/// Casts a ray that only hits `target`.
inline Optional<RaycastHit> raycastTarget(Vec3 from, Vec3 to, const Body &target) {
    return toHit(ATL_GLOBAL("sm.physics.raycastTarget").callAll(from, to, target));
}
/// Casts a sphere / capsule along a line.
inline Optional<RaycastHit> spherecast(Vec3 from, Vec3 to, double radius, const RaycastOptions &o = {}) {
    return toHit(ATL_GLOBAL("sm.physics.spherecast").callAll(from, to, radius, o.ignore, o.mask));
}
inline Optional<RaycastHit> capsulecast(Vec3 from, Vec3 to, double radius, double height, const RaycastOptions &o = {}) {
    return toHit(ATL_GLOBAL("sm.physics.capsulecast").callAll(from, to, radius, height, o.ignore, o.mask));
}
/// What overlaps a volume.
struct Contacts {
    Vector<Body> bodies;
    Vector<Character> characters;
    Vector<Harvestable> harvestables;
    Value raw;
};
/// Reads a contacts table.
inline Contacts toContacts(const Value &t) {
    return {t.get<Vector<Body>>("bodies"), t.get<Vector<Character>>("characters"),
            t.get<Vector<Harvestable>>("harvestables"), t};
}
/// Everything overlapping a sphere / box.
inline Contacts sphereContacts(Vec3 center, double radius, Optional<int> mask = atl::none) {
    return toContacts(ATL_GLOBAL("sm.physics.getSphereContacts").call(center, radius, atl::nil, mask));
}
inline Contacts boxContacts(Vec3 center, Quat rotation, Vec3 halfExtents, const World &world, Optional<int> mask = atl::none) {
    return toContacts(ATL_GLOBAL("sm.physics.getBoxContacts").call(center, rotation, halfExtents, world, mask));
}
/// Shapes overlapping a sphere / box.
inline Vector<Shape> shapesInSphere(Vec3 center, double radius, const World &world) {
    return ATL_GLOBAL("sm.physics.getShapeContactsInSphere").call<Vector<Shape>>(center, radius, world);
}
inline Vector<Shape> shapesInBox(Vec3 center, Quat rotation, Vec3 halfExtents, const World &world) {
    return ATL_GLOBAL("sm.physics.getShapeContactsInBox").call<Vector<Shape>>(center, rotation, halfExtents, world);
}
/// Whether anything overlaps a sphere, and how many things.
inline bool sphereHasContact(Vec3 center, double radius, bool includeTerrain = true, bool countWater = false) {
    return ATL_GLOBAL("sm.physics.sphereHasContact").call<bool>(center, radius, includeTerrain, countWater);
}
inline int sphereContactCount(Vec3 center, double radius, bool includeTerrain = true, bool countWater = false) {
    return ATL_GLOBAL("sm.physics.sphereContactCount").call<int>(center, radius, includeTerrain, countWater);
}
/// Whether anything overlaps a capsule, and how many things.
inline bool capsuleHasContact(Vec3 from, Vec3 to, double radius, Optional<int> mask = atl::none) {
    return ATL_GLOBAL("sm.physics.capsuleHasContact").call<bool>(from, to, radius, mask);
}
inline int capsuleContactCount(Vec3 from, Vec3 to, double radius, Optional<int> mask = atl::none) {
    return ATL_GLOBAL("sm.physics.capsuleContactCount").call<int>(from, to, radius, mask);
}
/// A cheap ray: just the fraction (0..1) of `direction` travelled before a hit.
inline Optional<double> distanceRaycast(Vec3 start, Vec3 direction) {
    auto r = ATL_GLOBAL("sm.physics.distanceRaycast").callAll(start, direction);
    if (r.size() < 2 || !r[0].truthy()) return atl::none;
    return r[1].toNumber();
}

/// One cast of a multicast batch.
struct Cast {
    enum Kind { Ray, Sphere } kind = Ray;
    Vec3 from, to;
    double radius = 0;
    Optional<int> mask;
    Vector<Uuid> ignoreUuids;

    /// A ray / sphere cast.
    static Cast ray(Vec3 from, Vec3 to, Optional<int> mask = atl::none) { return {Ray, from, to, 0, mask, {}}; }
    static Cast sphere(Vec3 from, Vec3 to, double radius, Optional<int> mask = atl::none) {
        return {Sphere, from, to, radius, mask, {}};
    }
};
/// Runs every cast in one engine call; results are in the same order.
inline Vector<Optional<RaycastHit>> multicast(const Vector<Cast> &casts, const World &world = {}) {
    Value list = Value::table();
    for (const Cast &c : casts) {
        Value t = Value::table();
        t.set("type", StringView(c.kind == Cast::Sphere ? "sphere" : "ray"));
        t.set("startPoint", c.from).set("endPoint", c.to);
        if (c.kind == Cast::Sphere) t.set("radius", c.radius);
        if (c.mask) t.set("mask", *c.mask);
        if (!c.ignoreUuids.empty()) t.set("ignoreUuids", c.ignoreUuids);
        list.append(t);
    }
    Value results = ATL_GLOBAL("sm.physics.multicast").call(list, world);
    Vector<Optional<RaycastHit>> out;
    if (!results.is(atl::Type::Table)) return out;
    for (int i = 1, n = results.length(); i <= n; i++) {
        Value pair = results[i];
        Vector<Value> r;
        r.push(pair[1]);
        r.push(pair[2]);
        out.push(toHit(r));
    }
    return out;
}

/// True if the point / sphere is in liquid.
inline bool isPointInLiquid(Vec3 point) { return ATL_GLOBAL("sm.physics.isPointInLiquid").call<bool>(point); }
inline bool isSphereInLiquid(Vec3 center, double radius) {
    return ATL_GLOBAL("sm.physics.isSphereHittingLiquid").call<bool>(center, atl::nil, radius);
}
/// The ground material at a point.
inline String groundMaterial(Vec3 point) { return ATL_GLOBAL("sm.physics.getGroundMaterial").call<String>(point); }
/// A physics material's id by name.
inline int materialId(StringView material) { return ATL_GLOBAL("sm.physics.getMaterialId").call<int>(material); }

/// A raycast filter value by name (sm.physics.filter[name]).
inline int filter(StringView name) { return ATL_GLOBAL("sm.physics.filter")[name].as<int>(); }

/// [server] The gravity strength.
inline double gravity() { return ATL_GLOBAL("sm.physics.getGravity").call<double>(); }
/// [server] Sets the gravity strength.
inline void setGravity(double g) { ATL_GLOBAL("sm.physics.setGravity").call<void>(g); }

/// Explosion settings.
struct ExplosionOptions {
    int level = 5;
    double destructionRadius = 0.5;
    double impulseRadius = 2;
    double magnitude = 20;
    Optional<String> effect;
};
/// [server] Creates an explosion.
inline void explode(Vec3 position, const ExplosionOptions &o = {}) {
    ATL_GLOBAL("sm.physics.explode")
        .call<void>(position, o.level, o.destructionRadius, o.impulseRadius, o.magnitude, o.effect);
}
} // namespace physics

/// Players (sm.player).
namespace players {
/// Every connected player.
inline Vector<Player> all() { return ATL_GLOBAL("sm.player.getAllPlayers").call<Vector<Player>>(); }
/// The host player.
inline Player host() { return ATL_GLOBAL("sm.player.getHostPlayer").call<Player>(); }
/// [client] This client's player.
inline Player local() { return ATL_GLOBAL("sm.localPlayer.getPlayer").call<Player>(); }
/// [server] Same as Player::placeLift / removeLift.
inline void placeLift(const Player &p, const Vector<Body> &creation, Vec3 position, int level, int rotation) {
    ATL_GLOBAL("sm.player.placeLift").call<void>(p, creation, position, level, rotation);
}
inline void removeLift(const Player &p) { ATL_GLOBAL("sm.player.removeLift").call<void>(p); }
} // namespace players

/// Creating and inspecting shapes (sm.shape).
namespace shapes {
/// [server] Creates a part.
inline Shape createPart(const Uuid &uuid, Vec3 position, Quat rotation = {}, bool dynamic = true) {
    return ATL_GLOBAL("sm.shape.createPart").call<Shape>(uuid, position, rotation, dynamic);
}
/// [server] Creates a block of `size`.
inline Shape createBlock(const Uuid &uuid, Vec3 size, Vec3 position, Quat rotation = {}, bool dynamic = true) {
    return ATL_GLOBAL("sm.shape.createBlock").call<Shape>(uuid, size, position, rotation, dynamic);
}
/// [server] Creates a wedge of `size` with its corner at `position`.
inline Shape createWedge(const Uuid &uuid, Vec3 size, Vec3 position, Quat rotation = {}, bool dynamic = true,
                         bool forceSpawn = false) {
    return ATL_GLOBAL("sm.shape.createWedge").call<Shape>(uuid, size, position, rotation, dynamic, forceSpawn);
}
/// An item's display name / upper-case display name.
inline String title(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.getShapeTitle").call<String>(uuid); }
inline String upperCaseTitle(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.getShapeUpperCaseTitle").call<String>(uuid); }
/// The color of the shape's type (block, part, ...) in the inventory.
inline Color typeColor(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.getShapeTypeColor").call<Color>(uuid); }
/// True for a harvested item / a stackable item.
inline bool isHarvest(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.getIsHarvest").call<bool>(uuid); }
inline bool isStackable(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.getIsStackable").call<bool>(uuid); }
/// True if a shape with this uuid exists.
inline bool exists(const Uuid &uuid) { return ATL_GLOBAL("sm.shape.uuidExists").call<bool>(uuid); }
/// Shapes within a sphere.
inline Vector<Shape> inSphere(Vec3 center, double radius) {
    return ATL_GLOBAL("sm.shape.shapesInSphere").call<Vector<Shape>>(center, radius);
}
} // namespace shapes

/// Bodies (sm.body).
namespace bodies {
/// [server] Creates an empty body to build on (Body::createBlock / createPart).
inline Body create(Vec3 position, Quat rotation = {}, bool dynamic = false) {
    return ATL_GLOBAL("sm.body.createBody").call<Body>(position, rotation, dynamic);
}
/// Every body, optionally in one world.
inline Vector<Body> all(const World &world = {}) { return ATL_GLOBAL("sm.body.getAllBodies").call<Vector<Body>>(world); }
/// Groups bodies by creation.
inline Vector<Vector<Body>> creations(const Vector<Body> &bodies) {
    return ATL_GLOBAL("sm.body.getCreationsFromBodies").call<Vector<Vector<Body>>>(bodies);
}
} // namespace bodies

/// JSON (sm.json).
namespace json {
/// Parses a JSON string.
inline Value parse(StringView text) { return ATL_GLOBAL("sm.json.parseJsonString").call(text); }
/// Converts a value to JSON.
inline String stringify(const Value &v, bool pretty = false) {
    return ATL_GLOBAL("sm.json.writeJsonString").call<String>(v, pretty);
}
/// Reads a JSON file. Paths use the usual prefixes: "$CONTENT_DATA/...".
inline Value open(StringView path) { return ATL_GLOBAL("sm.json.open").call(path); }
/// True if the file exists.
inline bool exists(StringView path) { return ATL_GLOBAL("sm.json.fileExists").call<bool>(path); }
/// Writes `root` (a table) as JSON. Only paths the game lets mods write, e.g. "$CONTENT_DATA/...".
inline void save(const Value &root, StringView path) { ATL_GLOBAL("sm.json.save").call<void>(root, path); }
} // namespace json

/// [server] AI units (sm.unit).
namespace units {
/// [server] Creates a unit of the character type `uuid`, feet at `position`, facing `yaw` radians.
inline Unit create(const Uuid &uuid, Vec3 position, double yaw = 0, const Value &data = {}) {
    return ATL_GLOBAL("sm.unit.createUnit").call<Unit>(uuid, position, yaw, data);
}
/// [server] Every unit.
inline Vector<Unit> all() { return ATL_GLOBAL("sm.unit.getAllUnits").call<Vector<Unit>>(); }
/// [server] Units within `range` of a position.
inline Vector<Unit> inRange(const World &world, Vec3 position, double range) {
    return ATL_GLOBAL("sm.unit.getUnitsInRange").call<Vector<Unit>>(world, position, range);
}
/// [server] Destroys the unit right away, skipping its death logic.
inline void forceDestroy(const Unit &unit) { ATL_GLOBAL("sm.unit.forceDestroy").call<void>(unit); }
} // namespace units

/// [server] Harvestables (sm.harvestable).
namespace harvestables {
/// [server] Creates a harvestable.
inline Harvestable create(const Uuid &uuid, Vec3 position, Quat rotation = {}) {
    return ATL_GLOBAL("sm.harvestable.createHarvestable").call<Harvestable>(uuid, position, rotation);
}
/// Every harvestable.
inline Vector<Harvestable> all() { return ATL_GLOBAL("sm.harvestable.getAllHarvestables").call<Vector<Harvestable>>(); }
/// The kinematic with this Harvestable::initialHash() (empty if none).
inline Harvestable byInitialHash(double hash) {
    return ATL_GLOBAL("sm.harvestable.getKinematicByInitialHash").call<Harvestable>(hash);
}
} // namespace harvestables

/// Characters (sm.character).
namespace characters {
/// [server] Creates a character for a player in a world.
inline Character create(const Player &player, const World &world, Vec3 position, double yaw = 0, double pitch = 0) {
    return ATL_GLOBAL("sm.character.createCharacter").call<Character>(player, world, position, yaw, pitch);
}
} // namespace characters

/// Scriptable objects (sm.scriptableObject).
namespace scriptableObjects {
/// [server] Creates a scriptable object.
inline ScriptableObject create(const Uuid &uuid, const Value &params = {}) {
    return ATL_GLOBAL("sm.scriptableObject.createScriptableObject").call<ScriptableObject>(uuid, params);
}
} // namespace scriptableObjects

/// Container transactions (sm.container).
namespace container {
/// [server] Runs `body` as one container transaction: collect / spend calls inside it apply
/// together. Returns false if the transaction couldn't start or didn't apply.
template <class F> bool transaction(F body) {
    if (!ATL_GLOBAL("sm.container.beginTransaction").call<bool>()) return false;
    body();
    return ATL_GLOBAL("sm.container.endTransaction").call<bool>();
}
/// [server] Cancels the running transaction.
inline void abortTransaction() { ATL_GLOBAL("sm.container.abortTransaction").call<void>(); }
} // namespace container

/// Game-wide save data (sm.storage).
namespace storage {
/// Saves a value under a key.
template <class T> void save(StringView key, const T &value) { ATL_GLOBAL("sm.storage.save").call<void>(key, value); }
/// Loads a value saved under a key.
inline Value load(StringView key) { return ATL_GLOBAL("sm.storage.load").call(key); }
/// Saves a value and also syncs it to clients.
template <class T> void saveAndSync(StringView key, const T &value) {
    ATL_GLOBAL("sm.storage.saveAndSync").call<void>(key, value);
}
/// The terrain data a world's terrain script saved.
inline Value loadTerrainData(int worldId) { return ATL_GLOBAL("sm.storage.loadTerrainData").call(worldId); }
} // namespace storage

} // namespace sm
