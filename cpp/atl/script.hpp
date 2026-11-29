// Script classes: the C++ base classes for parts, tools, characters, worlds, games and
// terrain, split server/client classes, and the registration macros that expose them.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "gui.hpp"
#include "wire.hpp"

namespace sm {
/// What a tool's client_onEquippedUpdate returns: whether to block the primary /
/// secondary input from reaching the game.
struct InputBlock {
    bool primary = false;
    bool secondary = false;
};

/// Base of every script class. One C++ object exists per game script instance.
/// Override the callbacks you need; only overridden callbacks exist on the game-side class.
/// server_* callbacks run only on the server, client_* callbacks only on clients.
/// Callbacks keep the game's names and must be public.
class ScriptClass {
public:
    virtual ~ScriptClass() = default;
    /// The Lua script instance (`self`).
    const Value &self() const { return self_; }
    /// self.network, for network calls between the server and client sides.
    Network network() const { return self_.get<Network>("network"); }
    /// self.data: the class's data from its JSON definition.
    Value data() const { return self_["data"]; }
    /// [server] self.storage: data kept for the next time this object loads.
    Storage storage() const { return self_.get<Storage>("storage"); }
    /// Calls the Lua base class's version of `method` (see scriptClass's base argument).
    /// Does nothing and returns R() when the base has no such method.
    template <class R = void, class... A> R callBase(StringView method, const A &...args) const {
        Value fn = self_["__atlBase"];
        if (!fn.isNil()) fn = fn[method];
        if (fn.isNil()) {
            if constexpr (atl::is_same_v<R, void>) return;
            else return R();
        }
        return fn.template call<R>(self_, args...);
    }

    /// Called once when the object is created on the server / a client.
    virtual void server_onCreate() {}
    virtual void client_onCreate() {}
    /// Called when the object is destroyed on the server / a client.
    virtual void server_onDestroy() {}
    virtual void client_onDestroy() {}
    /// Called after the script file is reloaded (dev mode).
    virtual void server_onRefresh() {}
    virtual void client_onRefresh() {}
    /// Called every physics tick (40 per second); dt is in seconds.
    virtual void server_onFixedUpdate(double dt) { (void)dt; }
    virtual void client_onFixedUpdate(double dt) { (void)dt; }
    /// [client] Called every frame.
    virtual void client_onUpdate(double dt) { (void)dt; }
    /// [client] Called with data the server set with Network::setClientData.
    virtual void client_onClientDataUpdate(Value data, int channel) { (void)data, (void)channel; }
    /// [server] Called when the object receives a network update.
    virtual void server_onReceiveUpdate() {}
    /// [client] Called when the local player moves to another world.
    virtual void client_onLocalPlayerChangedWorld(World world) { (void)world; }

private:
    friend struct ScriptAccess;
    Value self_;
};
/// A part or block script (scriptClass for a shape).
class ShapeClass : public ScriptClass {
public:
    /// The shape this script runs on.
    Shape shape() const { return self().get<Shape>("shape"); }
    /// The shape's interactable.
    Interactable interactable() const { return self().get<Interactable>("interactable"); }

    /// [client] Called when a player presses / releases the interact key on the part.
    virtual void client_onInteract(Character character, bool pressed) { (void)character, (void)pressed; }
    /// [client] Whether the part can be interacted with now; also the place to set the interaction text.
    virtual bool client_canInteract(Character character) { return (void)character, true; }
    /// [client] Called when a player presses / releases the tinker key on the part.
    virtual void client_onTinker(Character character, bool pressed) { (void)character, (void)pressed; }
    /// [client] Whether the part can be tinkered with now.
    virtual bool client_canTinker(Character character) { return (void)character, false; }
    /// [client] Called for movement and other input actions while a player is seated in the part.
    virtual void client_onAction(int action, bool pressed) { (void)action, (void)pressed; }
    /// Whether the part may be removed now.
    virtual bool server_canErase() { return true; }
    virtual bool client_canErase() { return true; }
    /// [client] Whether the part may be picked up.
    virtual bool client_canCarry() { return false; }
    /// [server] Called when the part unloads with its cell.
    virtual void server_onUnload() {}
    /// [server] Called when the part is hit with a sledgehammer.
    virtual void server_onSledgehammer() {}
    /// Called when a projectile hits the part.
    virtual void server_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void client_onProjectile(const ProjectileHit &hit) { (void)hit; }
    /// Called when a melee attack hits the part.
    virtual void server_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void client_onMelee(const MeleeHit &hit) { (void)hit; }
    /// [server] Called when an explosion hits the part.
    virtual void server_onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    /// Called when the part collides with something.
    virtual void server_onCollision(const CollisionHit &hit) { (void)hit; }
    virtual void client_onCollision(const CollisionHit &hit) { (void)hit; }
    /// [client] Called when interacting through a child joint (e.g. a bearing). `pressed` is always true.
    virtual void client_onInteractThroughJoint(Character character, bool pressed, Joint joint) {
        (void)character, (void)pressed, (void)joint;
    }
    /// [client] Whether interacting through a child joint is allowed.
    virtual bool client_canInteractThroughJoint(Character character, Joint joint) {
        return (void)character, (void)joint, true;
    }
    /// [client] How many more parent / child connections of type `flags` are allowed (1+ allows one).
    /// Only called when the class's maxParentCount / maxChildCount field is 1 or more.
    virtual int client_getAvailableParentConnectionCount(Connection flags) { return (void)flags, 1; }
    virtual int client_getAvailableChildConnectionCount(Connection flags) { return (void)flags, 1; }
    /// [client] Called when a child joint is removed.
    virtual void client_onChildJointRemoved(Joint joint) { (void)joint; }
    /// [server] Called when the part moves to another world.
    virtual void server_onWorldChanged() {}
};

/// A tool script.
class ToolClass : public ScriptClass {
public:
    /// The tool this script runs on.
    Tool tool() const { return self().get<Tool>("tool"); }
    /// The player holding the tool.
    Player owner() const { return tool().owner(); }
    /// True on the client of the player who owns the tool.
    bool isLocal() const { return tool().isLocal(); }
    /// True while the tool is equipped.
    bool isEquipped() const { return tool().isEquipped(); }

    /// [client] Called when the tool is equipped / unequipped.
    virtual void client_onEquip(bool animate) { (void)animate; }
    virtual void client_onUnequip(bool animate) { (void)animate; }
    /// [client] Called every frame while equipped with the primary and secondary input states.
    /// Return which inputs to block from the game.
    virtual InputBlock client_onEquippedUpdate(int primaryState, int secondaryState) {
        return (void)primaryState, (void)secondaryState, InputBlock{};
    }
    /// [client] Called on the toggle / reload key; return true to consume the key.
    virtual bool client_onToggle() { return false; }
    virtual bool client_onReload() { return false; }
    /// [client] Whether the tool can be equipped now.
    virtual bool client_canEquip() { return true; }
};
/// A character script (scriptClass for a character type).
class CharacterClass : public ScriptClass {
public:
    /// The character this script runs on.
    Character character() const { return self().get<Character>("character"); }

    /// [client] Called when the character's graphics load / unload.
    virtual void client_onGraphicsLoaded() {}
    virtual void client_onGraphicsUnloaded() {}
    /// [client] Called when a player interacts with the character.
    virtual void client_onInteract(Character character, bool pressed) { (void)character, (void)pressed; }
    /// [client] Whether the character can be interacted with now.
    virtual bool client_canInteract(Character character) { return (void)character, true; }
    /// [client] Called for animation events.
    virtual void client_onEvent(String event) { (void)event; }
    /// [client] Called when the character is hit by a projectile, a melee attack or a collision.
    virtual void client_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void client_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void client_onCollision(const CollisionHit &hit) { (void)hit; }
};
/// A harvestable script (trees, rocks, crops...).
class HarvestableClass : public ScriptClass {
public:
    /// The harvestable this script runs on.
    Harvestable harvestable() const { return self().get<Harvestable>("harvestable"); }

    /// [server] Called when the harvestable unloads with its cell.
    virtual void server_onUnload() {}
    /// [client] Called when a player interacts with the harvestable.
    virtual void client_onInteract(Character character, bool pressed) { (void)character, (void)pressed; }
    /// [client] Whether the harvestable can be interacted with now.
    virtual bool client_canInteract(Character character) { return (void)character, true; }
    /// [client] Called for input actions.
    virtual void client_onAction(int action, bool pressed) { (void)action, (void)pressed; }
    /// Whether the harvestable may be removed now.
    virtual bool server_canErase() { return true; }
    virtual bool client_canErase() { return true; }
    /// [server] Called when a player removes the harvestable.
    virtual void server_onRemoved(Player player) { (void)player; }
    /// [server] Called when the harvestable catches fire.
    virtual void server_onIgnite() {}
    /// [server] Called when the harvestable starts floating.
    virtual void server_onFloating() {}
    /// Called when the harvestable is hit by a projectile, melee attack, explosion or collision.
    virtual void server_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void client_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void server_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void client_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void server_onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    virtual void server_onCollision(const CollisionHit &hit) { (void)hit; }
    virtual void client_onCollision(const CollisionHit &hit) { (void)hit; }
};

/// A unit script: the AI that controls a creature, server only.
class UnitClass : public ScriptClass {
public:
    /// The unit this script runs on.
    Unit unit() const { return self().get<Unit>("unit"); }

