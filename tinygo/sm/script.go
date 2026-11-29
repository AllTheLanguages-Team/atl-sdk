// Script classes: the Go base types for parts, tools, characters, worlds, games and
// terrain, split server/client classes, and the registration functions that expose them.
// Copyright (c) 2026 The ATL Team.

package sm

import (
	"reflect"

	"atl"
	"atl/sm/log"
	"atl/sys"
	"atl/wire"
)

// What a tool's client_onEquippedUpdate returns: whether to stop the primary (left click) and
// secondary (right click) input from also doing the game's default action.
type InputBlock struct {
	Primary, Secondary bool
}

// The base of every script class. One Go object exists for each instance of the script, for
// example one per placed part. Embed it through ShapeClass, ToolClass and the others, and define
// the callbacks you need (see ScriptCallbacks): only the ones you define exist on the game-side
// class, so an unused callback costs nothing.
//
// Server* callbacks run only on the server and Client* callbacks only on clients. Callbacks keep
// the game's names: server_onCreate is ServerOnCreate.
type ScriptClass struct {
	self atl.Value
}

// The Lua script instance, `self` in a Lua script.
//
// Returns: the instance.
func (s *ScriptClass) Self() atl.Value { return s.self }

// `self.network`, for calling methods between the server and client sides of this script.
//
// Returns: the network.
func (s *ScriptClass) Network() Network { return atl.FieldAs[Network](s.self, "network") }

// `self.data`: the data in the class's JSON definition, such as a part's "data" block.
//
// Returns: the data table, or nil.
func (s *ScriptClass) Data() atl.Value { return s.self.Field("data") }

// [server] `self.storage`: data kept with the object and loaded again next time it loads.
//
// Returns: the storage.
func (s *ScriptClass) Storage() Storage { return atl.FieldAs[Storage](s.self, "storage") }

// Calls the Lua base class's version of a method, when the class extends a Lua class (the `base`
// argument of scriptClass). Does nothing if the base has no such method.
//
// Parameters:
//   - method: the method's name.
//   - args: the arguments to pass.
//
// Returns: the base method's result, or R() if there is none.
func (s *ScriptClass) CallBase(method string, args ...any) atl.Value {
	fn := s.self.Field("__atlBase")
	if !fn.IsNil() {
		fn = fn.Field(method)
	}
	if fn.IsNil() {
		return atl.Value{}
	}
	return fn.Call(append([]any{s.self}, args...)...)
}

// The callbacks every script class can define.
type ScriptCallbacks interface {
	// Called once on the server when the object is created or loaded.
	ServerOnCreate()

	// Called once on each client when the object is created or loaded there.
	ClientOnCreate()

	// Called on the server when the object is destroyed or unloaded.
	ServerOnDestroy()

	// Called on each client when the object is destroyed or unloaded there.
	ClientOnDestroy()

	// Called on the server after the script is reloaded, in dev mode.
	ServerOnRefresh()

	// Called on each client after the script is reloaded, in dev mode.
	ClientOnRefresh()

	// Called on the server every physics tick, 40 times a second.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	ServerOnFixedUpdate(dt float64)

	// Called on each client every physics tick, 40 times a second.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	ClientOnFixedUpdate(dt float64)

	// Called on each client every rendered frame. Use it for visuals; use client_onFixedUpdate for
	// logic.
	//
	// Parameters:
	//   - dt: the time since the last frame, in seconds.
	ClientOnUpdate(dt float64)

	// Called on clients with the data the server set with Network.SetClientData(), and on joining.
	//
	// Parameters:
	//   - data: the value the server set: any Lua value, such as a table, number or string.
	//   - channel: the channel it was set on, 1 or 2.
	ClientOnClientDataUpdate(data atl.Value, channel int)

	// Called on the server when the object receives a network update.
	ServerOnReceiveUpdate()

	// Called on the client when the local player moves to another world.
	//
	// Parameters:
	//   - world: the world the player moved to.
	ClientOnLocalPlayerChangedWorld(world World)
}

// The script of a part or block: register it with Class and point the part's "scripted" entry at
// it.
type ShapeClass struct{ ScriptClass }

// The shape this script runs on.
//
// Returns: the shape.
func (s *ShapeClass) Shape() Shape { return atl.FieldAs[Shape](s.self, "shape") }

// The shape's interactable: its connections, power and active state.
//
// Returns: the interactable.
func (s *ShapeClass) Interactable() Interactable {
	return atl.FieldAs[Interactable](s.self, "interactable")
}

// The callbacks a ShapeClass can define.
type ShapeCallbacks interface {
	ScriptCallbacks

	// Called on the client when a player presses or releases the interact key (E) while looking at the
	// part. Defining it makes the part interactable.
	//
	// Parameters:
	//   - character: the character of the player who interacted.
	//   - pressed: true on press, false on release.
	ClientOnInteract(character Character, pressed bool)

	// Called on the client to ask whether the player may interact with the part right now. Also the
	// place to set the interaction text with gui.Interaction().
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow interacting.
	ClientCanInteract(character Character) bool

	// Called on the client when a player presses or releases the tinker key (U) on the part.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: true on press, false on release.
	ClientOnTinker(character Character, pressed bool)

	// Called on the client to ask whether the player may tinker with the part right now.
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow tinkering.
	ClientCanTinker(character Character) bool

	// Called on the client for movement and other input while a player is seated in the part.
	//
	// Parameters:
	//   - action: the input action, from sm.interactable.actions.
	//   - pressed: true on press, false on release.
	ClientOnAction(action int, pressed bool)

	// Called on the server to ask whether the part may be removed right now.
	//
	// Returns: true to allow removing it.
	ServerCanErase() bool

	// Called on the client to ask whether the player may remove the part right now.
	//
	// Returns: true to allow removing it.
	ClientCanErase() bool

	// Called on the client to ask whether the player may pick the part up and carry it.
	//
	// Returns: true to allow carrying it.
	ClientCanCarry() bool

	// Called on the server when the part unloads because its cell unloads.
	ServerOnUnload()

	// Called on the server when a player hits the part with a sledgehammer.
	ServerOnSledgehammer()

	// Called on the server when a projectile hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the projectile type, its damage, shooter and so on.
	ServerOnProjectile(hit ProjectileHit)

	// Called on clients when a projectile hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the projectile type, its damage, shooter and so on.
	ClientOnProjectile(hit ProjectileHit)

	// Called on the server when a melee attack hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ServerOnMelee(hit MeleeHit)

	// Called on clients when a melee attack hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ClientOnMelee(hit MeleeHit)

	// Called on the server when an explosion hits the part.
	//
	// Parameters:
	//   - center: where the explosion was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	ServerOnExplosion(center Vec3, destructionLevel, damage int)

	// Called on the server when the part collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	ServerOnCollision(hit CollisionHit)

	// Called on clients when the part collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	ClientOnCollision(hit CollisionHit)

	// Called on the client when a player interacts with the part through one of its child joints, such
	// as a bearing on it.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: always true.
	//   - joint: the joint interacted through.
	ClientOnInteractThroughJoint(character Character, pressed bool, joint Joint)

	// Called on the client to ask whether the player may interact through a child joint.
	//
	// Parameters:
	//   - character: the player's character.
	//   - joint: the child joint, such as a bearing, the player is looking at.
	//
	// Returns: true to allow it.
	ClientCanInteractThroughJoint(character Character, joint Joint) bool

	// Called on the client to ask how many more parents of a connection type the part may have. Only
	// called when the class's maxParentCount field is 1 or more.
	//
	// Parameters:
	//   - flags: the connection type.
	//
	// Returns: how many more are allowed; 0 allows none.
	ClientGetAvailableParentConnectionCount(flags Connection) int

	// Called on the client to ask how many more children of a connection type the part may have. Only
	// called when the class's maxChildCount field is 1 or more.
	//
	// Parameters:
	//   - flags: the connection type.
	//
	// Returns: how many more are allowed; 0 allows none.
	ClientGetAvailableChildConnectionCount(flags Connection) int

	// Called on the client when a joint attached to the part is removed.
	//
	// Parameters:
	//   - joint: the joint that was removed. It may already be gone from the world.
	ClientOnChildJointRemoved(joint Joint)

	// Called on the server when the part moves to another world, through a portal.
	ServerOnWorldChanged()
}

// The script of a tool, such as a gun or a hammer.
type ToolClass struct{ ScriptClass }

// The tool this script runs on.
//
// Returns: the tool.
func (s *ToolClass) Tool() Tool { return atl.FieldAs[Tool](s.self, "tool") }

// The player holding the tool.
//
// Returns: the player.
func (s *ToolClass) Owner() Player { return s.Tool().Owner() }

// Whether this client is the one whose player owns the tool.
//
// Returns: true on the owner's client.
func (s *ToolClass) IsLocal() bool { return s.Tool().IsLocal() }

// Whether the tool is in the player's hands.
//
// Returns: true while it's equipped.
func (s *ToolClass) IsEquipped() bool { return s.Tool().IsEquipped() }

// The callbacks a ToolClass can define.
type ToolCallbacks interface {
	ScriptCallbacks

	// Called on clients when the player equips the tool.
	//
	// Parameters:
	//   - animate: true if the equip animation should play.
	ClientOnEquip(animate bool)

	// Called on clients when the player puts the tool away.
	//
	// Parameters:
	//   - animate: true if the unequip animation should play.
	ClientOnUnequip(animate bool)

	// Called on the owner's client every frame while the tool is equipped, with the state of the
	// primary and secondary inputs.
	//
	// Parameters:
	//   - primaryState: the primary input (left click), from sm.tool.interactState.
	//   - secondaryState: the secondary input (right click), from sm.tool.interactState.
	//
	// Returns: which inputs to stop from also doing the game's default action.
	ClientOnEquippedUpdate(primaryState, secondaryState int) InputBlock

	// Called on the owner's client when the player presses the toggle key (Q).
	//
	// Returns: true to consume the key.
	ClientOnToggle() bool

	// Called on the owner's client when the player presses the reload key (R).
	//
	// Returns: true to consume the key.
	ClientOnReload() bool

	// Called on the client to ask whether the player may equip the tool right now.
	//
	// Returns: true to allow equipping it.
	ClientCanEquip() bool
}

// The script of a character type, for custom creatures and NPCs.
type CharacterClass struct{ ScriptClass }

// The character this script runs on.
//
// Returns: the character.
func (s *CharacterClass) Character() Character { return atl.FieldAs[Character](s.self, "character") }

// The callbacks a CharacterClass can define.
type CharacterCallbacks interface {
	ScriptCallbacks

	// Called on clients when the character's model has loaded, so effects and animations can start.
	ClientOnGraphicsLoaded()

	// Called on clients when the character's model unloads.
	ClientOnGraphicsUnloaded()

	// Called on the client when a player presses or releases the interact key on the character.
	//
	// Parameters:
	//   - character: the interacting player's character.
	//   - pressed: true on press, false on release.
	ClientOnInteract(character Character, pressed bool)

	// Called on the client to ask whether the player may interact with the character right now.
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow interacting.
	ClientCanInteract(character Character) bool

	// Called on clients for events in the character's animations, such as a footstep.
	//
	// Parameters:
	//   - event: the event's name.
	ClientOnEvent(event string)

	// Called on clients when a projectile hits the character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	ClientOnProjectile(hit ProjectileHit)

	// Called on clients when a melee attack hits the character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ClientOnMelee(hit MeleeHit)

	// Called on clients when the character collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	ClientOnCollision(hit CollisionHit)
}

// The script of a harvestable: trees, rocks, crops and other things placed by the world.
type HarvestableClass struct{ ScriptClass }

// The harvestable this script runs on.
//
// Returns: the harvestable.
func (s *HarvestableClass) Harvestable() Harvestable {
	return atl.FieldAs[Harvestable](s.self, "harvestable")
}

// The callbacks a HarvestableClass can define.
type HarvestableCallbacks interface {
	ScriptCallbacks

	// Called on the server when the harvestable unloads because its cell unloads.
	ServerOnUnload()

	// Called on the client when a player presses or releases the interact key on the harvestable.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: true on press, false on release.
	ClientOnInteract(character Character, pressed bool)

	// Called on the client to ask whether the player may interact with the harvestable right now.
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow interacting.
	ClientCanInteract(character Character) bool

	// Called on the client for input actions.
	//
	// Parameters:
	//   - action: the input action.
	//   - pressed: true on press, false on release.
	ClientOnAction(action int, pressed bool)

	// Called on the server to ask whether the harvestable may be removed right now.
	//
	// Returns: true to allow removing it.
	ServerCanErase() bool

	// Called on the client to ask whether the player may remove the harvestable right now.
	//
	// Returns: true to allow removing it.
	ClientCanErase() bool

	// Called on the server when a player removes the harvestable, for example by picking it.
	//
	// Parameters:
	//   - player: the player who removed it, if a player did.
	ServerOnRemoved(player Player)

	// Called on the server when the harvestable catches fire.
	ServerOnIgnite()

	// Called on the server when the harvestable starts floating in water.
	ServerOnFloating()

	// Called on the server when a projectile hits the harvestable.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	ServerOnProjectile(hit ProjectileHit)

	// Called on clients when a projectile hits the harvestable.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	ClientOnProjectile(hit ProjectileHit)

	// Called on the server when a melee attack hits the harvestable, such as an axe on a tree.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ServerOnMelee(hit MeleeHit)

	// Called on clients when a melee attack hits the harvestable.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ClientOnMelee(hit MeleeHit)

	// Called on the server when an explosion hits the harvestable.
	//
	// Parameters:
	//   - center: where the explosion was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	ServerOnExplosion(center Vec3, destructionLevel, damage int)

	// Called on the server when something collides with the harvestable.
	//
	// Parameters:
	//   - hit: what hit it, where, and how hard.
	ServerOnCollision(hit CollisionHit)

	// Called on clients when something collides with the harvestable.
	//
	// Parameters:
	//   - hit: what hit it, where, and how hard.
	ClientOnCollision(hit CollisionHit)
}

