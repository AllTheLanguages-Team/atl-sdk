// The player on this client (sm.localPlayer).
// Copyright (c) 2026 The ATL Team.

package localplayer

import (
	"atl"
	"atl/sm"
	"atl/sm/physics"
)

// The local player's Player object.
//
// Returns: the player.
func Player() sm.Player { return atl.CallAs[sm.Player](atl.Cached("sm.localPlayer.getPlayer")) }

// The local player's id.
//
// Returns: the id.
func ID() int { return atl.CallAs[int](atl.Cached("sm.localPlayer.getId")) }

// The world the local player is in.
//
// Returns: the world.
func World() sm.World { return atl.CallAs[sm.World](atl.Cached("sm.localPlayer.getWorld")) }

// Where the local player's character is.
//
// Returns: the position, or (0, 0, 0) while the player has no character, for example while
// respawning.
func Position() sm.Vec3 {
	c := Player().Character()
	if !c.Valid() {
		return sm.Vec3{}
	}
	return c.WorldPosition()
}

// The direction the player is looking.
//
// Returns: a unit vector.
func Direction() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.localPlayer.getDirection")) }

// The direction to the right of where the player is looking.
//
// Returns: a unit vector.
func Right() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.localPlayer.getRight")) }

// The direction straight up from where the player is looking.
//
// Returns: a unit vector.
func Up() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.localPlayer.getUp")) }

// Turns the player's view to look in a direction.
//
// Parameters:
//   - d: the direction to look.
func SetDirection(d sm.Vec3) { atl.Cached("sm.localPlayer.setDirection").Invoke(d) }

// Casts a ray from the player's view and reports what it hits.
//
// Parameters:
//   - rng: how far the ray goes, in meters.
//   - origin: where the ray starts. Pass nil to start at the player's eyes.
//   - direction: which way the ray goes. Pass nil to use the view direction.
//
// Returns: the hit and true, or false if the ray hit nothing.
func Raycast(rng float64, origin, direction *sm.Vec3) (physics.RaycastHit, bool) {
	return physics.ToHit(atl.Cached("sm.localPlayer.getRaycast").CallAll(rng, origin, direction))
}

// The ray the game cast this frame to see what the player can interact with.
//
// Returns: the hit and true, or false if the player isn't looking at anything in reach.
func LatestRaycast() (physics.RaycastHit, bool) {
	return physics.ToHit(atl.Cached("sm.localPlayer.getLatestRaycast").CallAll())
}

// Where the game's interaction rays start, at the player's eyes.
//
// Returns: the position.
func RaycastStart() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.localPlayer.getRaycastStart")) }

// The item in the player's selected hotbar slot.
//
// Returns: the item's uuid, or a nil uuid for an empty slot.
func ActiveItem() sm.Uuid { return atl.CallAs[sm.Uuid](atl.Cached("sm.localPlayer.getActiveItem")) }

// Which hotbar slot is selected.
//
// Returns: the slot's index, starting at 0.
func SelectedHotbarSlot() int {
	return atl.CallAs[int](atl.Cached("sm.localPlayer.getSelectedHotbarSlot"))
}

// The player's inventory.
//
// Returns: the inventory container.
func Inventory() sm.Container {
	return atl.CallAs[sm.Container](atl.Cached("sm.localPlayer.getInventory"))
}

// The player's hotbar.
//
// Returns: the hotbar container.
func Hotbar() sm.Container { return atl.CallAs[sm.Container](atl.Cached("sm.localPlayer.getHotbar")) }

// The container holding what the player carries in their hands, such as a picked-up part.
//
// Returns: the carry container.
func Carry() sm.Container { return atl.CallAs[sm.Container](atl.Cached("sm.localPlayer.getCarry")) }

// How far the mouse moved this frame, horizontally (`X`) and vertically (`Y`).
type MouseDelta struct {
	X, Y float64
}

// Reads how far the mouse moved this frame.
//
// Returns: the horizontal and vertical movement.
func ReadMouseDelta() MouseDelta {
	r := atl.Cached("sm.localPlayer.getMouseDelta").CallAll()
	return MouseDelta{sm.At[float64](r, 0), sm.At[float64](r, 1)}
}

// The player's aim sensitivity setting.
//
// Returns: the sensitivity.
func AimSensitivity() float64 {
	return atl.CallAs[float64](atl.Cached("sm.localPlayer.getAimSensitivity"))
}

// Whether the player sees through their character's eyes rather than from behind.
//
// Returns: true in first person.
func IsInFirstPersonView() bool {
	return atl.CallAs[bool](atl.Cached("sm.localPlayer.isInFirstPersonView"))
}