    /// [server] Called every AI update.
    virtual void server_onUnitUpdate(double dt) { (void)dt; }
    /// [server] Called when the unit's character is hit by a projectile, melee attack, explosion or collision.
    virtual void server_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void server_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void server_onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    virtual void server_onCollision(const CollisionHit &hit) { (void)hit; }
    /// [server] Called when the character is crushed.
    virtual void server_onCollisionCrush() {}
    /// [server] Called when the character's color changes.
    virtual void server_onCharacterChangedColor(Color color) { (void)color; }
};

/// A player script (the game's player class).
class PlayerClass : public ScriptClass {
public:
    /// The player this script runs on.
    Player player() const { return self().get<Player>("player"); }

    /// [client] Called when the player interacts with a character.
    virtual void client_onInteract(Character character, bool pressed) { (void)character, (void)pressed; }
    /// [client] Called on the cancel, skip dialog and reload keys.
    virtual void client_onCancel() {}
    virtual void client_onSkipDialog() {}
    virtual void client_onReload() {}
    /// [server] Called when the player's character is hit by a projectile, melee attack, explosion or collision.
    virtual void server_onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void server_onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void server_onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    virtual void server_onCollision(const CollisionHit &hit) { (void)hit; }
    /// [server] Called when the player's character is crushed.
    virtual void server_onCollisionCrush() {}
    /// [server] Called with the items a removed shape gave the player.
    virtual void server_onShapeRemoved(Value items) { (void)items; }
    /// [server] Called when the player's inventory changes.
    virtual void server_onInventoryChanges(Container inventory, Value changes) { (void)inventory, (void)changes; }
};

/// A world script.
class WorldClass : public ScriptClass {
public:
    /// The world this script runs on.
    World world() const { return self().get<World>("world"); }

    /// [server] Called when the world unloads.
    virtual void server_onUnload() {}
    /// Called when the world's terrain is first created / loaded.
    virtual void server_onTerrainCreated() {}
    virtual void server_onTerrainLoaded() {}
    virtual void client_onTerrainCreated() {}
    virtual void client_onTerrainLoaded() {}
    /// [server] Called when a cell is first created, loaded or unloaded.
    virtual void server_onCellCreated(int x, int y) { (void)x, (void)y; }
    virtual void server_onCellLoaded(int x, int y) { (void)x, (void)y; }
    virtual void server_onCellUnloaded(int x, int y) { (void)x, (void)y; }
    /// [client] Called when a cell is loaded / unloaded.
    virtual void client_onCellLoaded(int x, int y) { (void)x, (void)y; }
    virtual void client_onCellUnloaded(int x, int y) { (void)x, (void)y; }
    /// [server] Called when an interactable is created / destroyed in the world.
    virtual void server_onInteractableCreated(Interactable i) { (void)i; }
    virtual void server_onInteractableDestroyed(Interactable i) { (void)i; }
    /// Called when a projectile hits something in the world.
    virtual void server_onProjectile(const WorldProjectileHit &hit) { (void)hit; }
    virtual void client_onProjectile(const WorldProjectileHit &hit) { (void)hit; }
    /// [server] Called when a projectile is fired in the world.
    virtual void server_onProjectileFire(Vec3 position, Vec3 velocity, String projectile, Target shooter, Uuid uuid) {
        (void)position, (void)velocity, (void)projectile, (void)shooter, (void)uuid;
    }
    /// [server] Called when a melee attack hits something in the world.
    virtual void server_onMelee(const WorldMeleeHit &hit) { (void)hit; }
    /// [server] Called when an explosion happens in the world.
    virtual void server_onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    /// Called on collisions in the world.
    virtual void server_onCollision(const WorldCollision &hit) { (void)hit; }
    virtual void client_onCollision(const WorldCollision &hit) { (void)hit; }
    /// [server] Voxels removed / added by a player or creation: per-material density tables and positions.
    virtual void server_onVoxelDestruction(Value densityLoss, Value positions) { (void)densityLoss, (void)positions; }
    virtual void server_onVoxelConstruction(Value densityGain, Value positions) { (void)densityGain, (void)positions; }
    /// [server] Mining loot to spawn (see World::setMiningConfig).
    virtual void server_onMining(Vector<MineSpawn> spawns) { (void)spawns; }
};

/// A scriptable object script: a script with no body in the world.
class ScriptableObjectClass : public ScriptClass {
public:
    /// The scriptable object this script runs on.
    ScriptableObject scriptableObject() const { return self().get<ScriptableObject>("scriptableObject"); }
    /// The params it was created with.
    Value params() const { return self()["params"]; }

    /// [server] Called when the object unloads.
    virtual void server_onUnload() {}
};

/// A scriptable object that exists on one client only (clientScriptableObjects::create).
class ClientScriptableObjectClass : public ScriptClass {
public:
    /// The scriptable object this script runs on.
    ClientScriptableObject scriptableObject() const {
        return self().get<ClientScriptableObject>("scriptableObject");
    }
    /// The params it was created with.
    Value params() const { return self()["params"]; }
};

/// A terrain generation script. The world class's `terrainScript` file runs one per
/// generator thread, each in its own Lua state. Override what your terrain provides; the
/// engine calls Init, then Load (or Create when Load returns false), then PrepareCell
/// before each cell's Get* queries. The Lua side is sm.allthelanguages.terrainScript.
class TerrainScript : public ScriptClass {
public:
    /// Constructing a TerrainScript makes it the current one.
    TerrainScript() { current() = this; }
    ~TerrainScript() override {
        if (current() == this) current() = nullptr;
    }
    /// The terrain script the loader forwards the engine's calls to.
    static TerrainScript *&current() {
        static TerrainScript *script = nullptr;
        return script;
    }

    /// Called first, with the world and this generator thread's index.
    virtual void Init(World world, int generatorIndex) { (void)world, (void)generatorIndex; }
    /// Loads saved terrain data. Return true if it was loaded; false makes the engine call Create.
    virtual bool Load() { return false; }
    /// Generates new terrain data for the given cell bounds and seed.
    virtual void Create(int xMin, int xMax, int yMin, int yMax, int seed, Value data) {
        (void)xMin, (void)xMax, (void)yMin, (void)yMax, (void)seed, (void)data;
    }
    /// Called before a cell's queries. `loadFlags` bits: creations, surface, assets, nodes, harvestables, kinematics.
    virtual void PrepareCell(int cellX, int cellY, int loadFlags) { (void)cellX, (void)cellY, (void)loadFlags; }
    /// The file path of a tile uuid.
    virtual String GetTilePath(Uuid tile) { return (void)tile, String(); }

    /// Per-vertex queries in world coordinates: height, color and the 8 material weights.
    /// GetHeightAt and GetClutterIdxAt take a fast path that skips the handle table.
    virtual double GetHeightAt(double x, double y, int lod) { return (void)x, (void)y, (void)lod, 0.0; }
    virtual TerrainColor GetColorAt(double x, double y, int lod) { return (void)x, (void)y, (void)lod, TerrainColor{}; }
    virtual MaterialWeights GetMaterialAt(double x, double y, int lod) {
        return (void)x, (void)y, (void)lod, MaterialWeights{};
    }
    /// The clutter index at a point, or -1 for none.
    virtual int GetClutterIdxAt(double x, double y) { return (void)x, (void)y, -1; }
    /// The effect material at a point (used for footstep and impact sounds).
    virtual String GetEffectMaterialAt(double x, double y) { return (void)x, (void)y, String(); }