// The script of a unit: the AI that controls a creature's character. Server only.
type UnitClass struct{ ScriptClass }

// The unit this script runs on.
//
// Returns: the unit.
func (s *UnitClass) Unit() Unit { return atl.FieldAs[Unit](s.self, "unit") }

// The callbacks a UnitClass can define.
type UnitCallbacks interface {
	ScriptCallbacks

	// Called on the server for each AI update, where the unit decides what to do.
	//
	// Parameters:
	//   - dt: the time since the last update, in seconds.
	ServerOnUnitUpdate(dt float64)

	// Called on the server when a projectile hits the unit's character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	ServerOnProjectile(hit ProjectileHit)

	// Called on the server when a melee attack hits the unit's character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ServerOnMelee(hit MeleeHit)

	// Called on the server when an explosion hits the unit's character.
	//
	// Parameters:
	//   - center: where the explosion was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	ServerOnExplosion(center Vec3, destructionLevel, damage int)

	// Called on the server when the unit's character collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	ServerOnCollision(hit CollisionHit)

	// Called on the server when the unit's character is crushed between objects.
	ServerOnCollisionCrush()

	// Called on the server when the unit's character is painted.
	//
	// Parameters:
	//   - color: the new color.
	ServerOnCharacterChangedColor(color Color)
}

// The player script: the game's player class, one instance per player.
type PlayerClass struct{ ScriptClass }

// The player this script runs on.
//
// Returns: the player.
func (s *PlayerClass) Player() Player { return atl.FieldAs[Player](s.self, "player") }

// The callbacks a PlayerClass can define.
type PlayerCallbacks interface {
	ScriptCallbacks

	// Called on the client when the player presses or releases the interact key on a character.
	//
	// Parameters:
	//   - character: the character interacted with.
	//   - pressed: true on press, false on release.
	ClientOnInteract(character Character, pressed bool)

	// Called on the client when the player presses the cancel key (Escape).
	ClientOnCancel()

	// Called on the client when the player presses the key to skip a dialog.
	ClientOnSkipDialog()

	// Called on the client when the player presses the reload key (R).
	ClientOnReload()

	// Called on the server when a projectile hits the player's character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	ServerOnProjectile(hit ProjectileHit)

	// Called on the server when a melee attack hits the player's character.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	ServerOnMelee(hit MeleeHit)

	// Called on the server when an explosion hits the player's character.
	//
	// Parameters:
	//   - center: where the explosion was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	ServerOnExplosion(center Vec3, destructionLevel, damage int)

	// Called on the server when the player's character collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	ServerOnCollision(hit CollisionHit)

	// Called on the server when the player's character is crushed between objects.
	ServerOnCollisionCrush()

	// Called on the server when the player removes a shape, with what it gave back.
	//
	// Parameters:
	//   - items: the items the player received.
	ServerOnShapeRemoved(items atl.Value)

	// Called on the server when the player's inventory changes.
	//
	// Parameters:
	//   - inventory: the player's inventory, after the change.
	//   - changes: what changed: item uuids and how many were added or removed.
	ServerOnInventoryChanges(inventory Container, changes atl.Value)
}

// The script of a world: what happens as its cells load, and everything that hits anything in it.
type WorldClass struct{ ScriptClass }

// The world this script runs on.
//
// Returns: the world.
func (s *WorldClass) World() World { return atl.FieldAs[World](s.self, "world") }

// The callbacks a WorldClass can define.
type WorldCallbacks interface {
	ScriptCallbacks

	// Called on the server when the world unloads.
	ServerOnUnload()

	// Called on the server once, when the world's terrain is first generated.
	ServerOnTerrainCreated()

	// Called on the server when the world's terrain has loaded.
	ServerOnTerrainLoaded()

	// Called on clients when the world's terrain is first generated.
	ClientOnTerrainCreated()

	// Called on clients when the world's terrain has loaded.
	ClientOnTerrainLoaded()

	// Called on the server the first time a cell loads, so the script can place things in it.
	//
	// Parameters:
	//   - x: the cell's x coordinate.
	//   - y: the cell's y coordinate.
	ServerOnCellCreated(x, y int)

	// Called on the server each later time a cell loads.
	//
	// Parameters:
	//   - x: the cell's x coordinate.
	//   - y: the cell's y coordinate.
	ServerOnCellLoaded(x, y int)

	// Called on the server when a cell unloads.
	//
	// Parameters:
	//   - x: the cell's x coordinate.
	//   - y: the cell's y coordinate.
	ServerOnCellUnloaded(x, y int)

	// Called on clients when a cell loads.
	//
	// Parameters:
	//   - x: the cell's x coordinate.
	//   - y: the cell's y coordinate.
	ClientOnCellLoaded(x, y int)

	// Called on clients when a cell unloads.
	//
	// Parameters:
	//   - x: the cell's x coordinate.
	//   - y: the cell's y coordinate.
	ClientOnCellUnloaded(x, y int)

	// Called on the server when a part with an interactable is placed in the world.
	//
	// Parameters:
	//   - i: the interactable.
	ServerOnInteractableCreated(i Interactable)

	// Called on the server when a part with an interactable is removed from the world.
	//
	// Parameters:
	//   - i: the interactable.
	ServerOnInteractableDestroyed(i Interactable)

	// Called on the server when a projectile hits anything in the world.
	//
	// Parameters:
	//   - hit: what it hit, where, the projectile type and so on.
	ServerOnProjectile(hit WorldProjectileHit)

	// Called on clients when a projectile hits anything in the world.
	//
	// Parameters:
	//   - hit: what it hit, where, the projectile type and so on.
	ClientOnProjectile(hit WorldProjectileHit)

	// Called on the server when anything fires a projectile in the world.
	//
	// Parameters:
	//   - position: where it was fired from.
	//   - velocity: its direction and speed.
	//   - projectile: the projectile's name.
	//   - shooter: who fired it.
	//   - uuid: the projectile type's uuid.
	ServerOnProjectileFire(position, velocity Vec3, projectile string, shooter Target, uuid Uuid)

	// Called on the server when a melee attack hits anything in the world.
	//
	// Parameters:
	//   - hit: what it hit, where, the attacker and so on.
	ServerOnMelee(hit WorldMeleeHit)

	// Called on the server when an explosion happens anywhere in the world.
	//
	// Parameters:
	//   - center: where it was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	ServerOnExplosion(center Vec3, destructionLevel, damage int)

	// Called on the server for collisions anywhere in the world.
	//
	// Parameters:
	//   - hit: the two objects, where, and how hard.
	ServerOnCollision(hit WorldCollision)

	// Called on clients for collisions anywhere in the world.
	//
	// Parameters:
	//   - hit: the two objects, where, and how hard.
	ClientOnCollision(hit WorldCollision)

	// Called on the server when a player or creation removes voxel terrain, such as by digging.
	//
	// Parameters:
	//   - densityLoss: how much density each material lost.
	//   - positions: where the terrain was removed.
	ServerOnVoxelDestruction(densityLoss, positions atl.Value)

	// Called on the server when voxel terrain is added.
	//
	// Parameters:
	//   - densityGain: how much density each material gained.
	//   - positions: where the terrain was added.
	ServerOnVoxelConstruction(densityGain, positions atl.Value)

	// Called on the server when mining should spawn loot (see World.SetMiningConfig()).
	//
	// Parameters:
	//   - spawns: where to spawn loot, and which loot.
	ServerOnMining(spawns []MineSpawn)
}

// The script of a scriptable object: a script that runs without a part, character or anything else
// in the world.
type ScriptableObjectClass struct{ ScriptClass }

// The scriptable object this script runs on.
//
// Returns: the object.
func (s *ScriptableObjectClass) ScriptableObject() ScriptableObject {
	return atl.FieldAs[ScriptableObject](s.self, "scriptableObject")
}

// The values the object was created with.
//
// Returns: the params table, or nil.
func (s *ScriptableObjectClass) Params() atl.Value { return s.self.Field("params") }

// The callbacks a ScriptableObjectClass can define.
type ScriptableObjectCallbacks interface {
	ScriptCallbacks

	// Called on the server when the object unloads.
	ServerOnUnload()
}

// The script of a scriptable object that exists on one client only
// (clientscriptableobjects.Create()).
type ClientScriptableObjectClass struct{ ScriptClass }

// The scriptable object this script runs on.
//
// Returns: the object.
func (s *ClientScriptableObjectClass) ScriptableObject() ClientScriptableObject {
	return atl.FieldAs[ClientScriptableObject](s.self, "scriptableObject")
}

// The values the object was created with.
//
// Returns: the params table, or nil.
func (s *ClientScriptableObjectClass) Params() atl.Value { return s.self.Field("params") }

// A world's terrain generator. The file a world class names as its `terrainScript` runs once per
// generator thread, each in its own Lua state. Define what your terrain provides (see
// TerrainCallbacks); the game calls Init(), then Load() (or Create() when Load() returns false),
// then PrepareCell() before asking each cell's Get... functions. On the Lua side it's connected
// with sm.allthelanguages.terrainScript.
type TerrainScript struct{ ScriptClass }

// The terrain script the loader forwards the engine's calls to: the last one created.
var currentTerrain any

// The culling portals and zones that hide parts of the world the camera can't see.
type CullingZoneTree struct {
	Portals, Zones atl.Value
}

// The callbacks a TerrainScript can define.
type TerrainCallbacks interface {
	ScriptCallbacks

	// Called first on each generator thread.
	//
	// Parameters:
	//   - world: the world.
	//   - generatorIndex: which generator thread this is.
	Init(world World, generatorIndex int)

	// Loads terrain data saved earlier, usually with terraindata.Exists() and terraindata.Load().
	//
	// Returns: true if data was loaded; false makes the game call Create() instead.
	Load() bool

	// Generates terrain data for a new world. Save what you need with terraindata.Save().
	//
	// Parameters:
	//   - xMin: the lowest cell x coordinate.
	//   - xMax: the highest cell x coordinate.
	//   - yMin: the lowest cell y coordinate.
	//   - yMax: the highest cell y coordinate.
	//   - seed: the world's random seed.
	//   - data: the values the world was created with.
	Create(xMin, xMax, yMin, yMax, seed int, data atl.Value)

	// Called before the game asks for a cell's contents, to load whatever the cell needs.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//   - loadFlags: which contents are wanted, as bits: creations, surface, assets, nodes,
	//     harvestables, kinematics.
	PrepareCell(cellX, cellY, loadFlags int)

	// Gives the file path of a tile, by its uuid.
	//
	// Parameters:
	//   - tile: the tile's uuid.
	//
	// Returns: the tile file's path.
	GetTilePath(tile Uuid) string

	// Gives the terrain height at a point. Called for every vertex, so keep it fast.
	//
	// Parameters:
	//   - x: the x coordinate, in world space.
	//   - y: the y coordinate, in world space.
	//   - lod: the level of detail asked for.
	//
	// Returns: the height, in meters.
	GetHeightAt(x, y float64, lod int) float64

	// Gives the terrain color at a point.
	//
	// Parameters:
	//   - x: the x coordinate, in world space.
	//   - y: the y coordinate, in world space.
	//   - lod: the level of detail asked for.
	//
	// Returns: the color.
	GetColorAt(x, y float64, lod int) TerrainColor

	// Gives how much of each of the 8 ground materials is at a point.
	//
	// Parameters:
	//   - x: the x coordinate, in world space.
	//   - y: the y coordinate, in world space.
	//   - lod: the level of detail asked for.
	//
	// Returns: the 8 material weights.
	GetMaterialAt(x, y float64, lod int) MaterialWeights

	// Gives which clutter (grass, small plants) grows at a point.
	//
	// Parameters:
	//   - x: the x coordinate, in world space.
	//   - y: the y coordinate, in world space.
	//
	// Returns: the clutter index, or -1 for none.
	GetClutterIdxAt(x, y float64) int

	// Gives the material used for footstep and impact sounds at a point.
	//
	// Parameters:
	//   - x: the x coordinate, in world space.
	//   - y: the y coordinate, in world space.
	//
	// Returns: the material's name.
	GetEffectMaterialAt(x, y float64) string

	// Gives the assets (static meshes) in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//   - lod: the size class asked for.
	//
	// Returns: a list of asset tables, like terraintile.AssetsForCell() returns.
	GetAssetsForCell(cellX, cellY, lod int) atl.Value

	// Gives the nodes (named points for scripts) in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//
	// Returns: a list of node tables.
	GetNodesForCell(cellX, cellY int) atl.Value

	// Gives the creations (blueprints) in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//
	// Returns: a list of creation tables.
	GetCreationsForCell(cellX, cellY int) atl.Value

	// Gives the harvestables in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//   - lod: the size class asked for.
	//
	// Returns: a list of harvestable tables.
	GetHarvestablesForCell(cellX, cellY, lod int) atl.Value

	// Gives the kinematics (moving scenery) in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//   - lod: the size class asked for.
	//
	// Returns: a list of kinematic tables.
	GetKinematicsForCell(cellX, cellY, lod int) atl.Value

	// Gives the decals in a cell.
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//   - lod: the size class asked for.
	//
	// Returns: a list of decal tables.
	GetDecalsForCell(cellX, cellY, lod int) atl.Value

	// Gives a cell's tags, which scripts can read with cell.Tags().
	//
	// Parameters:
	//   - cellX: the cell's x coordinate.
	//   - cellY: the cell's y coordinate.
	//
	// Returns: the tags.
	GetTagsForCell(cellX, cellY int) []string

	// Gives the cells covered by ocean.
	//
	// Returns: a list of {cellX, cellY} pairs.
	GetOceanCells() atl.Value

	// Gives the cells with high level-of-detail models.
	//
	// Returns: a list of {x, y, z, effectName} entries.
	GetHLodCells() atl.Value

	// Gives the culling zones for the whole terrain.
	//
	// Returns: the portals and zones.
	GetCullingZoneTree() CullingZoneTree
}