// Whether the player is holding the sprint key.
//
// Returns: true while sprint is held.
func WantsSprint() bool { return atl.CallAs[bool](atl.Cached("sm.localPlayer.getWantsSprint")) }

// Stops or restarts the player's movement and looking around, for example while one of your menus
// is open.
//
// Parameters:
//   - locked: true to lock the controls, false to give them back.
func SetLockedControls(locked bool) { atl.Cached("sm.localPlayer.setLockedControls").Invoke(locked) }

// Stops or allows sprinting.
//
// Parameters:
//   - block: true to stop the player from sprinting.
func SetBlockSprinting(block bool) { atl.Cached("sm.localPlayer.setBlockSprinting").Invoke(block) }

// Adds a model to the first person view, such as a tool held in the player's hands.
//
// Parameters:
//   - rend: the renderable's path.
func AddRenderable(rend string) { atl.Cached("sm.localPlayer.addRenderable").Invoke(rend) }

// Removes a model that AddRenderable() added to the first person view.
//
// Parameters:
//   - rend: the renderable's path.
func RemoveRenderable(rend string) { atl.Cached("sm.localPlayer.removeRenderable").Invoke(rend) }

// Shows a frame of a first person animation, such as a tool's swing. Call it every frame to play
// it.
//
// Parameters:
//   - name: the animation's name.
//   - time: how far into the animation to show, in seconds.
//   - weight: how strongly it blends over other animations, from 0 to 1. Pass nil for full
//     strength.
//   - looping: true if the animation repeats.
func UpdateFpAnimation(name string, time float64, weight *float64, looping bool) {
	atl.Cached("sm.localPlayer.updateFpAnimation").Invoke(name, time, weight, looping)
}

// Where a bone of the first person model is, for example to start an effect at the tip of a tool.
//
// Parameters:
//   - bone: the bone's name.
//
// Returns: the position, in world space.
func FpBonePosition(bone string) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.localPlayer.getFpBonePos"), bone)
}

// Facts about a first person animation, such as its duration.
//
// Parameters:
//   - name: the animation's name.
//
// Returns: the animation's details.
func FpAnimationInfo(name string) sm.AnimationInfo {
	return atl.CallAs[sm.AnimationInfo](atl.Cached("sm.localPlayer.getFpAnimationInfo"), name)
}

// The paint color of what the player is carrying.
//
// Returns: the color.
func CarryColor() sm.Color { return atl.CallAs[sm.Color](atl.Cached("sm.localPlayer.getCarryColor")) }

// The lift the player owns, if they have placed one.
//
// Returns: the lift, or an empty one if the player has no lift.
func OwnedLift() sm.Lift { return atl.CallAs[sm.Lift](atl.Cached("sm.localPlayer.getOwnedLift")) }

// Whether the player's tool is using the secondary action, for example aiming down sights.
//
// Returns: true while the secondary action is in use.
func SecondaryInteractBusy() bool {
	return atl.CallAs[bool](atl.Cached("sm.localPlayer.secondaryInteractBusy"))
}

// A position and rotation in the world.
type Placement struct {
	Position sm.Vec3
	Rotation sm.Quat
}

// Where the part or block the player is about to build would go.
//
// Returns: its position and rotation, and true; or false if the player isn't placing anything.
func ConstructionPlacement() (Placement, bool) {
	r := atl.Cached("sm.localPlayer.getConstructionPlacement").CallAll()
	if len(r) == 0 || r[0].IsNil() {
		return Placement{}, false
	}
	return Placement{atl.As[sm.Vec3](r[0]), sm.At[sm.Quat](r, 1)}, true
}

// The name of a garment (a cosmetic clothing item).
//
// Parameters:
//   - u: the garment's uuid.
//
// Returns: the name.
func GarmentName(u sm.Uuid) string {
	return atl.CallAs[string](atl.Cached("sm.localPlayer.getGarmentName"), u)
}

// The title of a garment in capital letters, as shown in the outfit menu.
//
// Parameters:
//   - u: the garment's uuid.
//
// Returns: the title.
func GarmentUpperCaseTitle(u sm.Uuid) string {
	return atl.CallAs[string](atl.Cached("sm.localPlayer.getGarmentUpperCaseTitle"), u)
}

// Whether the player has unlocked a garment.
//
// Parameters:
//   - u: the garment's uuid.
//
// Returns: true if it's unlocked.
func IsGarmentUnlocked(u sm.Uuid) bool {
	return atl.CallAs[bool](atl.Cached("sm.localPlayer.isGarmentUnlocked"), u)
}

// Unlocks a quest reward cosmetic for the player. Survival only.
//
// Parameters:
//   - u: the item's uuid.
func GrantQuestItem(u sm.Uuid) { atl.Cached("sm.localPlayer.grantQuestItem").Invoke(u) }