    /// Per-cell contents: arrays of the engine's terrain tables (sm::terrainTile returns them too).
    virtual Value GetAssetsForCell(int cellX, int cellY, int lod) { return (void)cellX, (void)cellY, (void)lod, Value(); }
    virtual Value GetNodesForCell(int cellX, int cellY) { return (void)cellX, (void)cellY, Value(); }
    virtual Value GetCreationsForCell(int cellX, int cellY) { return (void)cellX, (void)cellY, Value(); }
    virtual Value GetHarvestablesForCell(int cellX, int cellY, int lod) {
        return (void)cellX, (void)cellY, (void)lod, Value();
    }
    virtual Value GetKinematicsForCell(int cellX, int cellY, int lod) {
        return (void)cellX, (void)cellY, (void)lod, Value();
    }
    virtual Value GetDecalsForCell(int cellX, int cellY, int lod) { return (void)cellX, (void)cellY, (void)lod, Value(); }
    /// A cell's tags.
    virtual Vector<String> GetTagsForCell(int cellX, int cellY) { return (void)cellX, (void)cellY, Vector<String>(); }
    /// Cells covered by ocean: {{cellX, cellY}, ...}.
    virtual Value GetOceanCells() { return Value(); }
    /// High level-of-detail cells: {{x, y, z, effectName}, ...}.
    virtual Value GetHLodCells() { return Value(); }
    /// Culling portals and zones.
    struct CullingZoneTree {
        Value portals, zones;
    };
    /// The culling zone tree for the whole terrain.
    virtual CullingZoneTree GetCullingZoneTree() { return {}; }
};
/// One parameter of a chat command: its type ("int", "string", ...), name, and whether it's optional.
struct ChatParam {
    const char *type;
    const char *name;
    bool optional = false;
};
/// The game script of a custom game (gameClass).
class GameClass : public ScriptClass {
public:
    /// [server] Called when a player joins; isNewPlayer is true on their first visit.
    virtual void server_onPlayerJoined(Player player, bool isNewPlayer) { (void)player, (void)isNewPlayer; }
    /// [server] Called when a player leaves.
    virtual void server_onPlayerLeft(Player player) { (void)player; }
    /// [server] Called on the game's reset / restart.
    virtual void server_onReset() {}
    virtual void server_onRestart() {}
    /// [server] Challenge mode: called when saving, testing and stopping a test of a level.
    virtual void server_onSaveLevel() {}
    virtual void server_onTestLevel() {}
    virtual void server_onStopTest() {}
    /// [server] Called when the game unloads.
    virtual void server_onUnload() {}
    /// [client] Called when the loading screen is lifted.
    virtual void client_onLoadingScreenLifted() {}
    /// [client] Called when the game language changes.
    virtual void client_onLanguageChange(String language) { (void)language; }
    /// [client] Called when the player uses /unstuck.
    virtual void client_onUnstuck() {}
    /// Binds a chat command to a lambda, e.g.
    /// bindChatCommand("/heal", {{"int", "amount", true}}, "Heals you", [](atl::Value args) { ... }).
    /// The handler receives the parsed parameters.
    template <size_t N>
    void bindChatCommand(StringView command, const ChatParam (&params)[N], StringView help,
                         atl::Function<void(Value args)> handler) {
        bindChatCommand(command, params, N, help, atl::move(handler));
    }
    /// Binds a chat command with no parameters.
    void bindChatCommand(StringView command, StringView help, atl::Function<void(Value args)> handler) {
        bindChatCommand(command, nullptr, 0, help, atl::move(handler));
    }

private:
    void bindChatCommand(StringView command, const ChatParam *params, size_t count, StringView help,
                         atl::Function<void(Value args)> handler) {
        Value spec = Value::table();
        for (size_t i = 0; i < count; i++) {
            const ChatParam &p = params[i];
            Value entry = Value::table();
            entry.set(1, StringView(p.type)).set(2, StringView(p.name)).set(3, p.optional);
            spec.append(entry);
        }
        int id;
        String name = atl::detail::bindCallback([handler](const Value &a) { handler(a[1]); }, &id);
        ATL_GLOBAL("sm.game.bindChatCommand").call<void>(command, spec, name, help);
    }
};


// Split script classes
//
// On a host, a ShapeClass's server and client callbacks share one C++ object, so a member
// written on one side and read on the other works in singleplayer but breaks for remote
// clients. A split class prevents that: the server half and the client half are separate
// objects, can live in separate files, see only their own side's callbacks and network
// calls, and talk to each other only through the network:
//
//     // Lamp.server.cpp
//     class LampServer : public ServerShapeClass { ... };
//     ATL_SERVER_CLASS(Lamp, LampServer).on<&LampServer::onToggle>();
//
//     // Lamp.client.cpp
//     class LampClient : public ClientShapeClass { ... };
//     ATL_CLIENT_CLASS(Lamp, LampClient).on<&LampClient::onState>();
//
// Both register into the one game-side class `Lamp` (scriptClass("Lamp")).
///
/// The server half's network: sends to the client halves. Every method is server-only.
class ServerNetwork {
public:
    /// Wraps self.network.
    explicit ServerNetwork(Network n) : n_(atl::move(n)) {}
    /// [server] Calls `method(data)` on every client half.
    template <class T = atl::Nil> void sendToClients(StringView method, const T &data = {}) const {
        n_.sendToClients(method, data);
    }
    /// [server] Calls `method(data)` on one player's client half.
    template <class T = atl::Nil> void sendToClient(const Player &player, StringView method, const T &data = {}) const {
        n_.sendToClient(player, method, data);
    }
    /// [server] Syncs `data` to onClientDataUpdate on every client half, including players who join later.
    template <class T> void setClientData(const T &data, int channel = 1) const { n_.setClientData(data, channel); }

    /// [server] Sends a typed message (a plain struct, see atl/wire.hpp) to every client half, where
    /// .on<&Client::handler>() receives it. Messages up to atl::wire::kMaxMessageBytes are
    /// split into packets as needed and reassembled on arrival.
    template <class M> void send(const M &msg) const {
        for (const Value &p : atl::wire::packets(msg, "send")) n_.sendToClients(atl::wire::kClientInbox, p);
    }
    /// [server] Sends a typed message to one player's client half.
    template <class M> void sendTo(const Player &player, const M &msg) const {
        for (const Value &p : atl::wire::packets(msg, "sendTo")) n_.sendToClient(player, atl::wire::kClientInbox, p);
    }
    /// [server] Like send, but kept: players who join later get the latest state too. One state per
    /// channel (1 or 2); a newer sync replaces the older one. A synced state must fit in one
    /// packet (atl::wire::kChunkBytes encoded); a bigger one is logged and not sent.
    template <class M> void sync(const M &state, int channel = 1) const {
        atl::Vector<Value> packets = atl::wire::packets(state, "sync");
        if (packets.size() == 1) n_.setClientData(packets[0], channel);
        else if (packets.size() > 1)
            log::error("sync: {} is {} bytes encoded; synced state must fit in one packet ({} bytes); not sent",
                       atl::wire::typeInfo<M>().display, atl::wire::encodedSize(state), atl::wire::kChunkBytes);
    }

private:
    Network n_;
};

/// The client half's network: sends to the server half.
class ClientNetwork {
public:
    /// Wraps self.network.
    explicit ClientNetwork(Network n) : n_(atl::move(n)) {}
    /// Calls `method(data, sender)` on the server half.
    template <class T = atl::Nil> void sendToServer(StringView method, const T &data = {}) const {
        n_.sendToServer(method, data);
    }
    /// Sends a typed message to the server half's .on<>() handler (see ServerNetwork::send).
    template <class M> void send(const M &msg) const {
        for (const Value &p : atl::wire::packets(msg, "send")) n_.sendToServer(atl::wire::kServerInbox, p);
    }

private:
    Network n_;
};

/// Base of both halves of a split script class.
class ScriptSide {
public:
    virtual ~ScriptSide() = default;
    /// The Lua script instance (`self`).
    const Value &self() const { return self_; }
    /// self.data: the class's data from its JSON definition.
    Value data() const { return self_["data"]; }

private:
    friend struct ScriptAccess;
    Value self_;
};

/// The server half of a split part. Callbacks drop the game's server_ prefix:
/// onCreate is server_onCreate, and so on. See ShapeClass for what each callback does.
/// Server only: every callback and method of this half runs on the server.
class ServerShapeClass : public ScriptSide {
public:
    /// The shape this script runs on.
    Shape shape() const { return self().get<Shape>("shape"); }
    /// The shape's interactable.
    Interactable interactable() const { return self().get<Interactable>("interactable"); }
    /// [server] The network, for sending to the client halves.
    ServerNetwork network() const { return ServerNetwork(self().get<Network>("network")); }
    /// [server] Data kept for the next time this part loads.
    Storage storage() const { return self().get<Storage>("storage"); }
    /// [server] Saves a plain struct to storage in the wire format (see atl/wire.hpp).
    template <class T> void saveState(const T &state) const { storage().save(atl::wire::pack(state)); }
    /// [server] The struct saveState saved, or nothing. A save from a build with a different
    /// definition of T is ignored with a warning (fields are stored by position, so it
    /// can't be read safely) and the part starts fresh.
    template <class T> atl::Optional<T> loadState() const {
        Value saved = storage().load();
        if (saved.isNil()) return atl::none;
        atl::wire::UnpackError error;
        atl::Optional<T> state = atl::wire::unpackAs<T>(saved, &error);
        if (!state)
            log::warn("ignoring saved data that isn't a {} from this build ({}); starting fresh",
                      atl::wire::typeName<T>(),
                      error == atl::wire::UnpackError::OtherDefinition ? "saved by another version of the mod"
                                                                        : "saved in another format");
        return state;
    }