// One parameter of a chat command: its type ("int", "string", ...), its name, and whether it's
// optional.
type ChatParam struct {
	Type     string
	Name     string
	Optional bool
}

// The game script of a custom game (gameClass): players joining and leaving, chat commands, and
// the game's own lifecycle.
type GameClass struct{ ScriptClass }

// The callbacks a GameClass can define.
type GameCallbacks interface {
	ScriptCallbacks

	// Called on the server when a player joins.
	//
	// Parameters:
	//   - player: the player.
	//   - isNewPlayer: true the first time this player joins this save.
	ServerOnPlayerJoined(player Player, isNewPlayer bool)

	// Called on the server when a player leaves.
	//
	// Parameters:
	//   - player: the player.
	ServerOnPlayerLeft(player Player)

	// Called on the server when the game is reset.
	ServerOnReset()

	// Called on the server when the game restarts.
	ServerOnRestart()

	// Challenge mode: called on the server when the level is saved.
	ServerOnSaveLevel()

	// Challenge mode: called on the server when testing of the level starts.
	ServerOnTestLevel()

	// Challenge mode: called on the server when testing stops.
	ServerOnStopTest()

	// Called on the server when the game unloads.
	ServerOnUnload()

	// Called on the client when the loading screen goes away.
	ClientOnLoadingScreenLifted()

	// Called on the client when the player changes the game's language.
	//
	// Parameters:
	//   - language: the new language.
	ClientOnLanguageChange(language string)

	// Called on the client when the player uses the /unstuck command.
	ClientOnUnstuck()
}

// Adds a chat command that runs a Go function:
// s.BindChatCommand("/heal", []sm.ChatParam{{"int", "amount", true}}, "Heals you", func(args atl.Value) { ... }).
//
// Parameters:
//   - command: the command, including the slash.
//   - params: the command's parameters.
//   - help: the help text shown for it.
//   - handler: called with the parsed parameters when a player uses the command.
func (s *GameClass) BindChatCommand(command string, params []ChatParam, help string, handler func(args atl.Value)) {
	spec := atl.Table()
	for _, p := range params {
		spec.Append(atl.Table().SetIndex(1, p.Type).SetIndex(2, p.Name).SetIndex(3, p.Optional))
	}
	name := BindCallback(func(a atl.Value) { handler(a.Index(1)) })
	atl.Cached("sm.game.bindChatCommand").Invoke(command, spec, name, help)
}

// Split script classes
//
// On a host, a ShapeClass's server and client callbacks share one Go object, so a field
// written on one side and read on the other works in singleplayer but breaks for remote
// clients. A split class prevents that: the server half and the client half are separate
// objects, can live in separate files, see only their own side's callbacks and network
// calls, and talk to each other only through the network:
//
//	// lamp_server.go
//	type LampServer struct{ sm.ServerShapeClass; ... }
//	var _ = sm.ServerClass[LampServer]("Lamp").On(sm.Handle((*LampServer).OnToggle))
//
//	// lamp_client.go
//	type LampClient struct{ sm.ClientShapeClass; ... }
//	var _ = sm.ClientClass[LampClient]("Lamp").On(sm.Handle((*LampClient).OnState))
//
// Both register into the one game-side class `Lamp` (scriptClass("Lamp")).

// The network of a split part's server half: sends to its client halves. Server only.
type ServerNetwork struct {
	n Network
}

// [server] Calls a method on every client half.
//
// Parameters:
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (s ServerNetwork) SendToClients(method string, data any) { s.n.SendToClients(method, data) }

// [server] Calls a method on one player's client half.
//
// Parameters:
//   - player: the player.
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (s ServerNetwork) SendToClient(player Player, method string, data any) {
	s.n.SendToClient(player, method, data)
}

// [server] Sends data to every client half's onClientDataUpdate, including players who join later.
//
// Parameters:
//   - data: the value to send: any Lua value, such as a table, number or string.
//   - channel: the channel, 1 or 2.
func (s ServerNetwork) SetClientData(data any, channel int) { s.n.SetClientData(data, channel) }

// [server] Sends a typed message (a plain struct) to every client half, where the handler added
// with On() receives it. Large messages are split into packets and put back together on arrival.
//
// Parameters:
//   - msg: the message: a plain struct whose fields are all sendable types.
func (s ServerNetwork) Send(msg any) {
	for _, p := range wire.Packets(msg, "Send") {
		s.n.SendToClients(wire.ClientInbox, p)
	}
}

// [server] Sends a typed message to one player's client half.
//
// Parameters:
//   - player: the player.
//   - msg: the message: a plain struct whose fields are all sendable types.
func (s ServerNetwork) SendTo(player Player, msg any) {
	for _, p := range wire.Packets(msg, "SendTo") {
		s.n.SendToClient(player, wire.ClientInbox, p)
	}
}

// [server] Like Send(), but kept: players who join later get the latest state too. A newer sync
// replaces the older one. The state must fit in one packet; a bigger one is logged and not sent.
//
// Parameters:
//   - state: the state to send and keep: a plain struct whose fields are all sendable types.
//   - channel: the channel, 1 or 2.
func (s ServerNetwork) Sync(state any, channel int) {
	packets := wire.Packets(state, "Sync")
	if len(packets) == 1 {
		s.n.SetClientData(packets[0], channel)
	} else if len(packets) > 1 {
		log.Error("Sync: {} is {} bytes encoded; synced state must fit in one packet ({} bytes); not sent",
			wire.TypeInfoOf(reflect.TypeOf(state)).Display, wire.EncodedSize(state), wire.ChunkBytes)
	}
}

// The network of a split part's client half: sends to its server half.
type ClientNetwork struct {
	n Network
}

// Calls a method on the server half.
//
// Parameters:
//   - method: the method's name.
//   - data: the value passed to it. Pass nil for nil.
func (c ClientNetwork) SendToServer(method string, data any) { c.n.SendToServer(method, data) }

// Sends a typed message to the server half's handler added with On().
//
// Parameters:
//   - msg: the message: a plain struct whose fields are all sendable types.
func (c ClientNetwork) Send(msg any) {
	for _, p := range wire.Packets(msg, "Send") {
		c.n.SendToServer(wire.ServerInbox, p)
	}
}

// The base of both halves of a split part.
type ScriptSide struct {
	self atl.Value
}

// The Lua script instance, `self` in a Lua script.
//
// Returns: the instance.
func (s *ScriptSide) Self() atl.Value { return s.self }

// `self.data`: the data in the class's JSON definition.
//
// Returns: the data table, or nil.
func (s *ScriptSide) Data() atl.Value { return s.self.Field("data") }

// The server half of a split part. Its callbacks drop the game's server_ prefix: OnCreate() is
// server_onCreate, and so on. Everything in this half runs on the server.
type ServerShapeClass struct{ ScriptSide }

// The shape this script runs on.
//
// Returns: the shape.
func (s *ServerShapeClass) Shape() Shape { return atl.FieldAs[Shape](s.self, "shape") }

// The shape's interactable.
//
// Returns: the interactable.
func (s *ServerShapeClass) Interactable() Interactable {
	return atl.FieldAs[Interactable](s.self, "interactable")
}

// The network, for sending to the client halves.
//
// Returns: the network.
func (s *ServerShapeClass) Network() ServerNetwork {
	return ServerNetwork{atl.FieldAs[Network](s.self, "network")}
}

// Data kept with the part and loaded again next time it loads.
//
// Returns: the storage.
func (s *ServerShapeClass) Storage() Storage { return atl.FieldAs[Storage](s.self, "storage") }

// Saves a plain struct to the part's storage.
//
// Parameters:
//   - state: the struct to save; its fields must all be sendable types.
func (s *ServerShapeClass) SaveState(state any) { s.Storage().Save(wire.Pack(state)) }

// Reads back the struct SaveState() saved. A save from a build with a different definition of the
// struct is ignored with a warning, and the part starts fresh.
//
// Parameters:
//   - out: a pointer to the struct to fill in.
//
// Returns: true if a save was found and read into out; false if there was none or it can't be read.
func (s *ServerShapeClass) LoadState(out any) bool {
	saved := s.Storage().Load()
	if saved.IsNil() {
		return false
	}
	switch wire.Unpack(saved, out) {
	case wire.UnpackOk:
		return true
	case wire.OtherDefinition:
		log.Warn("ignoring saved data that isn't a {} from this build ({}); starting fresh",
			wire.TypeName(reflect.TypeOf(out).Elem()), "saved by another version of the mod")
	default:
		log.Warn("ignoring saved data that isn't a {} from this build ({}); starting fresh",
			wire.TypeName(reflect.TypeOf(out).Elem()), "saved in another format")
	}
	return false
}

// The callbacks a ServerShapeClass can define.
type ServerShapeCallbacks interface {
	// Called when the part is created or loaded.
	OnCreate()

	// Called when the part is destroyed or unloaded.
	OnDestroy()

	// Called after the script is reloaded, in dev mode.
	OnRefresh()

	// Called every physics tick, 40 times a second.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	OnFixedUpdate(dt float64)

	// Called when the part receives a network update.
	OnReceiveUpdate()

	// Called to ask whether the part may be removed right now.
	//
	// Returns: true to allow removing it.
	CanErase() bool

	// Called when the part unloads with its cell.
	OnUnload()

	// Called when a player hits the part with a sledgehammer.
	OnSledgehammer()

	// Called when a projectile hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	OnProjectile(hit ProjectileHit)

	// Called when a melee attack hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	OnMelee(hit MeleeHit)

	// Called when an explosion hits the part.
	//
	// Parameters:
	//   - center: where the explosion was.
	//   - destructionLevel: how destructive it was.
	//   - damage: how much damage it dealt.
	OnExplosion(center Vec3, destructionLevel, damage int)

	// Called when the part collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	OnCollision(hit CollisionHit)

	// Called when the part moves to another world.
	OnWorldChanged()
}

// The client half of a split part. Its callbacks drop the game's client_ prefix: OnInteract() is
// client_onInteract, and so on. Everything in this half runs on clients.
type ClientShapeClass struct{ ScriptSide }

// The shape this script runs on.
//
// Returns: the shape.
func (s *ClientShapeClass) Shape() Shape { return atl.FieldAs[Shape](s.self, "shape") }

// The shape's interactable.
//
// Returns: the interactable.
func (s *ClientShapeClass) Interactable() Interactable {
	return atl.FieldAs[Interactable](s.self, "interactable")
}

// The network, for sending to the server half.
//
// Returns: the network.
func (s *ClientShapeClass) Network() ClientNetwork {
	return ClientNetwork{atl.FieldAs[Network](s.self, "network")}
}

