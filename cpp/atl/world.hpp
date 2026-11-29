// Worlds and what's in them: sm.world, sm.portal, sm.cell, sm.event, sm.message,
// sm.creation, sm.construction, sm.lift, sm.garage, sm.pipeGraph, sm.fire,
// sm.compromised, sm.challenge, sm.menuCreation, sm.achievement, sm.tool and
// sm.clientScriptableObject.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm {

/// Creating and finding worlds.
namespace worlds {
/// [server] Creates a world running script class `className` from `scriptPath`, e.g.
/// worlds::create("$CONTENT_DATA/Scripts/World.lua", "World").
inline World create(StringView scriptPath, StringView className, const Value &terrainParams = {},
                    Optional<int> seed = atl::none) {
    return ATL_GLOBAL("sm.world.createWorld").call<World>(scriptPath, className, terrainParams, seed);
}
/// [server] Loads a world created earlier (e.g. one kept in storage).
inline bool load(const World &w) { return ATL_GLOBAL("sm.world.loadWorld").call<bool>(w); }
/// The world the running script is in.
inline World current() { return ATL_GLOBAL("sm.world.getCurrentWorld").call<World>(); }
/// [server] The world of a legacy creative save.
inline World legacyCreativeWorld() { return ATL_GLOBAL("sm.world.getLegacyCreativeWorld").call<World>(); }

/// A region where something changed.
struct DirtySphere {
    Vec3 center;
    double radius = 0;
};
/// Spheres where something changed in the world (optionally only near `position`).
inline Vector<DirtySphere> dirtySpheres(Optional<Vec3> position = atl::none, Optional<double> radius = atl::none) {
    Value t = ATL_GLOBAL("sm.world.getDirtySpheres").call(position, radius);
    Vector<DirtySphere> out;
    if (!t.is(atl::Type::Table)) return out;
    for (int i = 1, n = t.length(); i <= n; i++) out.push({t[i].get<Vec3>("center"), t[i].number("radius")});
    return out;
}
} // namespace worlds

/// [server] Portals between worlds (see sm::Portal).
namespace portals {
/// [server] Creates a portal with the given dimensions.
inline Portal create(Vec3 dimensions) { return ATL_GLOBAL("sm.portal.createPortal").call<Portal>(dimensions); }
/// [server] Destroys a portal.
inline void destroy(const Portal &p) { ATL_GLOBAL("sm.portal.destroy").call<void>(p); }
/// [server] Leaves `portal` for a world created later to find with popWorldHook(name).
inline void addWorldHook(const World &world, StringView name, const Portal &portal) {
    ATL_GLOBAL("sm.portal.addWorldPortalHook").call<void>(world, name, portal);
}
/// [server] Takes the portal left under `name` by addWorldHook.
inline Portal popWorldHook(StringView name, const World &world = {}) {
    return ATL_GLOBAL("sm.portal.popWorldPortalHook").call<Portal>(name, world);
}
/// [server] Moves what is in portal `from` to portal `to`.
inline bool transferBToB(const Portal &from, const Portal &to, Optional<int> filter = atl::none) {
    return ATL_GLOBAL("sm.portal.transferBToB").call<bool>(from, to, filter);
}
/// A portal and the position to walk to.
struct BestPortal {
    Vec3 position;
    Portal portal;
};
/// The portal with the shortest path from `from` (in world `playerWorldId`) to world `targetWorldId`.
inline Optional<BestPortal> findBestToWorld(int playerWorldId, int targetWorldId, Vec3 from) {
    auto r = ATL_GLOBAL("sm.portal.findBestPortalToWorld").callAll(playerWorldId, targetWorldId, from);
    if (r.empty() || r[0].isNil()) return atl::none;
    return BestPortal{r[0].as<Vec3>(), r.size() > 1 ? r[1].as<Portal>() : Portal()};
}
} // namespace portals