    virtual void onCreate() {}
    virtual void onDestroy() {}
    virtual void onRefresh() {}
    virtual void onFixedUpdate(double dt) { (void)dt; }
    virtual void onReceiveUpdate() {}
    virtual bool canErase() { return true; }
    virtual void onUnload() {}
    virtual void onSledgehammer() {}
    virtual void onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void onExplosion(Vec3 center, int destructionLevel, int damage) {
        (void)center, (void)destructionLevel, (void)damage;
    }
    virtual void onCollision(const CollisionHit &hit) { (void)hit; }
    virtual void onWorldChanged() {}
};

/// The client half of a split part. Callbacks drop the game's client_ prefix:
/// onInteract is client_onInteract, and so on. See ShapeClass for what each callback does.
/// Client only: every callback and method of this half runs on clients.
class ClientShapeClass : public ScriptSide {
public:
    /// The shape this script runs on.
    Shape shape() const { return self().get<Shape>("shape"); }
    /// The shape's interactable.
    Interactable interactable() const { return self().get<Interactable>("interactable"); }
    /// The network, for sending to the server half.
    ClientNetwork network() const { return ClientNetwork(self().get<Network>("network")); }

    virtual void onCreate() {}
    virtual void onDestroy() {}
    virtual void onRefresh() {}
    virtual void onFixedUpdate(double dt) { (void)dt; }
    virtual void onUpdate(double dt) { (void)dt; }
    virtual void onClientDataUpdate(Value data, int channel) { (void)data, (void)channel; }
    virtual void onLocalPlayerChangedWorld(World world) { (void)world; }
    virtual void onInteract(Character character, bool pressed) { (void)character, (void)pressed; }
    virtual bool canInteract(Character character) { return (void)character, true; }
    virtual void onTinker(Character character, bool pressed) { (void)character, (void)pressed; }
    virtual bool canTinker(Character character) { return (void)character, false; }
    virtual void onAction(int action, bool pressed) { (void)action, (void)pressed; }
    virtual bool canErase() { return true; }
    virtual bool canCarry() { return false; }
    virtual void onProjectile(const ProjectileHit &hit) { (void)hit; }
    virtual void onMelee(const MeleeHit &hit) { (void)hit; }
    virtual void onCollision(const CollisionHit &hit) { (void)hit; }
    /// Called when interacting through a child joint (e.g. a bearing). `pressed` is always true.
    virtual void onInteractThroughJoint(Character character, bool pressed, Joint joint) {
        (void)character, (void)pressed, (void)joint;
    }
    virtual bool canInteractThroughJoint(Character character, Joint joint) {
        return (void)character, (void)joint, true;
    }
    /// See ShapeClass::client_getAvailableParentConnectionCount.
    virtual int getAvailableParentConnectionCount(Connection flags) { return (void)flags, 1; }
    virtual int getAvailableChildConnectionCount(Connection flags) { return (void)flags, 1; }
    virtual void onChildJointRemoved(Joint joint) { (void)joint; }
};

/// Lets the loader give script objects their Lua `self`.
struct ScriptAccess {
    static void setSelf(ScriptClass *s, Value self) { s->self_ = atl::move(self); }
    static void setSelf(ScriptSide *s, Value self) { s->self_ = atl::move(self); }
};

} // namespace sm