// The callbacks a ClientShapeClass can define.
type ClientShapeCallbacks interface {
	// Called when the part is created or loaded on this client.
	OnCreate()

	// Called when the part is destroyed or unloaded on this client.
	OnDestroy()

	// Called after the script is reloaded, in dev mode.
	OnRefresh()

	// Called every physics tick, 40 times a second.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	OnFixedUpdate(dt float64)

	// Called every rendered frame.
	//
	// Parameters:
	//   - dt: the time since the last frame, in seconds.
	OnUpdate(dt float64)

	// Called with data the server half set with SetClientData(), and on joining.
	//
	// Parameters:
	//   - data: the value the server half set: any Lua value, such as a table, number or string.
	//   - channel: the channel, 1 or 2.
	OnClientDataUpdate(data atl.Value, channel int)

	// Called when the local player moves to another world.
	//
	// Parameters:
	//   - world: the world the player moved to.
	OnLocalPlayerChangedWorld(world World)

	// Called when a player presses or releases the interact key on the part.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: true on press, false on release.
	OnInteract(character Character, pressed bool)

	// Called to ask whether the player may interact with the part right now; also the place to set the
	// interaction text.
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow interacting.
	CanInteract(character Character) bool

	// Called when a player presses or releases the tinker key on the part.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: true on press, false on release.
	OnTinker(character Character, pressed bool)

	// Called to ask whether the player may tinker with the part right now.
	//
	// Parameters:
	//   - character: the player's character.
	//
	// Returns: true to allow tinkering.
	CanTinker(character Character) bool

	// Called for movement and other input while a player is seated in the part.
	//
	// Parameters:
	//   - action: the input action.
	//   - pressed: true on press, false on release.
	OnAction(action int, pressed bool)

	// Called to ask whether the player may remove the part right now.
	//
	// Returns: true to allow removing it.
	CanErase() bool

	// Called to ask whether the player may pick the part up.
	//
	// Returns: true to allow carrying it.
	CanCarry() bool

	// Called when a projectile hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the shooter and so on.
	OnProjectile(hit ProjectileHit)

	// Called when a melee attack hits the part.
	//
	// Parameters:
	//   - hit: where it hit, the damage, the attacker and so on.
	OnMelee(hit MeleeHit)

	// Called when the part collides with something.
	//
	// Parameters:
	//   - hit: what it hit, where, and how hard.
	OnCollision(hit CollisionHit)

	// Called when a player interacts with the part through one of its child joints.
	//
	// Parameters:
	//   - character: the player's character.
	//   - pressed: always true.
	//   - joint: the joint interacted through.
	OnInteractThroughJoint(character Character, pressed bool, joint Joint)

	// Called to ask whether the player may interact through a child joint.
	//
	// Parameters:
	//   - character: the player's character.
	//   - joint: the child joint, such as a bearing, the player is looking at.
	//
	// Returns: true to allow it.
	CanInteractThroughJoint(character Character, joint Joint) bool

	// Called to ask how many more parents of a connection type the part may have.
	//
	// Parameters:
	//   - flags: the connection type.
	//
	// Returns: how many more are allowed.
	GetAvailableParentConnectionCount(flags Connection) int

	// Called to ask how many more children of a connection type the part may have.
	//
	// Parameters:
	//   - flags: the connection type.
	//
	// Returns: how many more are allowed.
	GetAvailableChildConnectionCount(flags Connection) int

	// Called when a joint attached to the part is removed.
	//
	// Parameters:
	//   - joint: the joint that was removed. It may already be gone from the world.
	OnChildJointRemoved(joint Joint)
}

// Values returned to the engine as several results (see Mod:takeResult's __atlMulti).
func multi(values ...any) atl.Value {
	t := atl.Table()
	for i, v := range values {
		t.SetIndex(i+1, v)
	}
	return t.Set("n", len(values)).Set("__atlMulti", true)
}

// Converts the block to the two values the game expects back from client_onEquippedUpdate.
//
// Returns: the primary and secondary flags, as two Lua results.
func (b InputBlock) IntoLua() atl.Value { return multi(b.Primary, b.Secondary) }

// Converts the color to the three values the game expects back from GetColorAt.
//
// Returns: red, green and blue, as three Lua results.
func (c TerrainColor) IntoLua() atl.Value { return multi(c.R, c.G, c.B) }

// Converts the weights to the eight values the game expects back from GetMaterialAt.
//
// Returns: the eight weights, as eight Lua results.
func (m MaterialWeights) IntoLua() atl.Value {
	w := m.Weights
	return multi(w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7])
}

// Converts the tree to the two values the game expects back from GetCullingZoneTree.
//
// Returns: the portals and zones, as two Lua results.
func (c CullingZoneTree) IntoLua() atl.Value { return multi(c.Portals, c.Zones) }

// Reads a mining spawn from the arguments of ServerOnMining. Called for you.
//
// Parameters:
//   - v: the Lua table with position and spawnId.
func (m *MineSpawn) FromLua(v atl.Value) {
	*m = MineSpawn{atl.FieldAs[Vec3](v, "position"), int(v.Number("spawnId"))}
}

// Which kind of script class a type embeds.
type kind int

const (
	kindScript kind = iota
	kindShape
	kindTool
	kindCharacter
	kindHarvestable
	kindUnit
	kindPlayer
	kindWorld
	kindScriptableObject
	kindClientScriptableObject
	kindTerrain
	kindGame
)

// Implemented by every script class through the base it embeds.
type scriptBase interface {
	base() *ScriptClass
	kind() kind
}

func (s *ScriptClass) base() *ScriptClass       { return s }
func (*ScriptClass) kind() kind                 { return kindScript }
func (*ShapeClass) kind() kind                  { return kindShape }
func (*ToolClass) kind() kind                   { return kindTool }
func (*CharacterClass) kind() kind              { return kindCharacter }
func (*HarvestableClass) kind() kind            { return kindHarvestable }
func (*UnitClass) kind() kind                   { return kindUnit }
func (*PlayerClass) kind() kind                 { return kindPlayer }
func (*WorldClass) kind() kind                  { return kindWorld }
func (*ScriptableObjectClass) kind() kind       { return kindScriptableObject }
func (*ClientScriptableObjectClass) kind() kind { return kindClientScriptableObject }
func (*TerrainScript) kind() kind               { return kindTerrain }
func (*GameClass) kind() kind                   { return kindGame }

// Implemented by both halves of a split class through the base they embed.
type sideBase interface {
	sideBase() *ScriptSide
	isServerHalf() bool
}

func (s *ScriptSide) sideBase() *ScriptSide  { return s }
func (*ServerShapeClass) isServerHalf() bool { return true }
func (*ClientShapeClass) isServerHalf() bool { return false }

// Calls one registered method of a script object with the Lua arguments.
type thunk func(obj any, args atl.Value) atl.Value

// Which side may call a method. Engine callbacks are sideAny: the game already only calls
// server_* on the server. A split class's custom methods are pinned to their half, so a
// SendToClients("sv_x") typo can't run server code on a client.
type side int

const (
	sideAny side = iota
	sideServer
	sideClient
)

// One method the game-side class gets: its Lua name, how to call it, and its side.
type methodEntry struct {
	name  string
	thunk thunk
	side  side
}

// One registered Go script class: its name, factory and methods.
type classEntry struct {
	name    string
	create  func(entry *classEntry) any
	methods []methodEntry
	split   *splitEntry
}

// Every registered class; the index is the class id the loader uses.
var classes []*classEntry

// An engine callback: its Lua name, Go name, the kinds of class it belongs to (none: every kind),
// and a function returning its thunk when the prototype object defines it, or nil.
type callbackDef struct {
	name   string
	goName string
	kinds  []kind
	bind   func(proto any) thunk
}

// A callbackDef's bind for objects implementing I, calling f.
func on[I any](f func(o I, a atl.Value) atl.Value) func(proto any) thunk {
	return func(proto any) thunk {
		if _, ok := proto.(I); !ok {
			return nil
		}
		return func(obj any, a atl.Value) atl.Value { return f(obj.(I), a) }
	}
}

// Argument i converted to T.
func arg[T any](a atl.Value, i int) T { return atl.As[T](a.Index(i)) }

var (
	shapeKinds      = []kind{kindShape}
	interactKinds   = []kind{kindShape, kindCharacter, kindHarvestable, kindPlayer}
	canInteractKind = []kind{kindShape, kindCharacter, kindHarvestable}
	actionKinds     = []kind{kindShape, kindHarvestable}
	unloadKinds     = []kind{kindShape, kindHarvestable, kindWorld, kindScriptableObject, kindGame}
	hitServerKinds  = []kind{kindShape, kindHarvestable, kindUnit, kindPlayer}
	hitClientKinds  = []kind{kindShape, kindCharacter, kindHarvestable}
	explosionKinds  = []kind{kindShape, kindHarvestable, kindUnit, kindPlayer, kindWorld}
	crushKinds      = []kind{kindUnit, kindPlayer}
	toolKinds       = []kind{kindTool}
	characterKinds  = []kind{kindCharacter}
	harvestKinds    = []kind{kindHarvestable}
	unitKinds       = []kind{kindUnit}
	playerKinds     = []kind{kindPlayer}
	worldKinds      = []kind{kindWorld}
	terrainKinds    = []kind{kindTerrain}
	gameKinds       = []kind{kindGame}
)

var none atl.Value