/// Contents of a cell, by cell coordinates.
namespace cell {
/// [server] The harvestables in a cell.
inline Vector<Harvestable> harvestables(int x, int y, Optional<int> size = atl::none) {
    return ATL_GLOBAL("sm.cell.getHarvestables").call<Vector<Harvestable>>(x, y, size);
}
/// [server] The harvestables of one uuid in a cell.
inline Vector<Harvestable> harvestablesByUuid(int x, int y, const Uuid &uuid, Optional<int> size = atl::none) {
    return ATL_GLOBAL("sm.cell.getHarvestablesByUuid").call<Vector<Harvestable>>(x, y, uuid, size);
}
/// [server] The interactables of one uuid in a cell.
inline Vector<Interactable> interactablesByUuid(int x, int y, const Uuid &uuid) {
    return ATL_GLOBAL("sm.cell.getInteractablesByUuid").call<Vector<Interactable>>(x, y, uuid);
}
/// [server] The interactables matching any of the uuids.
inline Vector<Interactable> interactablesByAnyUuid(int x, int y, const Vector<Uuid> &uuids) {
    return ATL_GLOBAL("sm.cell.getInteractablesByAnyUuid").call<Vector<Interactable>>(x, y, uuids);
}
/// [server] The interactables with a tag.
inline Vector<Interactable> interactablesByTag(int x, int y, StringView tag) {
    return ATL_GLOBAL("sm.cell.getInteractablesByTag").call<Vector<Interactable>>(x, y, tag);
}
/// [server] The interactables with all of these tags.
inline Vector<Interactable> interactablesByTags(int x, int y, const Vector<String> &tags) {
    return ATL_GLOBAL("sm.cell.getInteractablesByTags").call<Vector<Interactable>>(x, y, tags);
}
/// Terrain nodes with a tag: tables with position, rotation, scale, params, tags.
inline Value nodesByTag(int x, int y, StringView tag, const World &world = {}) {
    return ATL_GLOBAL("sm.cell.getNodesByTag").call(x, y, tag, world);
}
/// Terrain nodes with all of these tags.
inline Value nodesByTags(int x, int y, const Vector<String> &tags, const World &world = {}) {
    return ATL_GLOBAL("sm.cell.getNodesByTags").call(x, y, tags, world);
}
/// The cell's tags.
inline Vector<String> tags(int x, int y, const World &world = {}) {
    return ATL_GLOBAL("sm.cell.getTags").call<Vector<String>>(x, y, world);
}
} // namespace cell

