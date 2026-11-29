// Client-only APIs: the local player (sm.localPlayer) and the camera (sm.camera).
// Copyright (c) 2026 The ATL Team.

use super::*;

/// The player on this client.
pub mod local_player {
    use super::*;

    /// Where the local player's character is.
    ///
    /// # Returns
    /// The position, or (0, 0, 0) while the player has no character, for example while respawning.
    pub fn position() -> Vec3 {
        let c = player().character();
        if c.is_nil() {
            Vec3::ZERO
        } else {
            c.world_position()
        }
    }

    /// Casts a ray from the player's view and reports what it hits.
    ///
    /// # Arguments
    /// * `range` - how far the ray goes, in meters.
    /// * `origin` - where the ray starts. Pass None to start at the player's eyes.
    /// * `direction` - which way the ray goes. Pass None to use the view direction.
    ///
    /// # Returns
    /// The hit, or None if the ray hit nothing.
    pub fn raycast(range: f64, origin: Option<Vec3>, direction: Option<Vec3>) -> Option<physics::RaycastHit> {
        physics::to_hit(&global!("sm.localPlayer.getRaycast").call_all((range, origin, direction)))
    }

    /// The ray the game cast this frame to see what the player can interact with.
    ///
    /// # Returns
    /// The hit, or None if the player isn't looking at anything in reach.
    pub fn latest_raycast() -> Option<physics::RaycastHit> {
        physics::to_hit(&global!("sm.localPlayer.getLatestRaycast").call_all(()))
    }