// Every engine callback, in registration order.
var callbackDefs = []callbackDef{
	{"server_onCreate", "ServerOnCreate", nil, on(func(o interface{ ServerOnCreate() }, a atl.Value) atl.Value { o.ServerOnCreate(); return none })},
	{"client_onCreate", "ClientOnCreate", nil, on(func(o interface{ ClientOnCreate() }, a atl.Value) atl.Value { o.ClientOnCreate(); return none })},
	{"server_onDestroy", "ServerOnDestroy", nil, on(func(o interface{ ServerOnDestroy() }, a atl.Value) atl.Value { o.ServerOnDestroy(); return none })},
	{"server_onRefresh", "ServerOnRefresh", nil, on(func(o interface{ ServerOnRefresh() }, a atl.Value) atl.Value { o.ServerOnRefresh(); return none })},
	{"client_onRefresh", "ClientOnRefresh", nil, on(func(o interface{ ClientOnRefresh() }, a atl.Value) atl.Value { o.ClientOnRefresh(); return none })},
	{"server_onFixedUpdate", "ServerOnFixedUpdate", nil, on(func(o interface{ ServerOnFixedUpdate(float64) }, a atl.Value) atl.Value {
		o.ServerOnFixedUpdate(arg[float64](a, 1))
		return none
	})},
	{"client_onFixedUpdate", "ClientOnFixedUpdate", nil, on(func(o interface{ ClientOnFixedUpdate(float64) }, a atl.Value) atl.Value {
		o.ClientOnFixedUpdate(arg[float64](a, 1))
		return none
	})},
	{"client_onUpdate", "ClientOnUpdate", nil, on(func(o interface{ ClientOnUpdate(float64) }, a atl.Value) atl.Value {
		o.ClientOnUpdate(arg[float64](a, 1))
		return none
	})},
	{"client_onClientDataUpdate", "ClientOnClientDataUpdate", nil, on(func(o interface {
		ClientOnClientDataUpdate(atl.Value, int)
	}, a atl.Value) atl.Value {
		o.ClientOnClientDataUpdate(a.Index(1), arg[int](a, 2))
		return none
	})},
	{"server_onReceiveUpdate", "ServerOnReceiveUpdate", nil, on(func(o interface{ ServerOnReceiveUpdate() }, a atl.Value) atl.Value {
		o.ServerOnReceiveUpdate()
		return none
	})},
	{"client_onLocalPlayerChangedWorld", "ClientOnLocalPlayerChangedWorld", nil, on(func(o interface {
		ClientOnLocalPlayerChangedWorld(World)
	}, a atl.Value) atl.Value {
		o.ClientOnLocalPlayerChangedWorld(arg[World](a, 1))
		return none
	})},

	{"client_onInteract", "ClientOnInteract", interactKinds, on(func(o interface{ ClientOnInteract(Character, bool) }, a atl.Value) atl.Value {
		o.ClientOnInteract(arg[Character](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"client_canInteract", "ClientCanInteract", canInteractKind, on(func(o interface{ ClientCanInteract(Character) bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanInteract(arg[Character](a, 1)))
	})},
	{"client_onTinker", "ClientOnTinker", shapeKinds, on(func(o interface{ ClientOnTinker(Character, bool) }, a atl.Value) atl.Value {
		o.ClientOnTinker(arg[Character](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"client_canTinker", "ClientCanTinker", shapeKinds, on(func(o interface{ ClientCanTinker(Character) bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanTinker(arg[Character](a, 1)))
	})},
	{"client_onAction", "ClientOnAction", actionKinds, on(func(o interface{ ClientOnAction(int, bool) }, a atl.Value) atl.Value {
		o.ClientOnAction(arg[int](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"server_canErase", "ServerCanErase", actionKinds, on(func(o interface{ ServerCanErase() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ServerCanErase())
	})},
	{"client_canErase", "ClientCanErase", actionKinds, on(func(o interface{ ClientCanErase() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanErase())
	})},
	{"client_canCarry", "ClientCanCarry", shapeKinds, on(func(o interface{ ClientCanCarry() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanCarry())
	})},
	{"server_onUnload", "ServerOnUnload", unloadKinds, on(func(o interface{ ServerOnUnload() }, a atl.Value) atl.Value { o.ServerOnUnload(); return none })},
	{"server_onSledgehammer", "ServerOnSledgehammer", shapeKinds, on(func(o interface{ ServerOnSledgehammer() }, a atl.Value) atl.Value {
		o.ServerOnSledgehammer()
		return none
	})},
	{"server_onProjectile", "ServerOnProjectile", hitServerKinds, on(func(o interface{ ServerOnProjectile(ProjectileHit) }, a atl.Value) atl.Value {
		o.ServerOnProjectile(ProjectileHitFromArgs(a, 1))
		return none
	})},
	{"client_onProjectile", "ClientOnProjectile", hitClientKinds, on(func(o interface{ ClientOnProjectile(ProjectileHit) }, a atl.Value) atl.Value {
		o.ClientOnProjectile(ProjectileHitFromArgs(a, 1))
		return none
	})},
	{"server_onMelee", "ServerOnMelee", hitServerKinds, on(func(o interface{ ServerOnMelee(MeleeHit) }, a atl.Value) atl.Value {
		o.ServerOnMelee(MeleeHitFromArgs(a, 1))
		return none
	})},
	{"client_onMelee", "ClientOnMelee", hitClientKinds, on(func(o interface{ ClientOnMelee(MeleeHit) }, a atl.Value) atl.Value {
		o.ClientOnMelee(MeleeHitFromArgs(a, 1))
		return none
	})},
	{"server_onExplosion", "ServerOnExplosion", explosionKinds, on(func(o interface{ ServerOnExplosion(Vec3, int, int) }, a atl.Value) atl.Value {
		o.ServerOnExplosion(arg[Vec3](a, 1), arg[int](a, 2), arg[int](a, 3))
		return none
	})},
	{"server_onCollision", "ServerOnCollision", hitServerKinds, on(func(o interface{ ServerOnCollision(CollisionHit) }, a atl.Value) atl.Value {
		o.ServerOnCollision(CollisionHitFromArgs(a, 1))
		return none
	})},
	{"client_onCollision", "ClientOnCollision", hitClientKinds, on(func(o interface{ ClientOnCollision(CollisionHit) }, a atl.Value) atl.Value {
		o.ClientOnCollision(CollisionHitFromArgs(a, 1))
		return none
	})},
	{"client_onInteractThroughJoint", "ClientOnInteractThroughJoint", shapeKinds, on(func(o interface {
		ClientOnInteractThroughJoint(Character, bool, Joint)
	}, a atl.Value) atl.Value {
		o.ClientOnInteractThroughJoint(arg[Character](a, 1), a.Index(2).Truthy(), arg[Joint](a, 3))
		return none
	})},
	{"client_canInteractThroughJoint", "ClientCanInteractThroughJoint", shapeKinds, on(func(o interface {
		ClientCanInteractThroughJoint(Character, Joint) bool
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanInteractThroughJoint(arg[Character](a, 1), arg[Joint](a, 2)))
	})},
	{"client_getAvailableParentConnectionCount", "ClientGetAvailableParentConnectionCount", shapeKinds, on(func(o interface {
		ClientGetAvailableParentConnectionCount(Connection) int
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientGetAvailableParentConnectionCount(arg[Connection](a, 1)))
	})},
	{"client_getAvailableChildConnectionCount", "ClientGetAvailableChildConnectionCount", shapeKinds, on(func(o interface {
		ClientGetAvailableChildConnectionCount(Connection) int
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientGetAvailableChildConnectionCount(arg[Connection](a, 1)))
	})},
	{"client_onChildJointRemoved", "ClientOnChildJointRemoved", shapeKinds, on(func(o interface{ ClientOnChildJointRemoved(Joint) }, a atl.Value) atl.Value {
		o.ClientOnChildJointRemoved(arg[Joint](a, 1))
		return none
	})},
	{"server_onWorldChanged", "ServerOnWorldChanged", shapeKinds, on(func(o interface{ ServerOnWorldChanged() }, a atl.Value) atl.Value {
		o.ServerOnWorldChanged()
		return none
	})},

	{"client_onEquip", "ClientOnEquip", toolKinds, on(func(o interface{ ClientOnEquip(bool) }, a atl.Value) atl.Value {
		o.ClientOnEquip(a.Index(1).Truthy())
		return none
	})},
	{"client_onUnequip", "ClientOnUnequip", toolKinds, on(func(o interface{ ClientOnUnequip(bool) }, a atl.Value) atl.Value {
		o.ClientOnUnequip(a.Index(1).Truthy())
		return none
	})},
	{"client_onEquippedUpdate", "ClientOnEquippedUpdate", toolKinds, on(func(o interface {
		ClientOnEquippedUpdate(int, int) InputBlock
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientOnEquippedUpdate(arg[int](a, 1), arg[int](a, 2)))
	})},
	{"client_onToggle", "ClientOnToggle", toolKinds, on(func(o interface{ ClientOnToggle() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientOnToggle())
	})},
	{"client_onReload", "ClientOnReload", toolKinds, on(func(o interface{ ClientOnReload() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientOnReload())
	})},
	{"client_canEquip", "ClientCanEquip", toolKinds, on(func(o interface{ ClientCanEquip() bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.ClientCanEquip())
	})},

	{"client_onGraphicsLoaded", "ClientOnGraphicsLoaded", characterKinds, on(func(o interface{ ClientOnGraphicsLoaded() }, a atl.Value) atl.Value {
		o.ClientOnGraphicsLoaded()
		return none
	})},
	{"client_onGraphicsUnloaded", "ClientOnGraphicsUnloaded", characterKinds, on(func(o interface{ ClientOnGraphicsUnloaded() }, a atl.Value) atl.Value {
		o.ClientOnGraphicsUnloaded()
		return none
	})},
	{"client_onEvent", "ClientOnEvent", characterKinds, on(func(o interface{ ClientOnEvent(string) }, a atl.Value) atl.Value {
		o.ClientOnEvent(arg[string](a, 1))
		return none
	})},

	{"server_onRemoved", "ServerOnRemoved", harvestKinds, on(func(o interface{ ServerOnRemoved(Player) }, a atl.Value) atl.Value {
		o.ServerOnRemoved(arg[Player](a, 1))
		return none
	})},
	{"server_onIgnite", "ServerOnIgnite", harvestKinds, on(func(o interface{ ServerOnIgnite() }, a atl.Value) atl.Value { o.ServerOnIgnite(); return none })},
	{"server_onFloating", "ServerOnFloating", harvestKinds, on(func(o interface{ ServerOnFloating() }, a atl.Value) atl.Value { o.ServerOnFloating(); return none })},

	{"server_onUnitUpdate", "ServerOnUnitUpdate", unitKinds, on(func(o interface{ ServerOnUnitUpdate(float64) }, a atl.Value) atl.Value {
		o.ServerOnUnitUpdate(arg[float64](a, 1))
		return none
	})},
	{"server_onCollisionCrush", "ServerOnCollisionCrush", crushKinds, on(func(o interface{ ServerOnCollisionCrush() }, a atl.Value) atl.Value {
		o.ServerOnCollisionCrush()
		return none
	})},
	{"server_onCharacterChangedColor", "ServerOnCharacterChangedColor", unitKinds, on(func(o interface{ ServerOnCharacterChangedColor(Color) }, a atl.Value) atl.Value {
		o.ServerOnCharacterChangedColor(arg[Color](a, 1))
		return none
	})},

	{"client_onCancel", "ClientOnCancel", playerKinds, on(func(o interface{ ClientOnCancel() }, a atl.Value) atl.Value { o.ClientOnCancel(); return none })},
	{"client_onSkipDialog", "ClientOnSkipDialog", playerKinds, on(func(o interface{ ClientOnSkipDialog() }, a atl.Value) atl.Value { o.ClientOnSkipDialog(); return none })},
	{"client_onReload", "ClientOnReload", playerKinds, on(func(o interface{ ClientOnReload() }, a atl.Value) atl.Value { o.ClientOnReload(); return none })},
	{"server_onShapeRemoved", "ServerOnShapeRemoved", playerKinds, on(func(o interface{ ServerOnShapeRemoved(atl.Value) }, a atl.Value) atl.Value {
		o.ServerOnShapeRemoved(a.Index(1))
		return none
	})},
	{"server_onInventoryChanges", "ServerOnInventoryChanges", playerKinds, on(func(o interface {
		ServerOnInventoryChanges(Container, atl.Value)
	}, a atl.Value) atl.Value {
		o.ServerOnInventoryChanges(arg[Container](a, 1), a.Index(2))
		return none
	})},

	{"server_onTerrainCreated", "ServerOnTerrainCreated", worldKinds, on(func(o interface{ ServerOnTerrainCreated() }, a atl.Value) atl.Value {
		o.ServerOnTerrainCreated()
		return none
	})},
	{"server_onTerrainLoaded", "ServerOnTerrainLoaded", worldKinds, on(func(o interface{ ServerOnTerrainLoaded() }, a atl.Value) atl.Value {
		o.ServerOnTerrainLoaded()
		return none
	})},
	{"client_onTerrainCreated", "ClientOnTerrainCreated", worldKinds, on(func(o interface{ ClientOnTerrainCreated() }, a atl.Value) atl.Value {
		o.ClientOnTerrainCreated()
		return none
	})},
	{"client_onTerrainLoaded", "ClientOnTerrainLoaded", worldKinds, on(func(o interface{ ClientOnTerrainLoaded() }, a atl.Value) atl.Value {
		o.ClientOnTerrainLoaded()
		return none
	})},
	{"server_onCellCreated", "ServerOnCellCreated", worldKinds, on(func(o interface{ ServerOnCellCreated(int, int) }, a atl.Value) atl.Value {
		o.ServerOnCellCreated(arg[int](a, 1), arg[int](a, 2))
		return none
	})},
	{"server_onCellLoaded", "ServerOnCellLoaded", worldKinds, on(func(o interface{ ServerOnCellLoaded(int, int) }, a atl.Value) atl.Value {
		o.ServerOnCellLoaded(arg[int](a, 1), arg[int](a, 2))
		return none
	})},
	{"server_onCellUnloaded", "ServerOnCellUnloaded", worldKinds, on(func(o interface{ ServerOnCellUnloaded(int, int) }, a atl.Value) atl.Value {
		o.ServerOnCellUnloaded(arg[int](a, 1), arg[int](a, 2))
		return none
	})},
	{"client_onCellLoaded", "ClientOnCellLoaded", worldKinds, on(func(o interface{ ClientOnCellLoaded(int, int) }, a atl.Value) atl.Value {
		o.ClientOnCellLoaded(arg[int](a, 1), arg[int](a, 2))
		return none
	})},
	{"client_onCellUnloaded", "ClientOnCellUnloaded", worldKinds, on(func(o interface{ ClientOnCellUnloaded(int, int) }, a atl.Value) atl.Value {
		o.ClientOnCellUnloaded(arg[int](a, 1), arg[int](a, 2))
		return none
	})},
	{"server_onInteractableCreated", "ServerOnInteractableCreated", worldKinds, on(func(o interface{ ServerOnInteractableCreated(Interactable) }, a atl.Value) atl.Value {
		o.ServerOnInteractableCreated(arg[Interactable](a, 1))
		return none
	})},
	{"server_onInteractableDestroyed", "ServerOnInteractableDestroyed", worldKinds, on(func(o interface{ ServerOnInteractableDestroyed(Interactable) }, a atl.Value) atl.Value {
		o.ServerOnInteractableDestroyed(arg[Interactable](a, 1))
		return none
	})},
	{"server_onProjectile", "ServerOnProjectile", worldKinds, on(func(o interface{ ServerOnProjectile(WorldProjectileHit) }, a atl.Value) atl.Value {
		o.ServerOnProjectile(WorldProjectileHitFromArgs(a, 1))
		return none
	})},
	{"client_onProjectile", "ClientOnProjectile", worldKinds, on(func(o interface{ ClientOnProjectile(WorldProjectileHit) }, a atl.Value) atl.Value {
		o.ClientOnProjectile(WorldProjectileHitFromArgs(a, 1))
		return none
	})},
	{"server_onProjectileFire", "ServerOnProjectileFire", worldKinds, on(func(o interface {
		ServerOnProjectileFire(Vec3, Vec3, string, Target, Uuid)
	}, a atl.Value) atl.Value {
		o.ServerOnProjectileFire(arg[Vec3](a, 1), arg[Vec3](a, 2), arg[string](a, 3), arg[Target](a, 4), arg[Uuid](a, 5))
		return none
	})},
	{"server_onMelee", "ServerOnMelee", worldKinds, on(func(o interface{ ServerOnMelee(WorldMeleeHit) }, a atl.Value) atl.Value {
		o.ServerOnMelee(WorldMeleeHitFromArgs(a, 1))
		return none
	})},
	{"server_onCollision", "ServerOnCollision", worldKinds, on(func(o interface{ ServerOnCollision(WorldCollision) }, a atl.Value) atl.Value {
		o.ServerOnCollision(WorldCollisionFromArgs(a, 1))
		return none
	})},
	{"client_onCollision", "ClientOnCollision", worldKinds, on(func(o interface{ ClientOnCollision(WorldCollision) }, a atl.Value) atl.Value {
		o.ClientOnCollision(WorldCollisionFromArgs(a, 1))
		return none
	})},
	{"server_onVoxelDestruction", "ServerOnVoxelDestruction", worldKinds, on(func(o interface {
		ServerOnVoxelDestruction(atl.Value, atl.Value)
	}, a atl.Value) atl.Value {
		o.ServerOnVoxelDestruction(a.Index(1), a.Index(2))
		return none
	})},
	{"server_onVoxelConstruction", "ServerOnVoxelConstruction", worldKinds, on(func(o interface {
		ServerOnVoxelConstruction(atl.Value, atl.Value)
	}, a atl.Value) atl.Value {
		o.ServerOnVoxelConstruction(a.Index(1), a.Index(2))
		return none
	})},
	{"server_onMining", "ServerOnMining", worldKinds, on(func(o interface{ ServerOnMining([]MineSpawn) }, a atl.Value) atl.Value {
		o.ServerOnMining(atl.AsSlice[MineSpawn](a.Index(1)))
		return none
	})},

	{"Init", "Init", terrainKinds, on(func(o interface{ Init(World, int) }, a atl.Value) atl.Value {
		o.Init(arg[World](a, 1), arg[int](a, 2))
		return none
	})},
	{"Load", "Load", terrainKinds, on(func(o interface{ Load() bool }, a atl.Value) atl.Value { return atl.ValueOf(o.Load()) })},
	{"Create", "Create", terrainKinds, on(func(o interface {
		Create(int, int, int, int, int, atl.Value)
	}, a atl.Value) atl.Value {
		o.Create(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3), arg[int](a, 4), arg[int](a, 5), a.Index(6))
		return none
	})},
	{"PrepareCell", "PrepareCell", terrainKinds, on(func(o interface{ PrepareCell(int, int, int) }, a atl.Value) atl.Value {
		o.PrepareCell(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3))
		return none
	})},
	{"GetTilePath", "GetTilePath", terrainKinds, on(func(o interface{ GetTilePath(Uuid) string }, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetTilePath(arg[Uuid](a, 1)))
	})},
	{"GetHeightAt", "GetHeightAt", terrainKinds, on(func(o interface {
		GetHeightAt(float64, float64, int) float64
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetHeightAt(arg[float64](a, 1), arg[float64](a, 2), arg[int](a, 3)))
	})},
	{"GetColorAt", "GetColorAt", terrainKinds, on(func(o interface {
		GetColorAt(float64, float64, int) TerrainColor
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetColorAt(arg[float64](a, 1), arg[float64](a, 2), arg[int](a, 3)))
	})},
	{"GetMaterialAt", "GetMaterialAt", terrainKinds, on(func(o interface {
		GetMaterialAt(float64, float64, int) MaterialWeights
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetMaterialAt(arg[float64](a, 1), arg[float64](a, 2), arg[int](a, 3)))
	})},
	{"GetClutterIdxAt", "GetClutterIdxAt", terrainKinds, on(func(o interface{ GetClutterIdxAt(float64, float64) int }, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetClutterIdxAt(arg[float64](a, 1), arg[float64](a, 2)))
	})},
	{"GetEffectMaterialAt", "GetEffectMaterialAt", terrainKinds, on(func(o interface {
		GetEffectMaterialAt(float64, float64) string
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetEffectMaterialAt(arg[float64](a, 1), arg[float64](a, 2)))
	})},
	{"GetAssetsForCell", "GetAssetsForCell", terrainKinds, on(func(o interface{ GetAssetsForCell(int, int, int) atl.Value }, a atl.Value) atl.Value {
		return o.GetAssetsForCell(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3))
	})},
	{"GetNodesForCell", "GetNodesForCell", terrainKinds, on(func(o interface{ GetNodesForCell(int, int) atl.Value }, a atl.Value) atl.Value {
		return o.GetNodesForCell(arg[int](a, 1), arg[int](a, 2))
	})},
	{"GetCreationsForCell", "GetCreationsForCell", terrainKinds, on(func(o interface{ GetCreationsForCell(int, int) atl.Value }, a atl.Value) atl.Value {
		return o.GetCreationsForCell(arg[int](a, 1), arg[int](a, 2))
	})},
	{"GetHarvestablesForCell", "GetHarvestablesForCell", terrainKinds, on(func(o interface {
		GetHarvestablesForCell(int, int, int) atl.Value
	}, a atl.Value) atl.Value {
		return o.GetHarvestablesForCell(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3))
	})},
	{"GetKinematicsForCell", "GetKinematicsForCell", terrainKinds, on(func(o interface {
		GetKinematicsForCell(int, int, int) atl.Value
	}, a atl.Value) atl.Value {
		return o.GetKinematicsForCell(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3))
	})},
	{"GetDecalsForCell", "GetDecalsForCell", terrainKinds, on(func(o interface{ GetDecalsForCell(int, int, int) atl.Value }, a atl.Value) atl.Value {
		return o.GetDecalsForCell(arg[int](a, 1), arg[int](a, 2), arg[int](a, 3))
	})},
	{"GetTagsForCell", "GetTagsForCell", terrainKinds, on(func(o interface{ GetTagsForCell(int, int) []string }, a atl.Value) atl.Value {
		return atl.List(o.GetTagsForCell(arg[int](a, 1), arg[int](a, 2)))
	})},
	{"GetOceanCells", "GetOceanCells", terrainKinds, on(func(o interface{ GetOceanCells() atl.Value }, a atl.Value) atl.Value { return o.GetOceanCells() })},
	{"GetHLodCells", "GetHLodCells", terrainKinds, on(func(o interface{ GetHLodCells() atl.Value }, a atl.Value) atl.Value { return o.GetHLodCells() })},
	{"GetCullingZoneTree", "GetCullingZoneTree", terrainKinds, on(func(o interface{ GetCullingZoneTree() CullingZoneTree }, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetCullingZoneTree())
	})},

	{"server_onPlayerJoined", "ServerOnPlayerJoined", gameKinds, on(func(o interface{ ServerOnPlayerJoined(Player, bool) }, a atl.Value) atl.Value {
		o.ServerOnPlayerJoined(arg[Player](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"server_onPlayerLeft", "ServerOnPlayerLeft", gameKinds, on(func(o interface{ ServerOnPlayerLeft(Player) }, a atl.Value) atl.Value {
		o.ServerOnPlayerLeft(arg[Player](a, 1))
		return none
	})},
	{"server_onReset", "ServerOnReset", gameKinds, on(func(o interface{ ServerOnReset() }, a atl.Value) atl.Value { o.ServerOnReset(); return none })},
	{"server_onRestart", "ServerOnRestart", gameKinds, on(func(o interface{ ServerOnRestart() }, a atl.Value) atl.Value { o.ServerOnRestart(); return none })},
	{"server_onSaveLevel", "ServerOnSaveLevel", gameKinds, on(func(o interface{ ServerOnSaveLevel() }, a atl.Value) atl.Value { o.ServerOnSaveLevel(); return none })},
	{"server_onTestLevel", "ServerOnTestLevel", gameKinds, on(func(o interface{ ServerOnTestLevel() }, a atl.Value) atl.Value { o.ServerOnTestLevel(); return none })},
	{"server_onStopTest", "ServerOnStopTest", gameKinds, on(func(o interface{ ServerOnStopTest() }, a atl.Value) atl.Value { o.ServerOnStopTest(); return none })},
	{"client_onLoadingScreenLifted", "ClientOnLoadingScreenLifted", gameKinds, on(func(o interface{ ClientOnLoadingScreenLifted() }, a atl.Value) atl.Value {
		o.ClientOnLoadingScreenLifted()
		return none
	})},
	{"client_onLanguageChange", "ClientOnLanguageChange", gameKinds, on(func(o interface{ ClientOnLanguageChange(string) }, a atl.Value) atl.Value {
		o.ClientOnLanguageChange(arg[string](a, 1))
		return none
	})},
	{"client_onUnstuck", "ClientOnUnstuck", gameKinds, on(func(o interface{ ClientOnUnstuck() }, a atl.Value) atl.Value { o.ClientOnUnstuck(); return none })},
}

// True when def belongs to classes of kind k.
func (def *callbackDef) appliesTo(k kind) bool {
	if def.kinds == nil {
		return true
	}
	for _, d := range def.kinds {
		if d == k {
			return true
		}
	}
	return false
}

// A custom method of script class T: receives the Lua arguments, returns a Value.
// Fn0 ... FnR4 build one from a method with typed parameters.
type Method[T any] func(obj *T, args atl.Value) atl.Value

// Adapts a method with no parameters and no result into a Method[T], for ClassDef.Method and
// SideDef.Method.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func Fn0[T any](f func(*T)) Method[T] {
	return func(o *T, a atl.Value) atl.Value { f(o); return none }
}

// Adapts a method with one parameter and no result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func Fn1[T, A any](f func(*T, A)) Method[T] {
	return func(o *T, a atl.Value) atl.Value { f(o, arg[A](a, 1)); return none }
}

// Adapts a method with 2 parameters and no result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func Fn2[T, A, B any](f func(*T, A, B)) Method[T] {
	return func(o *T, a atl.Value) atl.Value { f(o, arg[A](a, 1), arg[B](a, 2)); return none }
}

// Adapts a method with 3 parameters and no result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func Fn3[T, A, B, C any](f func(*T, A, B, C)) Method[T] {
	return func(o *T, a atl.Value) atl.Value { f(o, arg[A](a, 1), arg[B](a, 2), arg[C](a, 3)); return none }
}

// Adapts a method with 4 parameters and no result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func Fn4[T, A, B, C, D any](f func(*T, A, B, C, D)) Method[T] {
	return func(o *T, a atl.Value) atl.Value {
		f(o, arg[A](a, 1), arg[B](a, 2), arg[C](a, 3), arg[D](a, 4))
		return none
	}
}

// Adapts a method with no parameters and a result into a Method[T], for ClassDef.Method and
// SideDef.Method. the result is converted back to Lua
// and returned to the caller.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func FnR0[T, R any](f func(*T) R) Method[T] {
	return func(o *T, a atl.Value) atl.Value { return atl.ValueOf(f(o)) }
}

// Adapts a method with one parameter and a result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type; the result is converted back to Lua
// and returned to the caller.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func FnR1[T, A, R any](f func(*T, A) R) Method[T] {
	return func(o *T, a atl.Value) atl.Value { return atl.ValueOf(f(o, arg[A](a, 1))) }
}

// Adapts a method with 2 parameters and a result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type; the result is converted back to Lua
// and returned to the caller.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func FnR2[T, A, B, R any](f func(*T, A, B) R) Method[T] {
	return func(o *T, a atl.Value) atl.Value { return atl.ValueOf(f(o, arg[A](a, 1), arg[B](a, 2))) }
}

