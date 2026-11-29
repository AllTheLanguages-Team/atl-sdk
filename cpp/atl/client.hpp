// Client-only APIs: the local player (sm.localPlayer) and the camera (sm.camera).
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm {

/// The player on this client.
namespace localPlayer {
/// The local Player object.
inline Player player() { return ATL_GLOBAL("sm.localPlayer.getPlayer").call<Player>(); }
/// The local player's id.
inline int id() { return ATL_GLOBAL("sm.localPlayer.getId").call<int>(); }
/// The world the local player is in.
inline World world() { return ATL_GLOBAL("sm.localPlayer.getWorld").call<World>(); }

/// The local character's position, or zero when there is no character.
inline Vec3 position() {
    Character c = player().character();
    return c ? c.worldPosition() : Vec3{};
}
/// The look direction and the directions to its right and up.
inline Vec3 direction() { return ATL_GLOBAL("sm.localPlayer.getDirection").call<Vec3>(); }
inline Vec3 right() { return ATL_GLOBAL("sm.localPlayer.getRight").call<Vec3>(); }
inline Vec3 up() { return ATL_GLOBAL("sm.localPlayer.getUp").call<Vec3>(); }
/// Turns the view to face direction d.
inline void setDirection(Vec3 d) { ATL_GLOBAL("sm.localPlayer.setDirection").call<void>(d); }

/// Raycasts from the player's view up to `range` meters; origin and direction default to the view.
inline Optional<physics::RaycastHit> raycast(double range, Optional<Vec3> origin = atl::none,
                                             Optional<Vec3> direction = atl::none) {
    return physics::toHit(ATL_GLOBAL("sm.localPlayer.getRaycast").callAll(range, origin, direction));
}
/// The raycast the game made for the player's interaction this frame.
inline Optional<physics::RaycastHit> latestRaycast() {
    return physics::toHit(ATL_GLOBAL("sm.localPlayer.getLatestRaycast").callAll());
}
/// Where interaction raycasts start.
inline Vec3 raycastStart() { return ATL_GLOBAL("sm.localPlayer.getRaycastStart").call<Vec3>(); }

/// The uuid of the item in the selected hotbar slot.
inline Uuid activeItem() { return ATL_GLOBAL("sm.localPlayer.getActiveItem").call<Uuid>(); }
/// The selected hotbar slot index.
inline int selectedHotbarSlot() { return ATL_GLOBAL("sm.localPlayer.getSelectedHotbarSlot").call<int>(); }
/// The player's inventory, hotbar and carried-item containers.
inline Container inventory() { return ATL_GLOBAL("sm.localPlayer.getInventory").call<Container>(); }
inline Container hotbar() { return ATL_GLOBAL("sm.localPlayer.getHotbar").call<Container>(); }
inline Container carry() { return ATL_GLOBAL("sm.localPlayer.getCarry").call<Container>(); }

/// Mouse movement this frame.
struct MouseDelta {
    double x = 0, y = 0;
};
/// Reads this frame's mouse movement.
inline MouseDelta mouseDelta() {
    auto r = ATL_GLOBAL("sm.localPlayer.getMouseDelta").callAll();
    return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
}
/// The player's aim sensitivity setting.
inline double aimSensitivity() { return ATL_GLOBAL("sm.localPlayer.getAimSensitivity").call<double>(); }
/// True in first person view.
inline bool isInFirstPersonView() { return ATL_GLOBAL("sm.localPlayer.isInFirstPersonView").call<bool>(); }
/// True while the sprint input is held.
inline bool wantsSprint() { return ATL_GLOBAL("sm.localPlayer.getWantsSprint").call<bool>(); }

/// Freezes movement and look input, e.g. while one of your menus is open.
inline void setLockedControls(bool locked) { ATL_GLOBAL("sm.localPlayer.setLockedControls").call<void>(locked); }
/// Prevents sprinting.
inline void setBlockSprinting(bool block) { ATL_GLOBAL("sm.localPlayer.setBlockSprinting").call<void>(block); }
/// Adds / removes a renderable drawn on the first person view model.
inline void addRenderable(StringView rend) { ATL_GLOBAL("sm.localPlayer.addRenderable").call<void>(rend); }
inline void removeRenderable(StringView rend) { ATL_GLOBAL("sm.localPlayer.removeRenderable").call<void>(rend); }
/// Plays a first person animation at `time` with an optional blend weight.
inline void updateFpAnimation(StringView name, double time, Optional<double> weight = atl::none, bool looping = false) {
    ATL_GLOBAL("sm.localPlayer.updateFpAnimation").call<void>(name, time, weight, looping);
}
/// World position of a bone of the first person model.
inline Vec3 fpBonePosition(StringView bone) { return ATL_GLOBAL("sm.localPlayer.getFpBonePos").call<Vec3>(bone); }
/// Information about a first person animation.
inline AnimationInfo fpAnimationInfo(StringView name) {
    return AnimationInfo::from(ATL_GLOBAL("sm.localPlayer.getFpAnimationInfo").call(name));
}

/// The color of the carried item.
inline Color carryColor() { return ATL_GLOBAL("sm.localPlayer.getCarryColor").call<Color>(); }
/// The lift the local player owns.
inline Lift ownedLift() { return ATL_GLOBAL("sm.localPlayer.getOwnedLift").call<Lift>(); }
/// True while the equipped tool uses the secondary interaction (e.g. aiming).
inline bool secondaryInteractBusy() { return ATL_GLOBAL("sm.localPlayer.secondaryInteractBusy").call<bool>(); }

/// A position and rotation.
struct Placement {
    Vec3 position;
    Quat rotation;
};
/// Where the shape being placed would go, or none when the player isn't placing.
inline Optional<Placement> constructionPlacement() {
    auto r = ATL_GLOBAL("sm.localPlayer.getConstructionPlacement").callAll();
    if (r.empty() || r[0].isNil()) return atl::none;
    return Placement{r[0].as<Vec3>(), r.size() > 1 ? r[1].as<Quat>() : Quat{}};
}

/// A garment's (cosmetic's) name and its upper-case title.
inline String garmentName(const Uuid &u) { return ATL_GLOBAL("sm.localPlayer.getGarmentName").call<String>(u); }
inline String garmentUpperCaseTitle(const Uuid &u) {
    return ATL_GLOBAL("sm.localPlayer.getGarmentUpperCaseTitle").call<String>(u);
}
/// True if the player has unlocked a garment.
inline bool isGarmentUnlocked(const Uuid &u) { return ATL_GLOBAL("sm.localPlayer.isGarmentUnlocked").call<bool>(u); }
/// Survival only: unlocks a cosmetic.
inline void grantQuestItem(const Uuid &u) { ATL_GLOBAL("sm.localPlayer.grantQuestItem").call<void>(u); }
}

/// The game camera. Reading works anywhere; setters require a scripted state.
namespace camera {
/// Camera modes (sm.camera.state).
enum class State : int {
    Default = 1,
    CutsceneFP = 2,
    CutsceneTP = 3,
    ForcedTP = 4,
    GyroSeatFP = 5,
    GyroSeatTP = 6,
    ScriptedTP = 7,
    SeatLockedCamera = 8,
};

/// The camera's position, rotation and directions.
inline Vec3 position() { return ATL_GLOBAL("sm.camera.getPosition").call<Vec3>(); }
inline Quat rotation() { return ATL_GLOBAL("sm.camera.getRotation").call<Quat>(); }
inline Vec3 direction() { return ATL_GLOBAL("sm.camera.getDirection").call<Vec3>(); }
inline Vec3 right() { return ATL_GLOBAL("sm.camera.getRight").call<Vec3>(); }
inline Vec3 up() { return ATL_GLOBAL("sm.camera.getUp").call<Vec3>(); }
/// The current and default field of view in degrees.
inline double fov() { return ATL_GLOBAL("sm.camera.getFov").call<double>(); }
inline double defaultFov() { return ATL_GLOBAL("sm.camera.getDefaultFov").call<double>(); }
/// The camera's default position and rotation.
inline Vec3 defaultPosition() { return ATL_GLOBAL("sm.camera.getDefaultPosition").call<Vec3>(); }
inline Quat defaultRotation() { return ATL_GLOBAL("sm.camera.getDefaultRotation").call<Quat>(); }

/// The current state as a number (compare with State values).
inline int state() { return ATL_GLOBAL("sm.camera.getCameraState").call<int>(); }
/// Switches camera state. Set a scripted state (e.g. State::CutsceneTP) to control
/// position, rotation and fov; set State::Default to give control back.
inline void setState(State s) { ATL_GLOBAL("sm.camera.setCameraState").call<void>(static_cast<int>(s)); }
/// Switches camera state by engine name (sm.camera.state[name]), for states not in the enum, e.g. "forcedFP".
inline void setState(StringView name) {
    ATL_GLOBAL("sm.camera.setCameraState").call<void>(ATL_GLOBAL("sm.camera.state")[name]);
}
/// Sets position, rotation, direction or fov while in a scripted state.
inline void setPosition(Vec3 p) { ATL_GLOBAL("sm.camera.setPosition").call<void>(p); }
inline void setRotation(Quat q) { ATL_GLOBAL("sm.camera.setRotation").call<void>(q); }
inline void setDirection(Vec3 d) { ATL_GLOBAL("sm.camera.setDirection").call<void>(d); }
inline void setFov(double fov) { ATL_GLOBAL("sm.camera.setFov").call<void>(fov); }
/// Shakes the camera with the given strength.
inline void shake(double strength) { ATL_GLOBAL("sm.camera.setShake").call<void>(strength); }
/// Sets the third person zoom steps (on foot / seated).
inline void setPullback(int step, int seatedStep) { ATL_GLOBAL("sm.camera.setCameraPullback").call<void>(step, seatedStep); }
/// Third person zoom steps.
struct Pullback {
    int step = 0, seatedStep = 0;
};
/// Reads the third person zoom steps.
inline Pullback pullback() {
    auto r = ATL_GLOBAL("sm.camera.getCameraPullback").callAll();
    return {r.size() > 0 ? static_cast<int>(r[0].toNumber()) : 0, r.size() > 1 ? static_cast<int>(r[1].toNumber()) : 0};
}
/// Settings for State::SeatLockedCamera: pullback distance, up offset and local orientation.
inline void setSeatLockedPullback(double distance) {
    ATL_GLOBAL("sm.camera.setSeatLockedCameraPullback").call<void>(distance);
}
inline void setSeatLockedUpOffset(double offset) { ATL_GLOBAL("sm.camera.setSeatLockedCameraUpOffset").call<void>(offset); }
inline void setSeatLockedLocalDirection(Vec3 d) { ATL_GLOBAL("sm.camera.setSeatLockedLocalDirection").call<void>(d); }
inline void setSeatLockedLocalUp(Vec3 up) { ATL_GLOBAL("sm.camera.setSeatLockedLocalUp").call<void>(up); }
/// Which way the character faces after leaving the seat (none for the default).
inline void setUnseatDirection(Optional<Vec3> worldDirection = atl::none) {
    ATL_GLOBAL("sm.camera.setUnseatDirection").call<void>(worldDirection);
}
/// How far a sphere can travel from `start` along `direction` before hitting something.
inline double sphereCast(double radius, Vec3 start, Vec3 direction) {
    return ATL_GLOBAL("sm.camera.cameraSphereCast").call<double>(radius, start, direction);
}
} // namespace camera

} // namespace sm