    /// How far the mouse moved this frame, horizontally (`x`) and vertically (`y`).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct MouseDelta {
        pub x: f64,
        pub y: f64,
    }

    /// Reads how far the mouse moved this frame.
    ///
    /// # Returns
    /// The horizontal and vertical movement.
    pub fn mouse_delta() -> MouseDelta {
        let r = global!("sm.localPlayer.getMouseDelta").call_all(());
        MouseDelta { x: r.first().map_or(0.0, |v| v.to_number()), y: r.get(1).map_or(0.0, |v| v.to_number()) }
    }

    /// Facts about a first person animation, such as its duration.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    ///
    /// # Returns
    /// The animation's details.
    pub fn fp_animation_info(name: &str) -> AnimationInfo {
        AnimationInfo::from_table(&global!("sm.localPlayer.getFpAnimationInfo").call((name,)))
    }

    /// A position and rotation in the world.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Placement {
        pub position: Vec3,
        pub rotation: Quat,
    }

    /// Where the part or block the player is about to build would go.
    ///
    /// # Returns
    /// Its position and rotation, or None if the player isn't placing anything.
    pub fn construction_placement() -> Option<Placement> {
        let r = global!("sm.localPlayer.getConstructionPlacement").call_all(());
        if r.is_empty() || r[0].is_nil() {
            return None;
        }
        Some(Placement { position: r[0].to(), rotation: r.get(1).map(|v| v.to()).unwrap_or_default() })
    }

    /// The local player's Player object.
    ///
    /// # Returns
    /// The player.
    pub fn player() -> Player {
        global!("sm.localPlayer.getPlayer").call(())
    }

    /// The local player's id.
    ///
    /// # Returns
    /// The id.
    pub fn id() -> i32 {
        global!("sm.localPlayer.getId").call(())
    }

    /// The world the local player is in.
    ///
    /// # Returns
    /// The world.
    pub fn world() -> World {
        global!("sm.localPlayer.getWorld").call(())
    }

    /// The direction the player is looking.
    ///
    /// # Returns
    /// A unit vector.
    pub fn direction() -> Vec3 {
        global!("sm.localPlayer.getDirection").call(())
    }

    /// The direction to the right of where the player is looking.
    ///
    /// # Returns
    /// A unit vector.
    pub fn right() -> Vec3 {
        global!("sm.localPlayer.getRight").call(())
    }

    /// The direction straight up from where the player is looking.
    ///
    /// # Returns
    /// A unit vector.
    pub fn up() -> Vec3 {
        global!("sm.localPlayer.getUp").call(())
    }

    /// Turns the player's view to look in a direction.
    ///
    /// # Arguments
    /// * `d` - the direction to look.
    pub fn set_direction(d: Vec3) {
        global!("sm.localPlayer.setDirection").call((d,))
    }

    /// Where the game's interaction rays start, at the player's eyes.
    ///
    /// # Returns
    /// The position.
    pub fn raycast_start() -> Vec3 {
        global!("sm.localPlayer.getRaycastStart").call(())
    }

    /// The item in the player's selected hotbar slot.
    ///
    /// # Returns
    /// The item's uuid, or a nil uuid for an empty slot.
    pub fn active_item() -> Uuid {
        global!("sm.localPlayer.getActiveItem").call(())
    }

    /// Which hotbar slot is selected.
    ///
    /// # Returns
    /// The slot's index, starting at 0.
    pub fn selected_hotbar_slot() -> i32 {
        global!("sm.localPlayer.getSelectedHotbarSlot").call(())
    }

    /// The player's inventory.
    ///
    /// # Returns
    /// The inventory container.
    pub fn inventory() -> Container {
        global!("sm.localPlayer.getInventory").call(())
    }

    /// The player's hotbar.
    ///
    /// # Returns
    /// The hotbar container.
    pub fn hotbar() -> Container {
        global!("sm.localPlayer.getHotbar").call(())
    }

    /// The container holding what the player carries in their hands, such as a picked-up part.
    ///
    /// # Returns
    /// The carry container.
    pub fn carry() -> Container {
        global!("sm.localPlayer.getCarry").call(())
    }

    /// The player's aim sensitivity setting.
    ///
    /// # Returns
    /// The sensitivity.
    pub fn aim_sensitivity() -> f64 {
        global!("sm.localPlayer.getAimSensitivity").call(())
    }

    /// Whether the player sees through their character's eyes rather than from behind.
    ///
    /// # Returns
    /// True in first person.
    pub fn is_in_first_person_view() -> bool {
        global!("sm.localPlayer.isInFirstPersonView").call(())
    }

    /// Whether the player is holding the sprint key.
    ///
    /// # Returns
    /// True while sprint is held.
    pub fn wants_sprint() -> bool {
        global!("sm.localPlayer.getWantsSprint").call(())
    }

    /// Stops or restarts the player's movement and looking around, for example while one of your menus
    /// is open.
    ///
    /// # Arguments
    /// * `locked` - true to lock the controls, false to give them back.
    pub fn set_locked_controls(locked: bool) {
        global!("sm.localPlayer.setLockedControls").call((locked,))
    }

    /// Stops or allows sprinting.
    ///
    /// # Arguments
    /// * `block` - true to stop the player from sprinting.
    pub fn set_block_sprinting(block: bool) {
        global!("sm.localPlayer.setBlockSprinting").call((block,))
    }

    /// Adds a model to the first person view, such as a tool held in the player's hands.
    ///
    /// # Arguments
    /// * `rend` - the renderable's path.
    pub fn add_renderable(rend: &str) {
        global!("sm.localPlayer.addRenderable").call((rend,))
    }

    /// Removes a model that add_renderable() added to the first person view.
    ///
    /// # Arguments
    /// * `rend` - the renderable's path.
    pub fn remove_renderable(rend: &str) {
        global!("sm.localPlayer.removeRenderable").call((rend,))
    }

    /// Shows a frame of a first person animation, such as a tool's swing. Call it every frame to play
    /// it.
    ///
    /// # Arguments
    /// * `name` - the animation's name.
    /// * `time` - how far into the animation to show, in seconds.
    /// * `weight` - how strongly it blends over other animations, from 0 to 1. Pass None for full
    ///   strength.
    /// * `looping` - true if the animation repeats.
    pub fn update_fp_animation(name: &str, time: f64, weight: Option<f64>, looping: bool) {
        global!("sm.localPlayer.updateFpAnimation").call((name, time, weight, looping))
    }

    /// Where a bone of the first person model is, for example to start an effect at the tip of a tool.
    ///
    /// # Arguments
    /// * `bone` - the bone's name.
    ///
    /// # Returns
    /// The position, in world space.
    pub fn fp_bone_position(bone: &str) -> Vec3 {
        global!("sm.localPlayer.getFpBonePos").call((bone,))
    }

    /// The paint color of what the player is carrying.
    ///
    /// # Returns
    /// The color.
    pub fn carry_color() -> Color {
        global!("sm.localPlayer.getCarryColor").call(())
    }

    /// The lift the player owns, if they have placed one.
    ///
    /// # Returns
    /// The lift, or an empty one if the player has no lift.
    pub fn owned_lift() -> Lift {
        global!("sm.localPlayer.getOwnedLift").call(())
    }

    /// Whether the player's tool is using the secondary action, for example aiming down sights.
    ///
    /// # Returns
    /// True while the secondary action is in use.
    pub fn secondary_interact_busy() -> bool {
        global!("sm.localPlayer.secondaryInteractBusy").call(())
    }

    /// The name of a garment (a cosmetic clothing item).
    ///
    /// # Arguments
    /// * `u` - the garment's uuid.
    ///
    /// # Returns
    /// The name.
    pub fn garment_name(u: Uuid) -> String {
        global!("sm.localPlayer.getGarmentName").call((u,))
    }

    /// The title of a garment in capital letters, as shown in the outfit menu.
    ///
    /// # Arguments
    /// * `u` - the garment's uuid.
    ///
    /// # Returns
    /// The title.
    pub fn garment_upper_case_title(u: Uuid) -> String {
        global!("sm.localPlayer.getGarmentUpperCaseTitle").call((u,))
    }

    /// Whether the player has unlocked a garment.
    ///
    /// # Arguments
    /// * `u` - the garment's uuid.
    ///
    /// # Returns
    /// True if it's unlocked.
    pub fn is_garment_unlocked(u: Uuid) -> bool {
        global!("sm.localPlayer.isGarmentUnlocked").call((u,))
    }

    /// Unlocks a quest reward cosmetic for the player. Survival only.
    ///
    /// # Arguments
    /// * `u` - the item's uuid.
    pub fn grant_quest_item(u: Uuid) {
        global!("sm.localPlayer.grantQuestItem").call((u,))
    }
}
/// The game camera. Reading works anywhere; setters require a scripted state.
pub mod camera {
    use super::*;
    /// Camera modes (sm.camera.state).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(i32)]
    pub enum State {
        Default = 1,
        CutsceneFp = 2,
        CutsceneTp = 3,
        ForcedTp = 4,
        GyroSeatFp = 5,
        GyroSeatTp = 6,
        ScriptedTp = 7,
        SeatLockedCamera = 8,
    }