/// Calls method `callback(args)` on another object's script. Network rules apply:
/// a server call reaches the server side, a client call the client side.
/// For a C++ script, `callback` is a name registered with .method<>().
/// Each function returns true if the event was sent.
namespace event {
/// Optional event settings.
struct Options {
    Optional<int> eventType;
    Optional<bool> pauseSave;
};
/// Sends to the game script.
template <class T = atl::Nil> bool toGame(StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToGame").call<bool>(callback, args, o.eventType, o.pauseSave);
}
/// Sends to a world's script.
template <class T = atl::Nil> bool toWorld(const World &w, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToWorld").call<bool>(w, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a player's script.
template <class T = atl::Nil>
bool toPlayer(const Player &p, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToPlayer").call<bool>(p, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a character's script.
template <class T = atl::Nil>
bool toCharacter(const Character &c, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToCharacter").call<bool>(c, callback, args, o.eventType, o.pauseSave);
}
/// Sends to an interactable's script.
template <class T = atl::Nil>
bool toInteractable(const Interactable &i, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToInteractable").call<bool>(i, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a harvestable's script.
template <class T = atl::Nil>
bool toHarvestable(const Harvestable &h, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToHarvestable").call<bool>(h, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a unit's script.
template <class T = atl::Nil> bool toUnit(const Unit &u, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToUnit").call<bool>(u, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a tool's script.
template <class T = atl::Nil> bool toTool(const Tool &t, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToTool").call<bool>(t, callback, args, o.eventType, o.pauseSave);
}
/// Sends to a scriptable object's script.
template <class T = atl::Nil>
bool toScriptableObject(const ScriptableObject &so, StringView callback, const T &args = {}, const Options &o = {}) {
    return ATL_GLOBAL("sm.event.sendToScriptableObject").call<bool>(so, callback, args, o.eventType, o.pauseSave);
}
} // namespace event

/// [server] Publish/subscribe between scripts.
namespace message {
/// [server] Sends `data` to every script subscribed to `key`.
template <class T = atl::Nil> void send(StringView key, const T &data = {}) {
    ATL_GLOBAL("sm.message.send").call<void>(key, data);
}
/// [server] Makes the running script receive every message sent with `key` (engine-defined arguments).
inline void subscribe(StringView key, atl::Function<void(Value args)> fn) {
    ATL_GLOBAL("sm.message.subscribe").call<void>(key, detail::callbackName([fn](const Value &a) { fn(a); }));
}
} // namespace message

/// Importing and exporting blueprints.
namespace creation {
/// Where to place an imported blueprint.
struct ImportOptions {
    Optional<Vec3> position;
    Optional<Quat> rotation;
    /// Keep the blueprint's own transforms.
    Optional<bool> importTransforms;
};
/// [server] Imports a blueprint file into a world, returning its bodies.
inline Vector<Body> importFromFile(const World &world, StringView path, const ImportOptions &o = {},
                                   Optional<bool> indestructible = atl::none) {
    return ATL_GLOBAL("sm.creation.importFromFile")
        .call<Vector<Body>>(world, path, o.position, o.rotation, o.importTransforms, indestructible);
}
/// [server] Imports blueprint JSON into a world, returning its bodies.
inline Vector<Body> importFromString(const World &world, StringView json, const ImportOptions &o = {},
                                     Optional<bool> forceInactive = atl::none) {
    return ATL_GLOBAL("sm.creation.importFromString")
        .call<Vector<Body>>(world, json, o.position, o.rotation, o.importTransforms, forceInactive);
}
/// [server] The creation `body` belongs to, as blueprint JSON / a Lua table.
inline String exportToString(const Body &body, bool exportTransforms = false, bool forceDynamic = false) {
    return ATL_GLOBAL("sm.creation.exportToString").call<String>(body, exportTransforms, forceDynamic);
}
inline Value exportToTable(const Body &body, bool exportTransforms = false, bool forceDynamic = false) {
    return ATL_GLOBAL("sm.creation.exportToTable").call(body, exportTransforms, forceDynamic);
}
/// { [uuid] = quantity } to build a blueprint (from a file path or a blueprint table).
inline Value blueprintCost(StringView path, Optional<int> bodyId = atl::none) {
    return ATL_GLOBAL("sm.creation.getBlueprintCost").call(path, bodyId);
}
inline Value blueprintCost(const Value &blueprint, Optional<int> bodyId = atl::none) {
    return ATL_GLOBAL("sm.creation.getBlueprintCost").call(blueprint, bodyId);
}
/// [server] Builds a multi-shape item at a world position.
inline void buildMultiShape(const Uuid &shape, Vec3 worldPosition, Quat worldRotation,
                            Optional<Vec3> localPosition = atl::none, Optional<Quat> localRotation = atl::none) {
    ATL_GLOBAL("sm.creation.buildMultiShape").call<void>(shape, worldPosition, worldRotation, localPosition, localRotation);
}
} // namespace creation

/// Building blocks onto a Lift, Shape or Joint.
namespace construction {
/// [server] Places a block at a local position on `on`.
template <class On> void buildBlock(const Uuid &uuid, Vec3 localPosition, const On &on) {
    ATL_GLOBAL("sm.construction.buildBlock").call<void>(uuid, localPosition, on);
}
/// True if a block could be placed there.
template <class On> bool validateLocalPosition(const Uuid &uuid, Vec3 localPosition, Vec3 localNormal, const On &on) {
    return ATL_GLOBAL("sm.construction.validateLocalPosition").call<bool>(uuid, localPosition, localNormal, on);
}
} // namespace construction

/// [server] Lifts not owned by a player.
namespace lifts {
/// [server] Creates a lift nobody owns.
inline void createNonPlayer(const World &world, Vec3 position, const Body &body = {}, Optional<int> level = atl::none,
                            Optional<int> rotation = atl::none) {
    ATL_GLOBAL("sm.lift.createNonPlayerLift").call<void>(world, position, body, level, rotation);
}
/// [server] Creates an invisible lift holding `body` (Body::isOnVirtualLift).
inline void createVirtual(const World &world, const Body &body) {
    ATL_GLOBAL("sm.lift.createVirtualLift").call<void>(world, body);
}
} // namespace lifts

/// A blueprint import area, like the survival garage.
class Garage : public atl::Object {
public:
    ATL_OBJECT(Garage)

    /// The garage's position.
    Vec3 position() const { return call<Vec3>("getPosition"); }
    /// The garage's bounds.
    Aabb bounds() const { return toAabb(call<Value>("getGarageBounds")); }
    /// True while a blueprint is tracked.
    bool hasActiveTracking() const { return call<bool>("hasActiveTracking"); }
    /// Changes each time the tracked blueprint changes.
    int trackingRevision() const { return call<int>("getTrackingRevision"); }
    /// [client] Tracks a blueprint and syncs it to the other clients.
    void trackBlueprint(StringView path) const { call("trackBlueprint", path); }
    /// Stops tracking.
    void untrackBlueprint() const { call("untrackBlueprint"); }
    /// The tracked blueprint's name and contents.
    struct Blueprint {
        String name;
        Value json;
    };
    /// Reads the tracked blueprint.
    Blueprint trackedBlueprint() const {
        auto r = v_.methodAll("getTrackedBlueprint");
        return {r.size() > 0 ? r[0].toString() : String(), r.size() > 1 ? r[1] : Value()};
    }
    /// The tracked blueprint's bounds.
    Aabb blueprintBounds() const { return toAabb(call<Value>("getBlueprintBounds")); }
    /// Whether the tracked creation fits; empty when nothing is tracked.
    Optional<bool> creationFits() const { return call<Optional<bool>>("creationFits"); }
    /// Where the creation would be placed.
    Optional<Vec3> placement() const { return call<Optional<Vec3>>("getPlacement"); }
    /// Imports the tracked blueprint.
    void importBlueprint() const { call("importBlueprint"); }

private:
    static Aabb toAabb(const Value &t) { return t.isNil() ? Aabb{} : Aabb{t[1].as<Vec3>(), t[2].as<Vec3>()}; }
};

namespace garages {
/// Creates a garage.
inline Garage create(int id, const World &world, Vec3 halfExtents, Vec3 position) {
    return ATL_GLOBAL("sm.garage.createGarage").call<Garage>(id, world, halfExtents, position);
}
/// A garage by id.
inline Garage get(int id) { return ATL_GLOBAL("sm.garage.getGarage").call<Garage>(id); }
} // namespace garages

/// Pipe networks between containers. `requester` is the shape asking.
namespace pipeGraph {
/// Containers piped into / out of the requester.
inline Vector<Shape> inputContainers(const Shape &requester) {
    return ATL_GLOBAL("sm.pipeGraph.getInputContainers").call<Vector<Shape>>(requester);
}
inline Vector<Shape> outputContainers(const Shape &requester) {
    return ATL_GLOBAL("sm.pipeGraph.getOutputContainers").call<Vector<Shape>>(requester);
}
/// Piped containers that match the origin's.
inline Vector<Container> matchingPipedContainers(const Interactable &origin) {
    return ATL_GLOBAL("sm.pipeGraph.getMatchingPipedContainers").call<Vector<Container>>(origin);
}
/// A container shape with room for all of `items`.
inline Shape containerToCollectTo(const Shape &requester, const Vector<Item> &items) {
    Vector<Uuid> uuids;
    Vector<int> quantities;
    for (const Item &i : items) {
        uuids.push(i.uuid);
        quantities.push(i.quantity);
    }
    return ATL_GLOBAL("sm.pipeGraph.getContainerShapeToCollectTo").call<Shape>(requester, uuids, quantities);
}
/// A container shape holding `quantity` of `item`.
inline Shape containerToSpendFrom(const Shape &requester, const Uuid &item, int quantity) {
    return ATL_GLOBAL("sm.pipeGraph.getContainerShapeToSpendFrom").call<Shape>(requester, item, quantity);
}
/// [client] The pipes between two shapes.
inline Vector<Shape> containerPath(const Shape &requester, const Shape &target, Optional<int> direction = atl::none) {
    return ATL_GLOBAL("sm.pipeGraph.getContainerPath").call<Vector<Shape>>(requester, target, direction);
}
/// [client] Overrides pipe glow and UV while items move through them.
inline void requestLightingOverride(const Shape &requester, const Shape &target, int uvIndex, double glow) {
    ATL_GLOBAL("sm.pipeGraph.requestLightingOverride").call<void>(requester, target, uvIndex, glow);
}
/// [client] Ends a lighting override.
inline void releaseLightingOverride(const Shape &requester) {
    ATL_GLOBAL("sm.pipeGraph.releaseLightingOverride").call<void>(requester);
}
/// [server] Crafting while the body is unloaded: `recipe` is a recipe table.
inline void setAutomatedTask(const Shape &requester, const Value &recipe, Optional<bool> parallel = atl::none) {
    ATL_GLOBAL("sm.pipeGraph.setAutomatedTask").call<void>(requester, recipe, parallel);
}
/// [server] Removes one automated task, or all of them.
inline void removeAutomatedTask(const Shape &requester, const Uuid &item) {
    ATL_GLOBAL("sm.pipeGraph.removeAutomatedTask").call<void>(requester, item);
}
inline void removeAutomatedTasks(const Shape &requester) {
    ATL_GLOBAL("sm.pipeGraph.removeAutomatedTasks").call<void>(requester);
}
/// [server] How many automated tasks may run at once.
inline void setParallelLimit(const Shape &requester, int amount) {
    ATL_GLOBAL("sm.pipeGraph.setParallelLimit").call<void>(requester, amount);
}
/// [server] Sets the conditions an interactable must meet to craft (a condition table).
inline void setInteractableCondition(const Shape &requester, const Value &condition) {
    ATL_GLOBAL("sm.pipeGraph.setInteractableCondition").call<void>(requester, condition);
}
/// [server] What's left of the interactable's conditions.
inline Value interactableConditionTicks(const Shape &requester) {
    return ATL_GLOBAL("sm.pipeGraph.getInteractableConditionTicks").call(requester);
}
} // namespace pipeGraph

/// [server] Fire.
namespace fire {
/// [server] True if anything burns in the sphere.
inline bool isAreaBurning(Vec3 position, double radius, const World &world) {
    return ATL_GLOBAL("sm.fire.isAreaBurning").call<bool>(position, radius, world);
}
/// [server] Sets fire to the sphere.
inline void igniteSphere(Vec3 position, double radius, Optional<bool> flag = atl::none, const World &world = {}) {
    ATL_GLOBAL("sm.fire.igniteSphere").call<void>(position, radius, flag, world);
}
/// [server] Every burning shape.
inline Vector<Shape> burningShapes() { return ATL_GLOBAL("sm.fire.getBurningShapes").call<Vector<Shape>>(); }
/// [server] The maximum number of fire instances.
inline void setLimit(int limit) { ATL_GLOBAL("sm.fire.setFireLimit").call<void>(limit); }
} // namespace fire

/// [server] Compromised (structurally weakened) shapes.
namespace compromised {
/// [server] Compromises a shape in the sphere; true if one was found.
inline bool compromiseShapeInSphere(Vec3 position, double radius) {
    return ATL_GLOBAL("sm.compromised.compromiseShapeInSphere").call<bool>(position, radius);
}
/// [server] Every compromised shape.
inline Vector<Shape> shapes(const World &world = {}) {
    return ATL_GLOBAL("sm.compromised.getCompromisedShapes").call<Vector<Shape>>(world);
}
/// [server] True if the world has compromised shapes.
inline bool any(const World &world) { return ATL_GLOBAL("sm.compromised.hasCompromisedShapes").call<bool>(world); }
} // namespace compromised

/// Challenge mode. All [server] except isMasterMechanicTrial.
namespace challenge {
/// [server] Starts / stops the challenge.
inline void start(const World &world) { ATL_GLOBAL("sm.challenge.start").call<void>(world); }
inline void stop() { ATL_GLOBAL("sm.challenge.stop").call<void>(); }
/// [server] True once started.
inline bool hasStarted() { return ATL_GLOBAL("sm.challenge.hasStarted").call<bool>(); }
/// [server] Records a completed level with its time and save data.
inline void levelCompleted(const Uuid &level, double time, const Value &save) {
    ATL_GLOBAL("sm.challenge.levelCompleted").call<void>(level, time, save);
}
/// [server] A level's best completion time.
inline double completionTime(const Uuid &level) { return ATL_GLOBAL("sm.challenge.getCompletionTime").call<double>(level); }
/// [server] A level's saved data.
inline Value saveData(const Uuid &level) { return ATL_GLOBAL("sm.challenge.getSaveData").call(level); }
/// [server] Turns a "$CONTENT_DATA/..." path into one the main game can open.
inline String resolveContentPath(StringView path) {
    return ATL_GLOBAL("sm.challenge.resolveContentPath").call<String>(path);
}
/// [server] Takes a screenshot for the level.
inline void takePicture(int width, int height, int rotation) {
    ATL_GLOBAL("sm.challenge.takePicture").call<void>(width, height, rotation);
}
/// [server] Takes the menu screenshots.
inline void takePicturesForMenu() { ATL_GLOBAL("sm.challenge.takePicturesForMenu").call<void>(); }
/// [client] True in a Master Mechanic trial.
inline bool isMasterMechanicTrial() { return ATL_GLOBAL("sm.challenge.isMasterMechanicTrial").call<bool>(); }
} // namespace challenge

/// [server] The creation shown in the main menu.
namespace menuCreation {
/// [server] Loads the saved menu creation.
inline Value load() { return ATL_GLOBAL("sm.menuCreation.load").call(); }
/// [server] Saves blueprints as the menu creation.
inline void save(const Vector<String> &blueprints) { ATL_GLOBAL("sm.menuCreation.save").call<void>(blueprints); }
} // namespace menuCreation

/// Steam achievements and stats (official content only). `playerIds` defaults to everyone.
namespace achievement {
/// Adds to / sets a float or integer stat.
inline void addFloat(StringView uuid, double value, Optional<Vector<int>> playerIds = atl::none) {
    ATL_GLOBAL("sm.achievement.addf").call<void>(uuid, value, playerIds);
}
inline void addInt(StringView uuid, int value, Optional<Vector<int>> playerIds = atl::none) {
    ATL_GLOBAL("sm.achievement.addi").call<void>(uuid, value, playerIds);
}
inline void setFloat(StringView uuid, double value, Optional<Vector<int>> playerIds = atl::none) {
    ATL_GLOBAL("sm.achievement.setf").call<void>(uuid, value, playerIds);
}
inline void setInt(StringView uuid, int value, Optional<Vector<int>> playerIds = atl::none) {
    ATL_GLOBAL("sm.achievement.seti").call<void>(uuid, value, playerIds);
}
/// Pushes data to an achievement context.
inline void pushToContext(StringView name, const Value &data, Optional<Vector<int>> playerIds = atl::none) {
    ATL_GLOBAL("sm.achievement.pushToContext").call<void>(name, data, playerIds);
}
} // namespace achievement

/// Tool helpers (lift placement, paint palette, forced tools).
namespace tool {
/// True if a tool with this uuid exists.
inline bool exists(const Uuid &uuid) { return ATL_GLOBAL("sm.tool.uuidExists").call<bool>(uuid); }
/// The highest lift level.
inline int liftMaxLevel() { return ATL_GLOBAL("sm.tool.getLiftMaxLevel").call<int>(); }
/// Result of checkLiftCollision.
struct LiftCheck {
    bool collides = false;
    int level = 0;
};
/// Whether a lift carrying `creation` at `position` would collide, and at which level it would sit.
inline LiftCheck checkLiftCollision(const Vector<Body> &creation, Vec3 position, int rotation) {
    auto r = ATL_GLOBAL("sm.tool.checkLiftCollision").callAll(creation, position, rotation);
    return {r.size() > 0 && r[0].truthy(), r.size() > 1 ? static_cast<int>(r[1].toNumber()) : 0};
}
/// Whether a lift carrying `creation` would collide at a specific level.
inline bool checkLiftCollisionAtLevel(const Vector<Body> &creation, Vec3 position, int rotation, int level, int timeStamp) {
    return ATL_GLOBAL("sm.tool.checkLiftCollisionAtLevel").call<bool>(creation, position, rotation, level, timeStamp);
}
/// The paint tool palette column closest to a color (Color::uintRgba()).
inline int paintPaletteColumn(uint32_t uintRgba) {
    return ATL_GLOBAL("sm.tool.findPaintToolPaletteColumnIndex").call<int>(uintRgba);
}
/// [client] Forces the local player to hold `t` until unforce().
inline void force(const Tool &t) { ATL_GLOBAL("sm.tool.forceTool").call<void>(t); }
/// [client] Releases a forced tool.
inline void unforce() { ATL_GLOBAL("sm.tool.forceTool").call<void>(atl::nil); }
/// [client] Loads renderables ahead of use.
inline void preloadRenderables(const Vector<String> &rends) { ATL_GLOBAL("sm.tool.preloadRenderables").call<void>(rends); }
} // namespace tool

namespace clientScriptableObjects {
/// [client] Creates a scriptable object only this client has.
inline ClientScriptableObject create(const Uuid &uuid, const Value &params = {}, const World &world = {}) {
    return ATL_GLOBAL("sm.clientScriptableObject.createScriptableObject").call<ClientScriptableObject>(uuid, params, world);
}
} // namespace clientScriptableObjects

} // namespace sm