// Adapts a method with 3 parameters and a result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type; the result is converted back to Lua
// and returned to the caller.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func FnR3[T, A, B, C, R any](f func(*T, A, B, C) R) Method[T] {
	return func(o *T, a atl.Value) atl.Value { return atl.ValueOf(f(o, arg[A](a, 1), arg[B](a, 2), arg[C](a, 3))) }
}

// Adapts a method with 4 parameters and a result into a Method[T], for ClassDef.Method and
// SideDef.Method. Each argument is converted from Lua to the method's parameter type; the result is converted back to Lua
// and returned to the caller.
//
// Parameters:
//   - f: the method, as a method expression such as (*Lamp).Toggle.
//
// Returns: the adapted method.
func FnR4[T, A, B, C, D, R any](f func(*T, A, B, C, D) R) Method[T] {
	return func(o *T, a atl.Value) atl.Value {
		return atl.ValueOf(f(o, arg[A](a, 1), arg[B](a, 2), arg[C](a, 3), arg[D](a, 4)))
	}
}

// The Go object behind one Lua script instance.
type instance struct {
	classID int
	obj     any
}

// Script objects indexed by their `self` handle.
var instances []instance

// Traps the mod with a registration error.
func classError(message string) { sys.AbortStr(message) }

// The registration of a script class, as Class returns it. Chain Method() calls on it.
type ClassDef[T any] struct {
	entry *classEntry
}