    /// Switches the camera's mode. Switch to a scripted state such as State::CutsceneTP to place the
    /// camera yourself, and back to State::Default to give control back to the player.
    ///
    /// # Arguments
    /// * `s` - the mode to switch to.
    pub fn set_state(s: State) {
        global!("sm.camera.setCameraState").call::<()>((s as i32,))
    }

    /// Switches the camera's mode by the game's name for it, for modes not in State.
    ///
    /// # Arguments
    /// * `name` - a key of sm.camera.state, such as "forcedFP".
    pub fn set_state_named(name: &str) {
        global!("sm.camera.setCameraState").call::<()>((global!("sm.camera.state").field(name),))
    }

    /// How far the third person camera is zoomed out, in steps: on foot (`step`) and seated
    /// (`seated_step`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Pullback {
        pub step: i32,
        pub seated_step: i32,
    }

    /// Reads how far the third person camera is zoomed out.
    ///
    /// # Returns
    /// The zoom steps on foot and seated.
    pub fn pullback() -> Pullback {
        let r = global!("sm.camera.getCameraPullback").call_all(());
        Pullback {
            step: r.first().map_or(0, |v| v.to_number() as i32),
            seated_step: r.get(1).map_or(0, |v| v.to_number() as i32),
        }
    }

    /// Where the camera is.
    ///
    /// # Returns
    /// The position, in world space.
    pub fn position() -> Vec3 {
        global!("sm.camera.getPosition").call(())
    }

    /// How the camera is rotated.
    ///
    /// # Returns
    /// The rotation.
    pub fn rotation() -> Quat {
        global!("sm.camera.getRotation").call(())
    }

    /// The direction the camera looks.
    ///
    /// # Returns
    /// A unit vector.
    pub fn direction() -> Vec3 {
        global!("sm.camera.getDirection").call(())
    }

    /// The direction to the camera's right.
    ///
    /// # Returns
    /// A unit vector.
    pub fn right() -> Vec3 {
        global!("sm.camera.getRight").call(())
    }

    /// The direction straight up from the camera's view.
    ///
    /// # Returns
    /// A unit vector.
    pub fn up() -> Vec3 {
        global!("sm.camera.getUp").call(())
    }

    /// The camera's current field of view.
    ///
    /// # Returns
    /// The field of view, in degrees.
    pub fn fov() -> f64 {
        global!("sm.camera.getFov").call(())
    }

    /// The field of view from the player's settings.
    ///
    /// # Returns
    /// The field of view, in degrees.
    pub fn default_fov() -> f64 {
        global!("sm.camera.getDefaultFov").call(())
    }

    /// Where the camera would be if no script controlled it.
    ///
    /// # Returns
    /// The position, in world space.
    pub fn default_position() -> Vec3 {
        global!("sm.camera.getDefaultPosition").call(())
    }

    /// How the camera would be rotated if no script controlled it.
    ///
    /// # Returns
    /// The rotation.
    pub fn default_rotation() -> Quat {
        global!("sm.camera.getDefaultRotation").call(())
    }

    /// The camera's current mode.
    ///
    /// # Returns
    /// The mode as a number; compare it with the State values.
    pub fn state() -> i32 {
        global!("sm.camera.getCameraState").call(())
    }

    /// Moves the camera. Only works in a scripted state.
    ///
    /// # Arguments
    /// * `p` - the new position, in world space.
    pub fn set_position(p: Vec3) {
        global!("sm.camera.setPosition").call((p,))
    }

    /// Rotates the camera. Only works in a scripted state.
    ///
    /// # Arguments
    /// * `q` - the new rotation.
    pub fn set_rotation(q: Quat) {
        global!("sm.camera.setRotation").call((q,))
    }

    /// Points the camera in a direction. Only works in a scripted state.
    ///
    /// # Arguments
    /// * `d` - the direction to look.
    pub fn set_direction(d: Vec3) {
        global!("sm.camera.setDirection").call((d,))
    }

    /// Sets the field of view. Only works in a scripted state.
    ///
    /// # Arguments
    /// * `fov` - the field of view, in degrees.
    pub fn set_fov(fov: f64) {
        global!("sm.camera.setFov").call((fov,))
    }

    /// Shakes the camera, for example for an explosion.
    ///
    /// # Arguments
    /// * `strength` - how strongly it shakes; 0 stops it.
    pub fn shake(strength: f64) {
        global!("sm.camera.setShake").call((strength,))
    }

    /// Sets how far behind the character the third person camera sits.
    ///
    /// # Arguments
    /// * `step` - the zoom step on foot.
    /// * `seated_step` - the zoom step while seated.
    pub fn set_pullback(step: i32, seated_step: i32) {
        global!("sm.camera.setCameraPullback").call((step, seated_step))
    }

    /// Sets how far behind the seat the camera sits in State::SeatLockedCamera.
    ///
    /// # Arguments
    /// * `distance` - the distance, in meters.
    pub fn set_seat_locked_pullback(distance: f64) {
        global!("sm.camera.setSeatLockedCameraPullback").call((distance,))
    }

    /// Raises or lowers the camera in State::SeatLockedCamera.
    ///
    /// # Arguments
    /// * `offset` - the height offset, in meters.
    pub fn set_seat_locked_up_offset(offset: f64) {
        global!("sm.camera.setSeatLockedCameraUpOffset").call((offset,))
    }

    /// Sets which way the camera looks in State::SeatLockedCamera, relative to the seat.
    ///
    /// # Arguments
    /// * `d` - the direction, in the seat's local space.
    pub fn set_seat_locked_local_direction(d: Vec3) {
        global!("sm.camera.setSeatLockedLocalDirection").call((d,))
    }

    /// Sets which way is up for the camera in State::SeatLockedCamera, relative to the seat.
    ///
    /// # Arguments
    /// * `up` - the up direction, in the seat's local space.
    pub fn set_seat_locked_local_up(up: Vec3) {
        global!("sm.camera.setSeatLockedLocalUp").call((up,))
    }

    /// Sets which way the character faces after getting out of a seat.
    ///
    /// # Arguments
    /// * `world_direction` - the direction to face. Pass None for the game's default.
    pub fn set_unseat_direction(world_direction: Option<Vec3>) {
        global!("sm.camera.setUnseatDirection").call((world_direction,))
    }

    /// Checks how far the camera could move in a direction before hitting something, to keep it from
    /// clipping through walls.
    ///
    /// # Arguments
    /// * `radius` - the radius of the sphere moved along the path, in meters.
    /// * `start` - where the movement starts.
    /// * `direction` - the direction and full length of the movement.
    ///
    /// # Returns
    /// How far it gets before a hit, as a fraction of `direction` from 0 to 1.
    pub fn sphere_cast(radius: f64, start: Vec3, direction: Vec3) -> f64 {
        global!("sm.camera.cameraSphereCast").call((radius, start, direction))
    }
}