namespace atl {

/// Tool input blocking, returned to the engine as two values.
template <> struct Convert<sm::InputBlock> {
    static detail::Arg toArg(const sm::InputBlock &b) {
        Value t = Value::table();
        t.set(1, b.primary).set(2, b.secondary).set("n", 2).set("__atlMulti", true);
        return detail::ownedArg(t.release());
    }
};

/// Values returned to the engine as several results (see Mod:takeResult's __atlMulti).
template <> struct Convert<sm::TerrainColor> {
    static detail::Arg toArg(const sm::TerrainColor &c) {
        Value t = Value::table();
        t.set(1, c.r).set(2, c.g).set(3, c.b).set("n", 3).set("__atlMulti", true);
        return detail::ownedArg(t.release());
    }
};
template <> struct Convert<sm::MaterialWeights> {
    static detail::Arg toArg(const sm::MaterialWeights &m) {
        Value t = Value::table();
        for (int i = 0; i < 8; i++) t.set(i + 1, m.weights[i]);
        t.set("n", 8).set("__atlMulti", true);
        return detail::ownedArg(t.release());
    }
};
template <> struct Convert<sm::TerrainScript::CullingZoneTree> {
    static detail::Arg toArg(const sm::TerrainScript::CullingZoneTree &c) {
        Value t = Value::table();
        t.set(1, c.portals).set(2, c.zones).set("n", 2).set("__atlMulti", true);
        return detail::ownedArg(t.release());
    }
};
/// A mining spawn from server_onMining's arguments.
template <> struct Convert<sm::MineSpawn> {
    static sm::MineSpawn from(const Value &v) { return {v.get<sm::Vec3>("position"), static_cast<int>(v.number("spawnId"))}; }
};

/// Mod-wide lifecycle, independent of any part: derive from it and use ATL_MOD(MyMod).
/// The loader's runtime tool (or a custom game's script) calls these once per tick.
class Mod {
public:
    virtual ~Mod() = default;
    /// [server] Called once when the mod starts.
    virtual void server_onCreate() {}
    /// [server] Called every physics tick (40 per second); dt is in seconds.
    virtual void server_onFixedUpdate(double dt) { (void)dt; }
    /// [server] Called when the mod shuts down.
    virtual void server_onDestroy() {}
    /// [client] Called once when the mod starts.
    virtual void client_onCreate() {}
    /// [client] Called every physics tick.
    virtual void client_onFixedUpdate(double dt) { (void)dt; }
    /// [client] Called every frame.
    virtual void client_onUpdate(double dt) { (void)dt; }
    /// [client] Called when the mod shuts down.
    virtual void client_onDestroy() {}
};

namespace detail {

/// Calls one registered method of a script object with the Lua arguments.
using Thunk = Value (*)(sm::ScriptClass *obj, const Value &args);

/// Which side may call a method. Engine callbacks are Any: the game already only calls
/// server_* on the server. A split class's custom methods are pinned to their half, so a
/// sendToClients("sv_x") typo can't run server code on a client.
enum class Side { Any, Server, Client };

/// One method the game-side class gets: its Lua name, how to call it, and its side.
struct MethodEntry {
    const char *name;
    Thunk thunk;
    Side side;
};

/// One registered C++ script class: its name, factory and methods.
struct ClassEntry {
    const char *name;
    sm::ScriptClass *(*create)(const ClassEntry *entry);
    Vector<MethodEntry> methods;
    bool split = false;
};

/// Every registered class; the index is the class id the loader uses.
inline Vector<ClassEntry *> &classes() {
    static Vector<ClassEntry *> list;
    return list;
}

/// Damage and collision structs built from the callback's arguments (ProjectileHit, ...).
template <class E> concept EventStruct = requires(const Value &a) { E::fromArgs(a, 1); };

/// Calls a member that takes one event struct, built from the arguments.
template <class T, class C, class R, class E>
    requires EventStruct<remove_cvref_t<E>>
Value callMember(T *obj, R (C::*m)(E), const Value &args, index_sequence<0>) {
    auto event = remove_cvref_t<E>::fromArgs(args, 1);
    if constexpr (is_same_v<R, void>) {
        (obj->*m)(event);
        return Value();
    } else {
        return Value::from((obj->*m)(event));
    }
}

/// Calls a member with each argument converted to its parameter type.
template <class T, class C, class R, class... P, size_t... I>
Value callMember(T *obj, R (C::*m)(P...), const Value &args, index_sequence<I...>) {
    (void)args;
    if constexpr (is_same_v<R, void>) {
        (obj->*m)(Convert<remove_cvref_t<P>>::from(args[static_cast<int>(I) + 1])...);
        return Value();
    } else {
        return Value::from((obj->*m)(Convert<remove_cvref_t<P>>::from(args[static_cast<int>(I) + 1])...));
    }
}

/// Calls a member function with Lua arguments.
template <class T, class C, class R, class... P>
Value invokeMember(T *obj, R (C::*m)(P...), const Value &args) {
    return callMember(obj, m, args, make_index_sequence<sizeof...(P)>{});
}

/// A Thunk calling member M of class T.
template <class T, auto M> Value thunk(sm::ScriptClass *obj, const Value &args) {
    return invokeMember(static_cast<T *>(obj), M, args);
}

/// The C++ object behind one Lua script instance.
struct Instance {
    int classId = -1;
    sm::ScriptClass *obj = nullptr;
};
/// Script objects indexed by their `self` handle.
inline Vector<Instance> &instances() {
    static Vector<Instance> list;
    return list;
}

/// The ATL_MOD instance, if any.
inline Mod *&mod() {
    static Mod *instance = nullptr;
    return instance;
}

} // namespace detail

/// The registration of a script class, returned by ATL_CLASS.
template <class T> class ClassDef {
public:
    /// Registers T under `name` with every engine callback it overrides.
    explicit ClassDef(const char *name) {
        entry_.name = name;
        entry_.create = [](const detail::ClassEntry *) -> sm::ScriptClass * { return new T(); };
        addCallbacks();
        detail::classes().push(&entry_);
    }

    /// Adds a custom method callable from Lua or the network (e.g. a sendToServer target),
    /// with its parameters converted from Lua by type: .method<&Lamp::sv_toggle>("sv_toggle").
    template <auto M> ClassDef &method(const char *name) {
        entry_.methods.push({name, &detail::thunk<T, M>, detail::Side::Any});
        return *this;
    }

private:
/// Registers callback `name` if T overrides the version in Base.
#define ATL_CALLBACK(Base, name)                                                                                       \
    if constexpr (is_base_of_v<Base, T>)                                                                               \
        if constexpr (!is_same_v<decltype(&T::name), decltype(&Base::name)>) method<&T::name>(#name);
/// ATL_CB_n(M, B, ...) applies the macro M to each of n names; ATL_CALLBACKS picks n.
#define ATL_CB_1(M, B, x) M(B, x)
#define ATL_CB_2(M, B, x, ...) M(B, x) ATL_CB_1(M, B, __VA_ARGS__)
#define ATL_CB_3(M, B, x, ...) M(B, x) ATL_CB_2(M, B, __VA_ARGS__)
#define ATL_CB_4(M, B, x, ...) M(B, x) ATL_CB_3(M, B, __VA_ARGS__)
#define ATL_CB_5(M, B, x, ...) M(B, x) ATL_CB_4(M, B, __VA_ARGS__)
#define ATL_CB_6(M, B, x, ...) M(B, x) ATL_CB_5(M, B, __VA_ARGS__)
#define ATL_CB_7(M, B, x, ...) M(B, x) ATL_CB_6(M, B, __VA_ARGS__)
#define ATL_CB_8(M, B, x, ...) M(B, x) ATL_CB_7(M, B, __VA_ARGS__)
#define ATL_CB_9(M, B, x, ...) M(B, x) ATL_CB_8(M, B, __VA_ARGS__)
#define ATL_CB_10(M, B, x, ...) M(B, x) ATL_CB_9(M, B, __VA_ARGS__)
#define ATL_CB_11(M, B, x, ...) M(B, x) ATL_CB_10(M, B, __VA_ARGS__)
#define ATL_CB_12(M, B, x, ...) M(B, x) ATL_CB_11(M, B, __VA_ARGS__)
#define ATL_CB_13(M, B, x, ...) M(B, x) ATL_CB_12(M, B, __VA_ARGS__)
#define ATL_CB_14(M, B, x, ...) M(B, x) ATL_CB_13(M, B, __VA_ARGS__)
#define ATL_CB_15(M, B, x, ...) M(B, x) ATL_CB_14(M, B, __VA_ARGS__)
#define ATL_CB_16(M, B, x, ...) M(B, x) ATL_CB_15(M, B, __VA_ARGS__)
#define ATL_CB_17(M, B, x, ...) M(B, x) ATL_CB_16(M, B, __VA_ARGS__)
#define ATL_CB_18(M, B, x, ...) M(B, x) ATL_CB_17(M, B, __VA_ARGS__)
#define ATL_CB_19(M, B, x, ...) M(B, x) ATL_CB_18(M, B, __VA_ARGS__)
#define ATL_CB_20(M, B, x, ...) M(B, x) ATL_CB_19(M, B, __VA_ARGS__)
#define ATL_CB_PICK(_1, _2, _3, _4, _5, _6, _7, _8, _9, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _20, N, ...) N
#define ATL_CALLBACKS(B, ...)                                                                                          \
    ATL_CB_PICK(__VA_ARGS__, ATL_CB_20, ATL_CB_19, ATL_CB_18, ATL_CB_17, ATL_CB_16, ATL_CB_15, ATL_CB_14, ATL_CB_13,  \
                ATL_CB_12, ATL_CB_11, ATL_CB_10, ATL_CB_9, ATL_CB_8, ATL_CB_7, ATL_CB_6, ATL_CB_5, ATL_CB_4,          \
                ATL_CB_3, ATL_CB_2, ATL_CB_1)                                                                          \
    (ATL_CALLBACK, B, __VA_ARGS__)
/// Applies M to every name: ATL_CB_PICK_ALL(M, a, b) is M(_, a) M(_, b).
#define ATL_CB_PICK_ALL(M, ...)                                                                                        \
    ATL_CB_PICK(__VA_ARGS__, ATL_CB_20, ATL_CB_19, ATL_CB_18, ATL_CB_17, ATL_CB_16, ATL_CB_15, ATL_CB_14, ATL_CB_13,  \
                ATL_CB_12, ATL_CB_11, ATL_CB_10, ATL_CB_9, ATL_CB_8, ATL_CB_7, ATL_CB_6, ATL_CB_5, ATL_CB_4,          \
                ATL_CB_3, ATL_CB_2, ATL_CB_1)                                                                          \
    (M, _, __VA_ARGS__)
/// Registers a split half's callback under the game's prefixed name, if the half overrides it.
#define ATL_SERVER_CB(_, name)                                                                                         \
    if constexpr (!is_same_v<decltype(&T::name), decltype(&sm::ServerShapeClass::name)>) method<&T::name>("server_" #name);
#define ATL_CLIENT_CB(_, name)                                                                                         \
    if constexpr (!is_same_v<decltype(&T::name), decltype(&sm::ClientShapeClass::name)>) method<&T::name>("client_" #name);
/// Rejects prefixed names on a split half, which would compile but never run.
#define ATL_NO_PREFIX(_, name)                                                                                         \
    static_assert(!requires { &T::server_##name; },                                                                   \
                  "server_" #name ": split-half callbacks drop the prefix, write ServerShapeClass::" #name);           \
    static_assert(!requires { &T::client_##name; },                                                                   \
                  "client_" #name ": split-half callbacks drop the prefix, write ClientShapeClass::" #name);
/// Rejects callbacks that belong to the other half.
#define ATL_CLIENT_ONLY(_, name)                                                                                       \
    static_assert(!requires { &T::name; }, #name " is a client callback: move it to the ClientShapeClass half");
#define ATL_SERVER_ONLY(_, name)                                                                                       \
    static_assert(!requires { &T::name; }, #name " is a server callback: move it to the ServerShapeClass half");

    /// Registers every engine callback T overrides.
    void addCallbacks() {
        ATL_CALLBACK(sm::ScriptClass, server_onCreate)
        ATL_CALLBACK(sm::ScriptClass, client_onCreate)
        ATL_CALLBACK(sm::ScriptClass, server_onDestroy)
        entry_.methods.push({"client_onDestroy", &clientDestroyed, detail::Side::Any});
        ATL_CALLBACK(sm::ScriptClass, server_onRefresh)
        ATL_CALLBACK(sm::ScriptClass, client_onRefresh)
        ATL_CALLBACK(sm::ScriptClass, server_onFixedUpdate)
        ATL_CALLBACK(sm::ScriptClass, client_onFixedUpdate)
        ATL_CALLBACK(sm::ScriptClass, client_onUpdate)
        ATL_CALLBACK(sm::ScriptClass, client_onClientDataUpdate)

        ATL_CALLBACK(sm::ScriptClass, server_onReceiveUpdate)
        ATL_CALLBACK(sm::ScriptClass, client_onLocalPlayerChangedWorld)

        ATL_CALLBACKS(sm::ShapeClass, client_onInteract, client_canInteract, client_onTinker, client_canTinker,
                      client_onAction, server_canErase, client_canErase, client_canCarry, server_onUnload,
                      server_onSledgehammer, server_onProjectile, client_onProjectile, server_onMelee,
                      client_onMelee, server_onExplosion, server_onCollision, client_onCollision)
        ATL_CALLBACKS(sm::ShapeClass, client_onInteractThroughJoint, client_canInteractThroughJoint,
                      client_getAvailableParentConnectionCount, client_getAvailableChildConnectionCount,
                      client_onChildJointRemoved, server_onWorldChanged)
        ATL_CALLBACKS(sm::ToolClass, client_onEquip, client_onUnequip, client_onEquippedUpdate, client_onToggle,
                      client_onReload, client_canEquip)
        ATL_CALLBACKS(sm::CharacterClass, client_onGraphicsLoaded, client_onGraphicsUnloaded, client_onInteract,
                      client_canInteract, client_onEvent, client_onProjectile, client_onMelee, client_onCollision)
        ATL_CALLBACKS(sm::HarvestableClass, server_onUnload, client_onInteract, client_canInteract, client_onAction,
                      server_canErase, client_canErase, server_onRemoved, server_onIgnite, server_onFloating,
                      server_onProjectile, client_onProjectile, server_onMelee, client_onMelee, server_onExplosion,
                      server_onCollision, client_onCollision)
        ATL_CALLBACKS(sm::UnitClass, server_onUnitUpdate, server_onProjectile, server_onMelee, server_onExplosion,
                      server_onCollision, server_onCollisionCrush, server_onCharacterChangedColor)
        ATL_CALLBACKS(sm::PlayerClass, client_onInteract, client_onCancel, client_onSkipDialog, client_onReload,
                      server_onProjectile, server_onMelee, server_onExplosion, server_onCollision,
                      server_onCollisionCrush, server_onShapeRemoved, server_onInventoryChanges)
        ATL_CALLBACKS(sm::WorldClass, server_onUnload, server_onTerrainCreated, server_onTerrainLoaded,
                      client_onTerrainCreated, client_onTerrainLoaded, server_onCellCreated, server_onCellLoaded,
                      server_onCellUnloaded, client_onCellLoaded, client_onCellUnloaded, server_onInteractableCreated,
                      server_onInteractableDestroyed, server_onProjectile, client_onProjectile,
                      server_onProjectileFire, server_onMelee, server_onExplosion, server_onCollision,
                      client_onCollision)
        ATL_CALLBACKS(sm::WorldClass, server_onVoxelDestruction, server_onVoxelConstruction, server_onMining)
        ATL_CALLBACKS(sm::ScriptableObjectClass, server_onUnload)
        if constexpr (is_base_of_v<sm::TerrainScript, T>) method<&T::Init>("Init");
        ATL_CALLBACKS(sm::TerrainScript, Load, Create, PrepareCell, GetTilePath, GetHeightAt, GetColorAt,
                      GetMaterialAt, GetClutterIdxAt, GetEffectMaterialAt, GetAssetsForCell, GetNodesForCell,
                      GetCreationsForCell, GetHarvestablesForCell, GetKinematicsForCell, GetDecalsForCell,
                      GetTagsForCell, GetOceanCells, GetHLodCells, GetCullingZoneTree)
        ATL_CALLBACKS(sm::GameClass, server_onPlayerJoined, server_onPlayerLeft, server_onReset, server_onRestart,
                      server_onSaveLevel, server_onTestLevel, server_onStopTest, server_onUnload,
                      client_onLoadingScreenLifted, client_onLanguageChange, client_onUnstuck)
    }

    /// client_onDestroy is always registered: it runs T's override, then frees what the script owned.
    static Value clientDestroyed(sm::ScriptClass *obj, const Value &) {
        obj->client_onDestroy(); // virtual: T's override if it has one
        detail::releaseOwnedBy(obj->self().handle(), true);
        return Value();
    }

    detail::ClassEntry entry_;
};

/// Registers T as script class `name`; used by ATL_CLASS.
template <class T> ClassDef<T> &defineClass(const char *name) {
    static_assert(!is_base_of_v<sm::ScriptSide, T>,
                  "ATL_CLASS: T is one half of a split class; register it with ATL_SERVER_CLASS / ATL_CLIENT_CLASS");
    static_assert(is_base_of_v<sm::ScriptClass, T>, "ATL_CLASS: T must derive from a script class (sm::ShapeClass, ...)");
    static ClassDef<T> def(name);
    return def;
}

// Split classes (ServerShapeClass + ClientShapeClass)

namespace detail {

/// A typed-message handler (.on<>()): decodes its message and calls the half.
/// Returns false if the message was malformed.
using MessageHandler = bool (*)(sm::ScriptSide *half, wire::Reader &r, const Value &sender);
/// A message type and its handler.
struct HandlerEntry {
    const wire::TypeInfo *type;
    MessageHandler fn;
};

/// One game-side class assembled from up to two halves, possibly registered from
/// different translation units.
struct SplitEntry : ClassEntry {
    sm::ScriptSide *(*createServer)() = nullptr;
    sm::ScriptSide *(*createClient)() = nullptr;
    void (*clientDestroy)(sm::ScriptSide *) = nullptr;
    /// The client half's own onClientDataUpdate, for client data that isn't a typed message.
    void (*clientData)(sm::ScriptSide *, const Value &data, int channel) = nullptr;
    bool clientDataHooked = false;
    Vector<HandlerEntry> serverHandlers;
    Vector<HandlerEntry> clientHandlers;
    const char *serverType = nullptr;
    const char *clientType = nullptr;
};

/// The object atl_class_call keeps per script instance. It owns both halves, each created
/// on its side's first call, and frees them together on release.
class SplitScript final : public sm::ScriptClass {
public:
    explicit SplitScript(const SplitEntry *entry) : entry_(entry) {}
    ~SplitScript() override {
        delete server_;
        delete client_;
    }
    /// The server / client half, created on first use.
    sm::ScriptSide *server() { return half(server_, entry_->createServer); }
    sm::ScriptSide *client() { return half(client_, entry_->createClient); }
    /// The class registration.
    const SplitEntry *entry() const { return entry_; }
    /// The reassembler for split messages arriving on a side.
    wire::Assembler &assembler(Side side) { return side == Side::Server ? serverParts_ : clientParts_; }

private:
    sm::ScriptSide *half(sm::ScriptSide *&slot, sm::ScriptSide *(*create)()) {
        if (!slot && create) {
            slot = create();
            // The halves share the instance's handle, so GUIs and triggers a half
            // creates are owned by (and cleaned up with) the instance.
            sm::ScriptAccess::setSelf(slot, Value::borrow(self().handle()));
        }
        return slot;
    }

    const SplitEntry *entry_;
    sm::ScriptSide *server_ = nullptr;
    sm::ScriptSide *client_ = nullptr;
    wire::Assembler serverParts_, clientParts_;
};

/// A Thunk calling member M of half T on side S.
template <class T, Side S, auto M> Value sideThunk(sm::ScriptClass *obj, const Value &args) {
    auto *split = static_cast<SplitScript *>(obj);
    sm::ScriptSide *half = S == Side::Server ? split->server() : split->client();
    return invokeMember(static_cast<T *>(half), M, args);
}

/// client_onDestroy for split classes: runs the client half's onDestroy, then frees what the script owned.
inline Value splitClientDestroyed(sm::ScriptClass *obj, const Value &) {
    auto *split = static_cast<SplitScript *>(obj);
    if (split->entry()->clientDestroy) split->entry()->clientDestroy(split->client());
    releaseOwnedBy(obj->self().handle(), true);
    return Value();
}


/// Reads a handler's message type and whether it takes a sender.
template <class F> struct HandlerTraits {
    static_assert(sizeof(F) == 0, ".on<>() takes a member function: void handler(const Message &) "
                                  "(server halves may add a Player sender parameter)");
};
template <class C, class A> struct HandlerTraits<void (C::*)(A)> {
    using Message = remove_cvref_t<A>;
    static constexpr bool kSender = false;
};
template <class C, class A, class P> struct HandlerTraits<void (C::*)(A, P)> {
    static_assert(is_same_v<remove_cvref_t<P>, sm::Player>, "a handler's second parameter is the sending sm::Player");
    using Message = remove_cvref_t<A>;
    static constexpr bool kSender = true;
};

/// Decodes a message and calls handler H on the half.
template <class T, auto H> bool handlerThunk(sm::ScriptSide *half, wire::Reader &r, const Value &sender) {
    using Traits = HandlerTraits<decltype(H)>;
    typename Traits::Message msg{};
    wire::decode(r, msg);
    if (!r.done()) return false;
    T *obj = static_cast<T *>(half);
    if constexpr (Traits::kSender) (obj->*H)(msg, sm::Player(sender));
    else (obj->*H)(msg);
    return true;
}

/// Finds the half's handler for an incoming message and runs it. Anything that doesn't fit
/// (malformed, unknown, built from another definition) is logged and dropped, so a remote
/// player's build can never trap this mod.
inline void deliver(SplitScript *split, Side side, wire::Packet packet, const Value &sender) {
    const SplitEntry *e = split->entry();
    bool server = side == Side::Server;
    const char *half = server ? "server" : "client";
    if (packet.kind == wire::PacketKind::Chunk) {
        String whole;
        switch (split->assembler(side).add(sender, packet.bytes.view(), whole)) {
        case wire::Assembler::Result::Pending: return;
        case wire::Assembler::Result::Error:
            sm::log::error("{}: the {} half got a broken or out-of-order message part; dropped", e->name, half);
            return;
        case wire::Assembler::Result::Complete:
            packet.bytes = move(whole);
            packet.kind = wire::PacketKind::Whole;
        }
    }
    wire::Reader r(packet.bytes.view(), packet.objects);
    uint32_t name = r.u32(), schema = r.u32();
    if (packet.kind != wire::PacketKind::Whole || !r.ok()) {
        sm::log::error("{}: the {} half got a malformed message; dropped", e->name, half);
        return;
    }
    for (const HandlerEntry &h : server ? e->serverHandlers : e->clientHandlers) {
        if (h.type->name != name) continue;
        if (h.type->schema != schema) {
            sm::log::error("{}: {} arrived with a different definition than this build's (is the sender on another "
                           "version of the mod?); dropped",
                           e->name, h.type->display);
            return;
        }
        if (!h.fn(server ? split->server() : split->client(), r, sender))
            sm::log::error("{}: a malformed {} reached the {} half; dropped", e->name, h.type->display, half);
        return;
    }
    if (const wire::TypeInfo *t = wire::findType(name))
        sm::log::error("{}: the {} half has no handler for {} (add .on<>() for it); dropped", e->name, half, t->display);
    else
        sm::log::error("{}: the {} half got a message type this build doesn't know (is the sender on another version "
                       "of the mod?); dropped",
                       e->name, half);
}

/// The method receiving typed messages on side S.
template <Side S> Value inboxThunk(sm::ScriptClass *obj, const Value &args) {
    deliver(static_cast<SplitScript *>(obj), S, wire::readPacket(args[1]), args[2]);
    return Value();
}

/// client_onClientDataUpdate for split classes: delivers synced typed state, or passes
/// other data to the client half's onClientDataUpdate.
inline Value clientDataThunk(sm::ScriptClass *obj, const Value &args) {
    auto *split = static_cast<SplitScript *>(obj);
    Value data = args[1];
    wire::Packet packet = wire::readPacket(data);
    if (packet.kind != wire::PacketKind::None) deliver(split, Side::Client, move(packet), Value());
    else if (split->entry()->clientData)
        split->entry()->clientData(split->client(), data, static_cast<int>(args[2].toNumber()));
    return Value();
}

/// The split class registered as `name`, created on first use.
inline SplitEntry &splitEntry(const char *name) {
    for (ClassEntry *e : classes())
        if (e->split && StringView(e->name) == StringView(name)) return *static_cast<SplitEntry *>(e);
    auto *e = new SplitEntry();
    e->name = name;
    e->split = true;
    e->create = [](const ClassEntry *c) -> sm::ScriptClass * {
        return new SplitScript(static_cast<const SplitEntry *>(c));
    };
    e->methods.push({"client_onDestroy", &splitClientDestroyed, Side::Any});
    classes().push(e);
    return *e;
}

/// Traps the mod with a registration error.
[[noreturn]] inline void classError(StringView message) {
    atl_raw_abort(message.data(), static_cast<int>(message.size()));
    __builtin_unreachable();
}

/// Checks mistakes that span translation units, which no static_assert can see:
/// two classes with one name, or a method registered by both halves. Runs when the
/// game first asks for the class.
inline void validateClass(StringView name, const ClassEntry *entry, const ClassEntry *duplicate) {
    if (duplicate) classError(String("atl: two C++ classes are registered as \"") + name + "\"");
    if (!entry->split) return;
    auto *split = static_cast<const SplitEntry *>(entry);
    for (size_t i = 0; i < split->methods.size(); i++)
        for (size_t j = i + 1; j < split->methods.size(); j++)
            if (StringView(split->methods[i].name) == StringView(split->methods[j].name))
                classError(String("atl: split class \"") + name + "\" registers method \"" + split->methods[i].name +
                           "\" twice (both halves, or a callback also added with .method<>())");
}

} // namespace detail

/// The registration of one half of a split class, returned by ATL_SERVER_CLASS / ATL_CLIENT_CLASS.
template <class T, detail::Side S> class SideDef {
    static constexpr bool kServer = S == detail::Side::Server;

public:
    /// Registers T as the server or client half of `className`, with every callback it overrides.
    SideDef(const char *className, const char *typeName) : entry_(detail::splitEntry(className)) {
        static_assert(!is_base_of_v<sm::ScriptClass, T>,
                      "a split-class half derives from ServerShapeClass / ClientShapeClass, not ShapeClass");
        ATL_CB_PICK_ALL(ATL_NO_PREFIX, onCreate, onDestroy, onRefresh, onFixedUpdate, onUpdate, onClientDataUpdate,
                        onLocalPlayerChangedWorld, onInteract, canInteract, onTinker, canTinker, onAction, canErase,
                        canCarry, onProjectile, onMelee, onCollision, onInteractThroughJoint)
        ATL_CB_PICK_ALL(ATL_NO_PREFIX, canInteractThroughJoint, getAvailableParentConnectionCount,
                        getAvailableChildConnectionCount, onChildJointRemoved, onReceiveUpdate, onUnload,
                        onSledgehammer, onExplosion, onWorldChanged)
        if constexpr (kServer) {
            static_assert(is_base_of_v<sm::ServerShapeClass, T>, "ATL_SERVER_CLASS: T must derive from sm::ServerShapeClass");
            static_assert(!is_base_of_v<sm::ClientShapeClass, T>, "ATL_SERVER_CLASS: T can't also be a client half");
            ATL_CB_PICK_ALL(ATL_CLIENT_ONLY, onUpdate, onClientDataUpdate, onLocalPlayerChangedWorld, onInteract,
                            canInteract, onTinker, canTinker, onAction, canCarry, onInteractThroughJoint,
                            canInteractThroughJoint, getAvailableParentConnectionCount,
                            getAvailableChildConnectionCount, onChildJointRemoved)
            if (entry_.createServer) detail::classError("atl: a split class has two server halves");
            entry_.createServer = []() -> sm::ScriptSide * { return new T(); };
            entry_.serverType = typeName;
        } else {
            static_assert(is_base_of_v<sm::ClientShapeClass, T>, "ATL_CLIENT_CLASS: T must derive from sm::ClientShapeClass");
            static_assert(!is_base_of_v<sm::ServerShapeClass, T>, "ATL_CLIENT_CLASS: T can't also be a server half");
            ATL_CB_PICK_ALL(ATL_SERVER_ONLY, onReceiveUpdate, onUnload, onSledgehammer, onExplosion, onWorldChanged)
            if (entry_.createClient) detail::classError("atl: a split class has two client halves");
            entry_.createClient = []() -> sm::ScriptSide * { return new T(); };
            entry_.clientDestroy = [](sm::ScriptSide *s) { static_cast<T *>(s)->onDestroy(); };
            entry_.clientData = [](sm::ScriptSide *s, const Value &data, int channel) {
                static_cast<T *>(s)->onClientDataUpdate(data, channel);
            };
            entry_.clientType = typeName;
        }
        addCallbacks();
    }

    /// Adds a network target or other custom method of this half. It only runs on this
    /// half's side: a call that arrives on the other side is logged and dropped.
    template <auto M> SideDef &method(const char *name) {
        entry_.methods.push({name, &detail::sideThunk<T, S, M>, pin_});
        return *this;
    }

    /// Adds a typed-message handler: `void handler(const Message &)`, where Message is a
    /// plain struct (server halves may take a second `Player sender`). The other half sends
    /// it with network().send(Message{...}), or sync().
    template <auto H> SideDef &on() {
        using Traits = detail::HandlerTraits<decltype(H)>;
        using Message = typename Traits::Message;
        wire::checkMessage<Message>();
        static_assert(kServer || !Traits::kSender, "only server-half handlers get a sender: clients only hear from the server");
        (void)wire::registered<Message>;
        const wire::TypeInfo *type = &wire::typeInfo<Message>();
        Vector<detail::HandlerEntry> &handlers = kServer ? entry_.serverHandlers : entry_.clientHandlers;
        for (const detail::HandlerEntry &h : handlers)
            if (h.type == type)
                detail::classError(String("atl: split class \"") + entry_.name + "\" has two handlers for " + type->display);
        if (handlers.empty())
            entry_.methods.push({kServer ? wire::kServerInbox : wire::kClientInbox, &detail::inboxThunk<S>, S});
        if constexpr (!kServer) hookClientData();
        handlers.push({type, &detail::handlerThunk<T, H>});
        return *this;
    }

private:
    /// Registers every callback the half overrides. These aren't pinned to a side, since the
    /// game only calls them on theirs.
    void addCallbacks() {
        pin_ = detail::Side::Any;
        if constexpr (kServer) {
            ATL_CB_PICK_ALL(ATL_SERVER_CB, onCreate, onDestroy, onRefresh, onFixedUpdate, onReceiveUpdate, canErase,
                            onUnload, onSledgehammer, onProjectile, onMelee, onExplosion, onCollision, onWorldChanged)
        } else {
            // client_onDestroy is always defined (splitClientDestroyed).
            ATL_CB_PICK_ALL(ATL_CLIENT_CB, onCreate, onRefresh, onFixedUpdate, onUpdate, onLocalPlayerChangedWorld,
                            onInteract, canInteract, onTinker, canTinker, onAction, canErase, canCarry,
                            onProjectile, onMelee, onCollision)
            // onClientDataUpdate shares the game callback with sync() delivery (clientDataThunk).
            if constexpr (!is_same_v<decltype(&T::onClientDataUpdate), decltype(&sm::ClientShapeClass::onClientDataUpdate)>)
                hookClientData();
            ATL_CB_PICK_ALL(ATL_CLIENT_CB, onInteractThroughJoint, canInteractThroughJoint,
                            getAvailableParentConnectionCount, getAvailableChildConnectionCount, onChildJointRemoved)
        }
        pin_ = S;
    }

    /// Registers client_onClientDataUpdate once.
    void hookClientData() {
        if (entry_.clientDataHooked) return;
        entry_.clientDataHooked = true;
        entry_.methods.push({"client_onClientDataUpdate", &detail::clientDataThunk, detail::Side::Any});
    }

    detail::SplitEntry &entry_;
    detail::Side pin_ = S;
};
#undef ATL_CALLBACK
#undef ATL_CALLBACKS
#undef ATL_CB_PICK_ALL
#undef ATL_SERVER_CB
#undef ATL_CLIENT_CB
#undef ATL_NO_PREFIX
#undef ATL_CLIENT_ONLY
#undef ATL_SERVER_ONLY

/// Registers T as a half of `className`; used by ATL_SERVER_CLASS / ATL_CLIENT_CLASS.
template <class T, detail::Side S> SideDef<T, S> &defineSide(const char *className, const char *typeName) {
    static SideDef<T, S> def(className, typeName);
    return def;
}

} // namespace atl

/// Token pasting helpers.
#define ATL_CAT_(a, b) a##b
#define ATL_CAT(a, b) ATL_CAT_(a, b)

/// Registers script class T under its own name, so Lua can ask for it with scriptClass("T").
/// Chain .method<&T::name>("name") to add custom methods.
#define ATL_CLASS(T) [[maybe_unused]] static ::atl::ClassDef<T> &ATL_CAT(atl_class_, T) = ::atl::defineClass<T>(#T)

/// Register T as the server / client half of split class `Name` (see ServerShapeClass).
/// Each half may be in its own file. Chain .on<&T::handler>() and .method<>().
#define ATL_SERVER_CLASS(Name, T)                                                                                      \
    [[maybe_unused]] static ::atl::SideDef<T, ::atl::detail::Side::Server> &ATL_CAT(atl_server_, T) =                 \
        ::atl::defineSide<T, ::atl::detail::Side::Server>(#Name, #T)
#define ATL_CLIENT_CLASS(Name, T)                                                                                      \
    [[maybe_unused]] static ::atl::SideDef<T, ::atl::detail::Side::Client> &ATL_CAT(atl_client_, T) =                 \
        ::atl::defineSide<T, ::atl::detail::Side::Client>(#Name, #T)

/// Registers T as the mod-wide lifecycle object (see atl::Mod).
#define ATL_MOD(T)                                                                                                     \
    static T atl_mod_instance;                                                                                         \
    [[maybe_unused]] static bool atl_mod_registered = (::atl::detail::mod() = &atl_mod_instance, true)


/// Runs static constructors; generated by the linker.
extern "C" void __wasm_call_ctors(void);

extern "C" {

/// Module initializer the loader calls once before anything else: runs static constructors.
__attribute__((weak, export_name("_initialize"))) void atl_initialize(void) {
    static bool done = false;
    if (done) return;
    done = true;
    __wasm_call_ctors();
}
/// Describes class `name` to the loader: its id and the methods the game-side class gets.
/// Returns nil if no such class is registered.
__attribute__((weak, export_name("atl_class_describe"))) atl_value atl_class_describe(atl_value nameHandle) {
    atl::String name = atl::Value::borrow(nameHandle).toString();
    auto &list = atl::detail::classes();
    int found = -1;
    for (size_t i = 0; i < list.size(); i++) {
        if (name != atl::StringView(list[i]->name)) continue;
        if (found >= 0) atl::detail::validateClass(name, list[found], list[i]);
        found = static_cast<int>(i);
    }
    if (found < 0) return 0;
    atl::detail::validateClass(name, list[found], nullptr);
    atl::Value methods = atl::Value::table();
    for (auto &m : list[found]->methods) methods.append(atl::StringView(m.name));
    atl::Value desc = atl::Value::table();
    desc.set("id", found).set("methods", methods);
    return desc.release();
}
/// Calls method `method` (1-based) of class `classId` for script instance `self`,
/// creating the C++ object on first use.
__attribute__((weak, export_name("atl_class_call"))) atl_value atl_class_call(int classId, int method,
                                                                              atl_value self, atl_value args) {
    auto &list = atl::detail::classes();
    if (classId < 0 || static_cast<size_t>(classId) >= list.size()) atl_abort("atl: bad class id");
    atl::detail::ClassEntry *cls = list[classId];
    if (method < 1 || static_cast<size_t>(method) > cls->methods.size()) atl_abort("atl: bad method index");
    const atl::detail::MethodEntry &entry = cls->methods[method - 1];
    if (entry.side != atl::detail::Side::Any && (entry.side == atl::detail::Side::Server) != sm::isServer()) {
        auto *split = static_cast<const atl::detail::SplitEntry *>(cls);
        bool server = entry.side == atl::detail::Side::Server;
        sm::log::error("{}.{} belongs to the {} half ({}) but was called on the {}; ignored", cls->name, entry.name,
                       server ? "server" : "client", server ? split->serverType : split->clientType,
                       server ? "client" : "server");
        return 0;
    }

    auto &inst = atl::detail::instances();
    while (inst.size() <= static_cast<size_t>(self)) inst.push({});
    atl::detail::Instance &slot = inst[self];
    if (!slot.obj) {
        slot.obj = cls->create(cls);
        slot.classId = classId;
        sm::ScriptAccess::setSelf(slot.obj, atl::Value::borrow(self));
    }
    atl::detail::collectGraveyard();
    atl_value saved = atl::detail::currentSelf();
    atl::detail::currentSelf() = self;
    atl::Value result = entry.thunk(slot.obj, atl::Value::borrow(args));
    atl::detail::currentSelf() = saved;
    return result.release();
}

/// Destroys the C++ object of a script instance once both its sides are gone.
__attribute__((weak, export_name("atl_class_release"))) void atl_class_release(atl_value self) {
    auto &inst = atl::detail::instances();
    if (self < 0 || static_cast<size_t>(self) >= inst.size()) return;
    atl::detail::releaseOwnedBy(self, false);
    delete inst[self].obj;
    inst[self] = {};
}

/// Terrain fast paths: plain numbers in and out, no handle table (see TerrainScript).
__attribute__((weak, export_name("atl_terrain_height"))) double atl_terrain_height(double x, double y, int lod) {
    sm::TerrainScript *t = sm::TerrainScript::current();
    return t ? t->GetHeightAt(x, y, lod) : 0;
}
__attribute__((weak, export_name("atl_terrain_clutter"))) int atl_terrain_clutter(double x, double y) {
    sm::TerrainScript *t = sm::TerrainScript::current();
    return t ? t->GetClutterIdxAt(x, y) : -1;
}

/// Exports the ATL_MOD lifecycle callbacks the loader calls.
#define ATL_LIFECYCLE(name, params, args)                                                                              \
    __attribute__((weak, export_name(#name))) void atl_mod_##name params {                                             \
        if (atl::Mod *m = atl::detail::mod()) m->name args;                                                            \
    }
ATL_LIFECYCLE(server_onCreate, (void), ())
ATL_LIFECYCLE(server_onFixedUpdate, (double dt), (dt))
ATL_LIFECYCLE(server_onDestroy, (void), ())
ATL_LIFECYCLE(client_onCreate, (void), ())
ATL_LIFECYCLE(client_onFixedUpdate, (double dt), (dt))
ATL_LIFECYCLE(client_onUpdate, (double dt), (dt))
ATL_LIFECYCLE(client_onDestroy, (void), ())
#undef ATL_LIFECYCLE

} // extern "C"