// Registers T as a script class, so the game can use it by name, with every callback T defines. T
// must embed one of the script class types, such as ShapeClass or ToolClass. Call it from a
// package-level var so it runs at load time: var _ = sm.Class[Lamp]("Lamp").
//
// Parameters:
//   - name: the class name the game uses, as in the part's JSON definition (scriptClass).
//
// Returns: the registration, to chain Method() calls on.
func Class[T any](name string) *ClassDef[T] {
	proto := any(new(T))
	if _, ok := proto.(sideBase); ok {
		classError("sm.Class: " + name + " is one half of a split class; register it with sm.ServerClass / sm.ClientClass")
	}
	sb, ok := proto.(scriptBase)
	if !ok {
		classError("sm.Class: " + name + " must embed a script class (sm.ShapeClass, ...)")
	}
	entry := &classEntry{name: name, create: func(*classEntry) any { return new(T) }}
	k := sb.kind()
	for i := range callbackDefs {
		def := &callbackDefs[i]
		if !def.appliesTo(k) {
			continue
		}
		if t := def.bind(proto); t != nil {
			entry.methods = append(entry.methods, methodEntry{def.name, t, sideAny})
		}
		if def.name == "server_onDestroy" {
			entry.methods = append(entry.methods, methodEntry{"client_onDestroy", clientDestroyed, sideAny})
		}
	}
	classes = append(classes, entry)
	return &ClassDef[T]{entry}
}

// Adds a method the game can call by name, such as a network target. Build fn with Fn0 to FnR4,
// which convert the Lua arguments to the method's parameter types:
// .Method("sv_toggle", sm.Fn0((*Lamp).SvToggle)).
//
// Parameters:
//   - name: the method's name in Lua.
//   - fn: the method, adapted with Fn0 to FnR4, or a Method[T] that reads the raw arguments.
//
// Returns: this registration, so calls can be chained.
func (d *ClassDef[T]) Method(name string, fn Method[T]) *ClassDef[T] {
	d.entry.methods = append(d.entry.methods, methodEntry{name, func(obj any, a atl.Value) atl.Value {
		return fn(obj.(*T), a)
	}, sideAny})
	return d
}

// client_onDestroy is always registered: it runs the class's ClientOnDestroy, then frees what the script owned.
func clientDestroyed(obj any, a atl.Value) atl.Value {
	if o, ok := obj.(interface{ ClientOnDestroy() }); ok {
		o.ClientOnDestroy()
	}
	atl.ReleaseOwnedBy(obj.(scriptBase).base().self.Handle(), true)
	return none
}

// Split classes (ServerShapeClass + ClientShapeClass)

// A typed-message handler (On): decodes its message and calls the half.
// Returns false if the message was malformed.
type messageHandler func(half any, r *wire.Reader, sender atl.Value) bool

// A message type and its handler.
type handlerEntry struct {
	typ *wire.TypeInfo
	fn  messageHandler
}

// One game-side class assembled from up to two halves, possibly registered from
// different files.
type splitEntry struct {
	createServer  func() any
	createClient  func() any
	clientDestroy func(half any)
	// The client half's own OnClientDataUpdate, for client data that isn't a typed message.
	clientData       func(half any, data atl.Value, channel int)
	clientDataHooked bool
	serverHandlers   []handlerEntry
	clientHandlers   []handlerEntry
	serverType       string
	clientType       string
}

// The object atl_class_call keeps per script instance. It owns both halves, each created
// on its side's first call.
type splitScript struct {
	ScriptClass
	entry                    *classEntry
	serverHalf, clientHalf   any
	serverParts, clientParts wire.Assembler
}

// The server / client half, created on first use.
func (s *splitScript) half(server bool) any {
	slot, create := &s.clientHalf, s.entry.split.createClient
	if server {
		slot, create = &s.serverHalf, s.entry.split.createServer
	}
	if *slot == nil && create != nil {
		*slot = create()
		// The halves share the instance's handle, so GUIs and triggers a half
		// creates are owned by (and cleaned up with) the instance.
		(*slot).(sideBase).sideBase().self = s.self
	}
	return *slot
}

// The reassembler for split messages arriving on a side.
func (s *splitScript) assembler(server bool) *wire.Assembler {
	if server {
		return &s.serverParts
	}
	return &s.clientParts
}

// A thunk calling f on the half of side server.
func sideThunk(server bool, f func(half any, a atl.Value) atl.Value) thunk {
	return func(obj any, a atl.Value) atl.Value { return f(obj.(*splitScript).half(server), a) }
}

// client_onDestroy for split classes: runs the client half's OnDestroy, then frees what the script owned.
func splitClientDestroyed(obj any, a atl.Value) atl.Value {
	split := obj.(*splitScript)
	if d := split.entry.split.clientDestroy; d != nil {
		d(split.half(false))
	}
	atl.ReleaseOwnedBy(split.self.Handle(), true)
	return none
}

// Finds the half's handler for an incoming message and runs it. Anything that doesn't fit
// (malformed, unknown, built from another definition) is logged and dropped, so a remote
// player's build can never trap this mod.
func deliver(split *splitScript, server bool, packet wire.Packet, sender atl.Value) {
	e := split.entry
	half := "client"
	handlers := e.split.clientHandlers
	if server {
		half = "server"
		handlers = e.split.serverHandlers
	}
	if packet.Kind == wire.PacketChunk {
		result, whole := split.assembler(server).Add(sender, packet.Bytes)
		switch result {
		case wire.Pending:
			return
		case wire.Broken:
			log.Error("{}: the {} half got a broken or out-of-order message part; dropped", e.name, half)
			return
		case wire.Complete:
			packet.Bytes = whole
			packet.Kind = wire.PacketWhole
		}
	}
	r := wire.NewReader(packet.Bytes, packet.Objects)
	name, schema := r.U32(), r.U32()
	if packet.Kind != wire.PacketWhole || !r.Ok() {
		log.Error("{}: the {} half got a malformed message; dropped", e.name, half)
		return
	}
	for _, h := range handlers {
		if h.typ.Name != name {
			continue
		}
		if h.typ.Schema != schema {
			log.Error("{}: {} arrived with a different definition than this build's (is the sender on another "+
				"version of the mod?); dropped", e.name, h.typ.Display)
			return
		}
		if !h.fn(split.half(server), r, sender) {
			log.Error("{}: a malformed {} reached the {} half; dropped", e.name, h.typ.Display, half)
		}
		return
	}
	if t := wire.FindType(name); t != nil {
		log.Error("{}: the {} half has no handler for {} (add On for it); dropped", e.name, half, t.Display)
	} else {
		log.Error("{}: the {} half got a message type this build doesn't know (is the sender on another version "+
			"of the mod?); dropped", e.name, half)
	}
}

// The method receiving typed messages on one side.
func inboxThunk(server bool) thunk {
	return func(obj any, a atl.Value) atl.Value {
		deliver(obj.(*splitScript), server, wire.ReadPacket(a.Index(1)), a.Index(2))
		return none
	}
}

// client_onClientDataUpdate for split classes: delivers synced typed state, or passes
// other data to the client half's OnClientDataUpdate.
func clientDataThunk(obj any, a atl.Value) atl.Value {
	split := obj.(*splitScript)
	data := a.Index(1)
	packet := wire.ReadPacket(data)
	if packet.Kind != wire.PacketNone {
		deliver(split, false, packet, atl.Value{})
	} else if f := split.entry.split.clientData; f != nil {
		f(split.half(false), data, arg[int](a, 2))
	}
	return none
}

// The split class registered as `name`, created on first use.
func splitEntryFor(name string) *classEntry {
	for _, e := range classes {
		if e.split != nil && e.name == name {
			return e
		}
	}
	e := &classEntry{name: name, split: &splitEntry{}}
	e.create = func(c *classEntry) any { return &splitScript{entry: c} }
	e.methods = append(e.methods, methodEntry{"client_onDestroy", splitClientDestroyed, sideAny})
	classes = append(classes, e)
	return e
}

// Checks mistakes that span files: two classes with one name, or a method registered
// by both halves. Runs when the game first asks for the class.
func validateClass(name string, entry, duplicate *classEntry) {
	if duplicate != nil {
		classError("atl: two Go classes are registered as \"" + name + "\"")
	}
	if entry.split == nil {
		return
	}
	for i := range entry.methods {
		for j := i + 1; j < len(entry.methods); j++ {
			if entry.methods[i].name == entry.methods[j].name {
				classError("atl: split class \"" + name + "\" registers method \"" + entry.methods[i].name +
					"\" twice (both halves, or a callback also added with Method)")
			}
		}
	}
}

// A callback of a split half: its Go name, the game callback suffix, and which halves it belongs to.
type halfDef struct {
	goName         string
	name           string
	server, client bool
	bind           func(proto any) func(half any, a atl.Value) atl.Value
}

// A halfDef's bind for halves implementing I, calling f.
func onHalf[I any](f func(o I, a atl.Value) atl.Value) func(proto any) func(any, atl.Value) atl.Value {
	return func(proto any) func(any, atl.Value) atl.Value {
		if _, ok := proto.(I); !ok {
			return nil
		}
		return func(half any, a atl.Value) atl.Value { return f(half.(I), a) }
	}
}

// Every split-half callback, in registration order. OnDestroy and OnClientDataUpdate of
// the client half are registered separately.
var halfDefs = []halfDef{
	{"OnCreate", "onCreate", true, true, onHalf(func(o interface{ OnCreate() }, a atl.Value) atl.Value { o.OnCreate(); return none })},
	{"OnDestroy", "onDestroy", true, false, onHalf(func(o interface{ OnDestroy() }, a atl.Value) atl.Value { o.OnDestroy(); return none })},
	{"OnRefresh", "onRefresh", true, true, onHalf(func(o interface{ OnRefresh() }, a atl.Value) atl.Value { o.OnRefresh(); return none })},
	{"OnFixedUpdate", "onFixedUpdate", true, true, onHalf(func(o interface{ OnFixedUpdate(float64) }, a atl.Value) atl.Value {
		o.OnFixedUpdate(arg[float64](a, 1))
		return none
	})},
	{"OnReceiveUpdate", "onReceiveUpdate", true, false, onHalf(func(o interface{ OnReceiveUpdate() }, a atl.Value) atl.Value { o.OnReceiveUpdate(); return none })},
	{"CanErase", "canErase", true, true, onHalf(func(o interface{ CanErase() bool }, a atl.Value) atl.Value { return atl.ValueOf(o.CanErase()) })},
	{"OnUnload", "onUnload", true, false, onHalf(func(o interface{ OnUnload() }, a atl.Value) atl.Value { o.OnUnload(); return none })},
	{"OnSledgehammer", "onSledgehammer", true, false, onHalf(func(o interface{ OnSledgehammer() }, a atl.Value) atl.Value { o.OnSledgehammer(); return none })},
	{"OnProjectile", "onProjectile", true, true, onHalf(func(o interface{ OnProjectile(ProjectileHit) }, a atl.Value) atl.Value {
		o.OnProjectile(ProjectileHitFromArgs(a, 1))
		return none
	})},
	{"OnMelee", "onMelee", true, true, onHalf(func(o interface{ OnMelee(MeleeHit) }, a atl.Value) atl.Value {
		o.OnMelee(MeleeHitFromArgs(a, 1))
		return none
	})},
	{"OnExplosion", "onExplosion", true, false, onHalf(func(o interface{ OnExplosion(Vec3, int, int) }, a atl.Value) atl.Value {
		o.OnExplosion(arg[Vec3](a, 1), arg[int](a, 2), arg[int](a, 3))
		return none
	})},
	{"OnCollision", "onCollision", true, true, onHalf(func(o interface{ OnCollision(CollisionHit) }, a atl.Value) atl.Value {
		o.OnCollision(CollisionHitFromArgs(a, 1))
		return none
	})},
	{"OnWorldChanged", "onWorldChanged", true, false, onHalf(func(o interface{ OnWorldChanged() }, a atl.Value) atl.Value { o.OnWorldChanged(); return none })},
	{"OnUpdate", "onUpdate", false, true, onHalf(func(o interface{ OnUpdate(float64) }, a atl.Value) atl.Value {
		o.OnUpdate(arg[float64](a, 1))
		return none
	})},
	{"OnLocalPlayerChangedWorld", "onLocalPlayerChangedWorld", false, true, onHalf(func(o interface{ OnLocalPlayerChangedWorld(World) }, a atl.Value) atl.Value {
		o.OnLocalPlayerChangedWorld(arg[World](a, 1))
		return none
	})},
	{"OnInteract", "onInteract", false, true, onHalf(func(o interface{ OnInteract(Character, bool) }, a atl.Value) atl.Value {
		o.OnInteract(arg[Character](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"CanInteract", "canInteract", false, true, onHalf(func(o interface{ CanInteract(Character) bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.CanInteract(arg[Character](a, 1)))
	})},
	{"OnTinker", "onTinker", false, true, onHalf(func(o interface{ OnTinker(Character, bool) }, a atl.Value) atl.Value {
		o.OnTinker(arg[Character](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"CanTinker", "canTinker", false, true, onHalf(func(o interface{ CanTinker(Character) bool }, a atl.Value) atl.Value {
		return atl.ValueOf(o.CanTinker(arg[Character](a, 1)))
	})},
	{"OnAction", "onAction", false, true, onHalf(func(o interface{ OnAction(int, bool) }, a atl.Value) atl.Value {
		o.OnAction(arg[int](a, 1), a.Index(2).Truthy())
		return none
	})},
	{"CanCarry", "canCarry", false, true, onHalf(func(o interface{ CanCarry() bool }, a atl.Value) atl.Value { return atl.ValueOf(o.CanCarry()) })},
	{"OnInteractThroughJoint", "onInteractThroughJoint", false, true, onHalf(func(o interface {
		OnInteractThroughJoint(Character, bool, Joint)
	}, a atl.Value) atl.Value {
		o.OnInteractThroughJoint(arg[Character](a, 1), a.Index(2).Truthy(), arg[Joint](a, 3))
		return none
	})},
	{"CanInteractThroughJoint", "canInteractThroughJoint", false, true, onHalf(func(o interface {
		CanInteractThroughJoint(Character, Joint) bool
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.CanInteractThroughJoint(arg[Character](a, 1), arg[Joint](a, 2)))
	})},
	{"GetAvailableParentConnectionCount", "getAvailableParentConnectionCount", false, true, onHalf(func(o interface {
		GetAvailableParentConnectionCount(Connection) int
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetAvailableParentConnectionCount(arg[Connection](a, 1)))
	})},
	{"GetAvailableChildConnectionCount", "getAvailableChildConnectionCount", false, true, onHalf(func(o interface {
		GetAvailableChildConnectionCount(Connection) int
	}, a atl.Value) atl.Value {
		return atl.ValueOf(o.GetAvailableChildConnectionCount(arg[Connection](a, 1)))
	})},
	{"OnChildJointRemoved", "onChildJointRemoved", false, true, onHalf(func(o interface{ OnChildJointRemoved(Joint) }, a atl.Value) atl.Value {
		o.OnChildJointRemoved(arg[Joint](a, 1))
		return none
	})},
}

// The registration of one half of a split class, as ServerClass and ClientClass return it. Chain
// On() and Method() calls on it.
type SideDef[T any] struct {
	entry  *classEntry
	server bool
}

// Registers T as the server half of a split class (see ServerShapeClass), with every callback it
// defines. The two halves can live in separate files.
//
// Parameters:
//   - className: the class name the game uses; the client half registers under the same name.
//
// Returns: the registration, to chain On() and Method() calls on.
func ServerClass[T any](className string) *SideDef[T] { return defineSide[T](className, true) }

// Registers T as the client half of a split class (see ClientShapeClass), with every callback it
// defines.
//
// Parameters:
//   - className: the class name the game uses; the server half registers under the same name.
//
// Returns: the registration, to chain On() and Method() calls on.
func ClientClass[T any](className string) *SideDef[T] { return defineSide[T](className, false) }

func defineSide[T any](className string, server bool) *SideDef[T] {
	proto := any(new(T))
	typeName := reflect.TypeOf(proto).Elem().String()
	if _, ok := proto.(scriptBase); ok {
		classError(typeName + ": a split-class half embeds sm.ServerShapeClass / sm.ClientShapeClass, not sm.ShapeClass")
	}
	sb, ok := proto.(sideBase)
	if !ok || sb.isServerHalf() != server {
		if server {
			classError("sm.ServerClass: " + typeName + " must embed sm.ServerShapeClass")
		}
		classError("sm.ClientClass: " + typeName + " must embed sm.ClientShapeClass")
	}
	for i := range callbackDefs {
		def := &callbackDefs[i]
		if def.name[0] >= 'a' && def.bind(proto) != nil {
			classError(def.goName + ": split-half callbacks drop the prefix, write " + def.goName[6:])
		}
	}
	for _, h := range halfDefs {
		if h.bind(proto) == nil {
			continue
		}
		if server && !h.server {
			classError(h.goName + " is a client callback: move it to the ClientShapeClass half")
		}
		if !server && !h.client && h.name != "onDestroy" {
			classError(h.goName + " is a server callback: move it to the ServerShapeClass half")
		}
	}
	if _, ok := proto.(interface{ OnClientDataUpdate(atl.Value, int) }); ok && server {
		classError("OnClientDataUpdate is a client callback: move it to the ClientShapeClass half")
	}
	entry := splitEntryFor(className)
	s := entry.split
	if server {
		if s.createServer != nil {
			classError("atl: a split class has two server halves")
		}
		s.createServer = func() any { return new(T) }
		s.serverType = typeName
	} else {
		if s.createClient != nil {
			classError("atl: a split class has two client halves")
		}
		s.createClient = func() any { return new(T) }
		if _, ok := proto.(interface{ OnDestroy() }); ok {
			s.clientDestroy = func(half any) { half.(interface{ OnDestroy() }).OnDestroy() }
		}
		if _, ok := proto.(interface{ OnClientDataUpdate(atl.Value, int) }); ok {
			s.clientData = func(half any, data atl.Value, channel int) {
				half.(interface{ OnClientDataUpdate(atl.Value, int) }).OnClientDataUpdate(data, channel)
			}
		}
		s.clientType = typeName
	}
	d := &SideDef[T]{entry, server}
	d.addCallbacks(proto)
	return d
}

// Registers every callback the half defines. These aren't pinned to a side, since the
// game only calls them on theirs.
func (d *SideDef[T]) addCallbacks(proto any) {
	prefix := "client_"
	if d.server {
		prefix = "server_"
	}
	for _, h := range halfDefs {
		if (d.server && !h.server) || (!d.server && !h.client) {
			continue
		}
		if f := h.bind(proto); f != nil {
			d.entry.methods = append(d.entry.methods, methodEntry{prefix + h.name, sideThunk(d.server, f), sideAny})
		}
	}
	// OnClientDataUpdate shares the game callback with Sync delivery (clientDataThunk).
	if !d.server && d.entry.split.clientData != nil {
		d.hookClientData()
	}
}

// Registers client_onClientDataUpdate once.
func (d *SideDef[T]) hookClientData() {
	if d.entry.split.clientDataHooked {
		return
	}
	d.entry.split.clientDataHooked = true
	d.entry.methods = append(d.entry.methods, methodEntry{"client_onClientDataUpdate", clientDataThunk, sideAny})
}

func (d *SideDef[T]) side() side {
	if d.server {
		return sideServer
	}
	return sideClient
}

// Adds a method of this half the game can call by name. It only runs on this half's side; a call
// that arrives on the other side is logged and dropped.
//
// Parameters:
//   - name: the method's name in Lua.
//   - fn: the method, adapted with Fn0 to FnR4, or a Method[T] that reads the raw arguments.
//
// Returns: this registration, so calls can be chained.
func (d *SideDef[T]) Method(name string, fn Method[T]) *SideDef[T] {
	d.entry.methods = append(d.entry.methods, methodEntry{name, sideThunk(d.server, func(half any, a atl.Value) atl.Value {
		return fn(half.(*T), a)
	}), d.side()})
	return d
}

// A typed-message handler of half T, built by Handle or HandleFrom.
type Handler[T any] struct {
	typ    reflect.Type
	sender bool
	fn     func(half *T, r *wire.Reader, sender atl.Value) bool
}

// Builds a typed-message handler for SideDef.On from a method that takes a message struct:
// sm.Handle((*LampClient).OnState).
//
// Parameters:
//   - f: the method; M is the message type, a plain struct.
//
// Returns: the handler.
func Handle[T, M any](f func(*T, M)) Handler[T] {
	return Handler[T]{reflect.TypeOf((*M)(nil)).Elem(), false, func(half *T, r *wire.Reader, _ atl.Value) bool {
		var msg M
		wire.Decode(r, &msg)
		if !r.Done() {
			return false
		}
		f(half, msg)
		return true
	}}
}

// Builds a typed-message handler for a server half that also gets the player who sent the message:
// sm.HandleFrom((*LampServer).OnToggle).
//
// Parameters:
//   - f: the method; M is the message type, a plain struct, and the Player is the sender.
//
// Returns: the handler.
func HandleFrom[T, M any](f func(*T, M, Player)) Handler[T] {
	return Handler[T]{reflect.TypeOf((*M)(nil)).Elem(), true, func(half *T, r *wire.Reader, sender atl.Value) bool {
		var msg M
		wire.Decode(r, &msg)
		if !r.Done() {
			return false
		}
		f(half, msg, atl.As[Player](sender))
		return true
	}}
}

// Adds a typed-message handler, built with Handle or HandleFrom. The other half sends the message
// with its network's Send(), or Sync(). Only server halves can use HandleFrom, since clients only
// hear from the server.
//
// Parameters:
//   - h: the handler.
//
// Returns: this registration, so calls can be chained.
func (d *SideDef[T]) On(h Handler[T]) *SideDef[T] {
	if !d.server && h.sender {
		classError("only server-half handlers get a sender: clients only hear from the server")
	}
	typ := wire.TypeInfoOf(h.typ)
	s := d.entry.split
	handlers := &s.clientHandlers
	if d.server {
		handlers = &s.serverHandlers
	}
	for _, e := range *handlers {
		if e.typ == typ {
			classError("atl: split class \"" + d.entry.name + "\" has two handlers for " + typ.Display)
		}
	}
	if len(*handlers) == 0 {
		inbox := wire.ClientInbox
		if d.server {
			inbox = wire.ServerInbox
		}
		d.entry.methods = append(d.entry.methods, methodEntry{inbox, inboxThunk(d.server), d.side()})
	}
	if !d.server {
		d.hookClientData()
	}
	*handlers = append(*handlers, handlerEntry{typ, func(half any, r *wire.Reader, sender atl.Value) bool {
		return h.fn(half.(*T), r, sender)
	}})
	return d
}

// Describes class `name` to the loader: its id and the methods the game-side class gets.
// Returns nil if no such class is registered.
//
//go:wasmexport atl_class_describe
func atlClassDescribe(nameHandle int32) int32 {
	return atl.Dispatch(atl.CurrentSelf(), func() atl.Value {
		name := atl.Borrow(nameHandle).String()
		found := -1
		for i, e := range classes {
			if e.name != name {
				continue
			}
			if found >= 0 {
				validateClass(name, classes[found], e)
			}
			found = i
		}
		if found < 0 {
			return none
		}
		validateClass(name, classes[found], nil)
		methods := atl.Table()
		for _, m := range classes[found].methods {
			methods.Append(m.name)
		}
		return atl.Table().Set("id", found).Set("methods", methods)
	})
}

// Calls method `method` (1-based) of class `classID` for script instance `self`,
// creating the Go object on first use.
//
//go:wasmexport atl_class_call
func atlClassCall(classID, method, self, args int32) int32 {
	if classID < 0 || int(classID) >= len(classes) {
		sys.AbortStr("atl: bad class id")
	}
	cls := classes[classID]
	if method < 1 || int(method) > len(cls.methods) {
		sys.AbortStr("atl: bad method index")
	}
	entry := cls.methods[method-1]
	return atl.Dispatch(self, func() atl.Value {
		if entry.side != sideAny && (entry.side == sideServer) != IsServer() {
			server := entry.side == sideServer
			sideName, halfType, other := "client", cls.split.clientType, "server"
			if server {
				sideName, halfType, other = "server", cls.split.serverType, "client"
			}
			log.Error("{}.{} belongs to the {} half ({}) but was called on the {}; ignored", cls.name, entry.name,
				sideName, halfType, other)
			return none
		}
		for len(instances) <= int(self) {
			instances = append(instances, instance{})
		}
		slot := &instances[self]
		if slot.obj == nil {
			slot.obj = cls.create(cls)
			slot.classID = int(classID)
			slot.obj.(scriptBase).base().self = atl.Borrow(self)
			if slot.obj.(scriptBase).kind() == kindTerrain {
				currentTerrain = slot.obj
			}
		}
		return entry.thunk(slot.obj, atl.Borrow(args))
	})
}

// Destroys the Go object of a script instance once both its sides are gone.
//
//go:wasmexport atl_class_release
func atlClassRelease(self int32) {
	if self < 0 || int(self) >= len(instances) {
		return
	}
	atl.Dispatch(self, func() atl.Value {
		atl.ReleaseOwnedBy(self, false)
		if currentTerrain != nil && currentTerrain == instances[self].obj {
			currentTerrain = nil
		}
		instances[self] = instance{}
		return none
	})
}

// Terrain fast paths: plain numbers in and out, no handle table (see TerrainScript).
//
//go:wasmexport atl_terrain_height
func atlTerrainHeight(x, y float64, lod int32) float64 {
	t, ok := currentTerrain.(interface {
		GetHeightAt(float64, float64, int) float64
	})
	if !ok {
		return 0
	}
	f := atl.BeginCall(atl.CurrentSelf())
	h := t.GetHeightAt(x, y, int(lod))
	atl.EndCall(f)
	return h
}

//go:wasmexport atl_terrain_clutter
func atlTerrainClutter(x, y float64) int32 {
	t, ok := currentTerrain.(interface{ GetClutterIdxAt(float64, float64) int })
	if !ok {
		return -1
	}
	f := atl.BeginCall(atl.CurrentSelf())
	c := t.GetClutterIdxAt(x, y)
	atl.EndCall(f)
	return int32(c)
}
