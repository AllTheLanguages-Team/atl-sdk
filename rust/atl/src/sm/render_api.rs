// Rendering and visual helpers: sm.render, sm.visualization, sm.debris,
// sm.particle, sm.cullSphereGroup, sm.builderGuide and sm.jsonGui.
// Copyright (c) 2026 The ATL Team.

use super::*;

/// Render setting overrides. Mostly [client]; each reset* restores the default.
pub mod render {
    use super::*;

    /// A point on the screen, in pixels.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct ScreenPoint {
        pub x: f64,
        pub y: f64,
    }

    /// Works out where a point in the world appears on screen.
    ///
    /// # Arguments
    /// * `world` - the point, in world space.
    /// * `width` - the screen's width, in pixels.
    /// * `height` - the screen's height, in pixels.
    ///
    /// # Returns
    /// The point's screen position, in pixels.
    pub fn to_screen(world: Vec3, width: i32, height: i32) -> ScreenPoint {
        let r = global!("sm.render.getScreenCoordinatesFromWorldPosition").call_all((world, width, height));
        ScreenPoint { x: r.first().map_or(0.0, |v| v.to_number()), y: r.get(1).map_or(0.0, |v| v.to_number()) }
    }

    /// Fog settings for set_fog(): fog that thickens with distance (start, end, falloff and colors),
    /// fog that thickens with height (the vertical fields), and how far away it fades in.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Fog {
        pub start_distance: f64,
        pub end_distance: f64,
        pub falloff: f64,
        pub start_color: Color,
        pub end_color: Color,
        pub vertical_opacity: f64,
        pub vertical_fade_distance: f64,
        pub vertical_falloff: f64,
        pub vertical_start: f64,
        pub vertical_end: f64,
        pub vertical_start_color: Color,
        pub vertical_end_color: Color,
        pub fade_distance: f64,
    }

    /// Overrides the fog.
    ///
    /// # Arguments
    /// * `f` - the fog settings.
    pub fn set_fog(f: &Fog) {
        global!("sm.render.setFog").call::<()>((
            f.start_distance,
            f.end_distance,
            f.falloff,
            f.start_color,
            f.end_color,
            f.vertical_opacity,
            f.vertical_fade_distance,
            f.vertical_falloff,
            f.vertical_start,
            f.vertical_end,
            f.vertical_start_color,
            f.vertical_end_color,
            f.fade_distance,
        ))
    }

    /// Settings for the light that follows the camera so nearby things are never pitch black: its
    /// strength, range and color up close, and optionally different values far away.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct CameraLight {
        pub intensity: f64,
        pub range: f64,
        pub color: Color,
        pub far_intensity: Option<f64>,
        pub far_range: Option<f64>,
        pub far_color: Option<Color>,
    }

    /// Cloud settings for set_clouds(): how much of the sky is covered, the clouds' height, size and
    /// shape, how sunlight affects them, and how they drift.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Clouds {
        pub coverage: f64,
        pub height: f64,
        pub radius: f64,
        pub tallness_scale: f64,
        pub directional_light_mod: f64,
        pub scroll: Vec3,
        pub scroll_rotation: Vec3,
    }

    /// Overrides the clouds.
    ///
    /// # Arguments
    /// * `c` - the cloud settings.
    pub fn set_clouds(c: &Clouds) {
        global!("sm.render.setCloudSettings").call::<()>((
            c.coverage,
            c.height,
            c.radius,
            c.tallness_scale,
            c.directional_light_mod,
            c.scroll,
            c.scroll_rotation,
        ))
    }

    /// The game's default fog, for restoring part of it after an override.
    ///
    /// # Returns
    /// A table with the same fields as set_fog() takes.
    pub fn default_fog() -> Value {
        global!("sm.render.getDefaultFog").call(())
    }

    /// The game's default volumetric fog.
    ///
    /// # Returns
    /// A table with the same fields as set_volumetric_fog() takes.
    pub fn default_volumetric_fog() -> Value {
        global!("sm.render.getDefaultVolumetricFog").call(())
    }

    /// The game's default global illumination.
    ///
    /// # Returns
    /// A table with the same fields as set_gi() takes.
    pub fn default_gi() -> Value {
        global!("sm.render.getDefaultGI").call(())
    }

    /// The game's default horizon light.
    ///
    /// # Returns
    /// A table with the same fields as set_horizon_light() takes.
    pub fn default_horizon_light() -> Value {
        global!("sm.render.getDefaultHorizonLight").call(())
    }

    /// The game's default camera light.
    ///
    /// # Returns
    /// A table with the same fields as set_camera_light() takes.
    pub fn default_camera_light() -> Value {
        global!("sm.render.getDefaultCameraLight").call(())
    }

    /// The game's default reflection colors.
    ///
    /// # Returns
    /// A table with the settings per reflection quality level.
    pub fn default_reflection_color() -> Value {
        global!("sm.render.getDefaultReflectionColor").call(())
    }

    /// The game's default voxel terrain level-of-detail boost.
    ///
    /// # Returns
    /// The boost.
    pub fn default_voxel_lod_boost() -> f64 {
        global!("sm.render.getDefaultVoxelLODBoost").call(())
    }

    /// How far the player can see, from their graphics settings.
    ///
    /// # Returns
    /// The draw distance, in meters.
    pub fn draw_distance() -> f64 {
        global!("sm.render.getDrawDistance").call(())
    }

    /// Whether the camera is outdoors, as opposed to inside a cave or building.
    ///
    /// # Returns
    /// True when outdoors.
    pub fn is_outdoor() -> bool {
        global!("sm.render.isOutdoor").call(())
    }

    /// How far through the day-night lighting cycle it is.
    ///
    /// # Returns
    /// The fraction of the cycle, from 0 to 1.
    pub fn outdoor_lighting() -> f64 {
        global!("sm.render.getOutdoorLighting").call(())
    }

    /// Overrides the time of day for lighting only.
    ///
    /// # Arguments
    /// * `v` - the fraction of the day-night cycle, from 0 to 1.
    pub fn set_outdoor_lighting(v: f64) {
        global!("sm.render.setOutdoorLighting").call((v,))
    }

    /// Switches the cinematic render mode on or off, for cutscenes.
    ///
    /// # Arguments
    /// * `cinematic` - true while a cinematic is playing.
    pub fn set_cinematic(cinematic: bool) {
        global!("sm.render.setCinematic").call((cinematic,))
    }

    /// Restores the game's default fog.
    pub fn reset_fog() {
        global!("sm.render.resetFog").call(())
    }

    /// Overrides the volumetric fog, the drifting fog with visible depth.
    ///
    /// # Arguments
    /// * `min` - the fog's lowest density.
    /// * `max` - the fog's highest density.
    /// * `loop_speed` - how fast its pattern changes.
    /// * `scroll_speed` - how fast it drifts along each axis.
    /// * `scale` - the size of its pattern along each axis.
    /// * `intensity` - how strong it is overall.
    pub fn set_volumetric_fog(min: f64, max: f64, loop_speed: f64, scroll_speed: Vec3, scale: Vec3, intensity: f64) {
        global!("sm.render.setVolumetricFog").call((min, max, loop_speed, scroll_speed, scale, intensity))
    }

    /// Restores the game's default volumetric fog.
    pub fn reset_volumetric_fog() {
        global!("sm.render.resetVolumetricFog").call(())
    }

    /// Overrides the strength of global illumination, the light that bounces off surfaces.
    ///
    /// # Arguments
    /// * `weight` - how strong the bounced light is; higher is brighter.
    pub fn set_gi(weight: f64) {
        global!("sm.render.setGI").call((weight,))
    }

    /// Restores the game's default global illumination.
    pub fn reset_gi() {
        global!("sm.render.resetGI").call(())
    }

    /// Overrides the light from the sky near the horizon.
    ///
    /// # Arguments
    /// * `top` - the color above the horizon.
    /// * `horizon` - the color at the horizon.
    /// * `bottom` - the color below the horizon.
    /// * `direction` - the direction the light comes from.
    /// * `start_distance` - where the light starts to show, in meters.
    /// * `end_distance` - where it reaches full strength, in meters.
    /// * `falloff` - how quickly it fades between the two distances.
    pub fn set_horizon_light(top: Color, horizon: Color, bottom: Color, direction: Vec3, start_distance: f64, end_distance: f64, falloff: f64) {
        global!("sm.render.setHorizonLight").call((top, horizon, bottom, direction, start_distance, end_distance, falloff))
    }

    /// Restores the game's default horizon light.
    pub fn reset_horizon_light() {
        global!("sm.render.resetHorizonLight").call(())
    }

    /// Overrides the light that follows the camera.
    ///
    /// # Arguments
    /// * `l` - the light's settings.
    pub fn set_camera_light(l: &CameraLight) {
        global!("sm.render.setCameraLight").call((l.intensity, l.range, l.color, l.far_intensity, l.far_range, l.far_color))
    }

    /// Restores the game's default camera light.
    pub fn reset_camera_light() {
        global!("sm.render.resetCameraLight").call(())
    }

    /// Overrides the color grading with a lookup texture (LUT), optionally blending between two.
    ///
    /// # Arguments
    /// * `a` - the name of the first LUT.
    /// * `b` - the name of a second LUT to blend toward. Pass None to use only `a`.
    /// * `blend` - how far to blend from `a` to `b`, from 0 to 1. Pass None for 0.
    pub fn set_lut(a: &str, b: Option<String>, blend: Option<f64>) {
        global!("sm.render.setLUT").call((a, b, blend))
    }

    /// Restores the game's default color grading.
    pub fn reset_lut() {
        global!("sm.render.resetLUT").call(())
    }

    /// Overrides the color correction of reflections at one reflection quality setting.
    ///
    /// # Arguments
    /// * `level` - the quality setting: "Off", "Low", "Medium" or "High".
    /// * `min` - the darkest reflection color.
    /// * `max` - the brightest reflection color.
    /// * `mul` - how much reflection colors are multiplied.
    pub fn set_reflection_level_color(level: &str, min: f64, max: f64, mul: f64) {
        global!("sm.render.setReflectionLevelColor").call((level, min, max, mul))
    }

    /// Restores the game's default reflection colors at every quality setting.
    pub fn reset_all_reflection_color() {
        global!("sm.render.resetAllReflectionColor").call(())
    }

    /// Overrides how much detail distant voxel terrain keeps. Capped by the player's draw distance
    /// setting.
    ///
    /// # Arguments
    /// * `boost` - the level-of-detail boost.
    pub fn set_voxel_lod_boost(boost: f64) {
        global!("sm.render.setVoxelLODBoost").call((boost,))
    }

    /// Restores the game's default voxel terrain level-of-detail boost.
    pub fn reset_voxel_lod_boost() {
        global!("sm.render.resetVoxelLODBoost").call(())
    }
}

object!(
/// [client] A see-through ghost of a blueprint, shown in the world without being built. Create one
/// with visualization::create_blueprint() or visualization::create_builder_guide().
pub BlueprintVisualization = "BlueprintVisualization"
);
impl BlueprintVisualization {
    /// Moves the ghost.
    ///
    /// # Arguments
    /// * `p` - the new position, in world space.
    pub fn set_position(&self, p: Vec3) {
        self.method("setPosition", (p,))
    }

    /// Rotates the ghost.
    ///
    /// # Arguments
    /// * `q` - the new rotation.
    pub fn set_rotation(&self, q: Quat) {
        self.method("setRotation", (q,))
    }

    /// Scales the ghost.
    ///
    /// # Arguments
    /// * `s` - the scale along x, y and z; 1 is normal size.
    pub fn set_scale(&self, s: Vec3) {
        self.method("setScale", (s,))
    }

    /// Sets how the ghost is drawn.
    ///
    /// # Arguments
    /// * `color` - the style's name, such as "valid" or "invalid".
    pub fn set_visualization_color(&self, color: &str) {
        self.method("setVisualizationColor", (color,))
    }

    /// Rechecks a builder guide ghost against the creation. Call it when the creation changes.
    pub fn update_builder_guide(&self) {
        self.method("updateBuilderGuide", ())
    }

    /// Removes the ghost.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}
/// [client] The placement visualizations the game draws for the local player.
pub mod visualization {
    use super::*;

    /// Shows how to build a blueprint onto an existing creation, highlighting what's still missing.
    ///
    /// # Arguments
    /// * `path` - the blueprint file's path.
    /// * `shape` - the shape of the creation the blueprint is built on.
    /// * `ignore_block_uuid` - true to accept any block type where the blueprint has blocks.
    /// * `complete_effect` - an effect to play when the build is complete. Pass None for none.
    /// * `complete_effect_at_base` - an effect to play at the base when complete. Pass None for
    ///   none.
    ///
    /// # Returns
    /// The guide's ghost.
    pub fn create_builder_guide(
        path: &str,
        shape: &Shape,
        ignore_block_uuid: bool,
        complete_effect: Option<&str>,
        complete_effect_at_base: Option<&str>,
    ) -> BlueprintVisualization {
        global!("sm.visualization.createBuilderGuide")
            .call((path, shape, ignore_block_uuid, complete_effect, complete_effect_at_base))
    }

    /// The part or block the local player is about to place: whether the spot is allowed, which item it
    /// is, and where it would go.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct ShapePlacement {
        pub is_legal: bool,
        pub shape_uuid: Uuid,
        pub world_position: Vec3,
        pub world_rotation: Quat,
    }

    /// Reads the part or block the local player is about to place.
    ///
    /// # Returns
    /// The placement's details.
    pub fn shape_placement() -> ShapePlacement {
        let t: Value = global!("sm.visualization.getShapePlacementVisualization").call(());
        if t.is_nil() {
            return ShapePlacement::default();
        }
        ShapePlacement {
            is_legal: t.get("isLegal"),
            shape_uuid: t.get("shapeUuid"),
            world_position: t.get("worldPosition"),
            world_rotation: t.get("worldRotation"),
        }
    }

    /// Shows a ghost block on a lift, shape or joint.
    ///
    /// # Arguments
    /// * `position` - where to show it, relative to `on`.
    /// * `illegal` - true to draw it as not allowed.
    /// * `on` - the lift, shape or joint it's shown on.
    pub fn set_block_visualization_on(position: Vec3, illegal: bool, on: &impl IntoLua) {
        global!("sm.visualization.setBlockVisualization").call::<()>((position, illegal, on))
    }

    /// Shows a ghost of a blueprint file.
    ///
    /// # Arguments
    /// * `path` - the blueprint file's path.
    ///
    /// # Returns
    /// The ghost.
    pub fn create_blueprint(path: &str) -> BlueprintVisualization {
        global!("sm.visualization.createBlueprint").call((path,))
    }

    /// Shows a ghost of a blueprint given as a table.
    ///
    /// # Arguments
    /// * `blueprint` - the blueprint, in the game's blueprint table format.
    ///
    /// # Returns
    /// The ghost.
    pub fn create_blueprint_from(blueprint: &Value) -> BlueprintVisualization {
        global!("sm.visualization.createBlueprint").call((blueprint,))
    }

    /// Draws one of the builder guide's connection lines.
    ///
    /// # Arguments
    /// * `from` - where the line starts.
    /// * `to` - where the line ends.
    /// * `color` - the line's color. Pass None for the default color.
    pub fn draw_line(from: Vec3, to: Vec3, color: Option<Color>) {
        global!("sm.visualization.drawLine").call((from, to, color))
    }

    /// Shows a ghost block at a point in the world.
    ///
    /// # Arguments
    /// * `position` - where to show it.
    /// * `illegal` - true to draw it as not allowed (red).
    pub fn set_block_visualization(position: Vec3, illegal: bool) {
        global!("sm.visualization.setBlockVisualization").call((position, illegal))
    }

    /// Chooses which bodies the creation ghost shows, as when a player lifts a creation.
    ///
    /// # Arguments
    /// * `bodies` - the bodies to show.
    pub fn set_creation_bodies(bodies: &[Body]) {
        global!("sm.visualization.setCreationBodies").call((bodies,))
    }

    /// Shows or hides the creation ghost.
    ///
    /// # Arguments
    /// * `visible` - true to show it.
    pub fn set_creation_visible(visible: bool) {
        global!("sm.visualization.setCreationVisible").call((visible,))
    }

    /// Draws the creation ghost as allowed or not allowed to be placed.
    ///
    /// # Arguments
    /// * `valid` - true if it may be placed there.
    /// * `lift` - whether it's placed on a lift. Pass None for the default.
    pub fn set_creation_valid(valid: bool, lift: Option<bool>) {
        global!("sm.visualization.setCreationValid").call((valid, lift))
    }

    /// Lets the script position the creation ghost itself instead of the lift.
    ///
    /// # Arguments
    /// * `on` - true for free placement.
    pub fn set_creation_free_placement(on: bool) {
        global!("sm.visualization.setCreationFreePlacement").call((on,))
    }

    /// Moves the creation ghost while free placement is on.
    ///
    /// # Arguments
    /// * `p` - the new position.
    pub fn set_creation_free_placement_position(p: Vec3) {
        global!("sm.visualization.setCreationFreePlacementPosition").call((p,))
    }

    /// Rotates the creation ghost while free placement is on.
    ///
    /// # Arguments
    /// * `index` - the rotation step.
    pub fn set_creation_free_placement_rotation(index: i32) {
        global!("sm.visualization.setCreationFreePlacementRotation").call((index,))
    }

    /// Shows or hides the lift ghost.
    ///
    /// # Arguments
    /// * `visible` - true to show it.
    pub fn set_lift_visible(visible: bool) {
        global!("sm.visualization.setLiftVisible").call((visible,))
    }

    /// Draws the lift ghost as allowed or not allowed to be placed.
    ///
    /// # Arguments
    /// * `valid` - true if it may be placed there.
    pub fn set_lift_valid(valid: bool) {
        global!("sm.visualization.setLiftValid").call((valid,))
    }

    /// Moves the lift ghost.
    ///
    /// # Arguments
    /// * `p` - the new position.
    pub fn set_lift_position(p: Vec3) {
        global!("sm.visualization.setLiftPosition").call((p,))
    }

    /// Sets the height the lift ghost shows.
    ///
    /// # Arguments
    /// * `level` - the lift's level.
    pub fn set_lift_level(level: i32) {
        global!("sm.visualization.setLiftLevel").call((level,))
    }
}
pub mod particle {
    use super::*;

    /// [client] Spawns a particle effect.
    ///
    /// # Arguments
    /// * `name` - the particle effect's name.
    /// * `position` - where it appears.
    /// * `rotation` - how it's rotated.
    /// * `color` - its color. Pass None for the effect's own color.
    pub fn create(name: &str, position: Vec3, rotation: Quat, color: Option<Color>) {
        global!("sm.particle.createParticle").call((name, position, rotation, color))
    }
}

object!(
/// Keeps track of which of many spheres are near a moving point, for example to load and unload
/// things around the player cheaply. Each sphere has an id you choose.
pub CullSphereGroup = "CullSphereGroup"
);
impl CullSphereGroup {
    /// Adds a sphere. A second sphere with the same id is ignored.
    ///
    /// # Arguments
    /// * `id` - your id for the sphere.
    /// * `position` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    pub fn add_sphere(&self, id: i32, position: Vec3, radius: f64) {
        self.method("addSphere", (id, position, radius))
    }

    /// Removes a sphere.
    ///
    /// # Arguments
    /// * `id` - the sphere's id.
    pub fn remove_sphere(&self, id: i32) {
        self.method("removeSphere", (id,))
    }

    /// Lists the spheres that overlap a sphere.
    ///
    /// # Arguments
    /// * `position` - the sphere's center.
    /// * `radius` - the sphere's radius, in meters.
    ///
    /// # Returns
    /// The ids of the overlapping spheres.
    pub fn overlaps(&self, position: Vec3, radius: f64) -> Vec<i32> {
        self.method("getOverlaps", (position, radius))
    }

    /// Leaves every sphere the point is in, as if it moved far away.
    ///
    /// # Returns
    /// The ids of the spheres it left.
    pub fn leave(&self) -> Vec<i32> {
        self.method("leave", ())
    }
}
pub mod cull_sphere_groups {
    use super::*;

    /// Creates an empty cull sphere group.
    ///
    /// # Returns
    /// The group.
    pub fn create() -> CullSphereGroup {
        global!("sm.cullSphereGroup.newCullSphereGroup").call(())
    }
}

object!(
/// Checks a creation against a blueprint, stage by stage, to guide a player building it: how much
/// of each stage is done and what's wrong.
pub BuilderGuide = "BuilderGuide"
);
impl BuilderGuide {
    /// The guide's id.
    ///
    /// # Returns
    /// The id.
    pub fn id(&self) -> i32 {
        self.method("getId", ())
    }

    /// Which stage is being built.
    ///
    /// # Returns
    /// The stage's index, starting at 0.
    pub fn current_stage_index(&self) -> i32 {
        self.method("getCurrentStageIndex", ())
    }

    /// Whether every stage is built.
    ///
    /// # Returns
    /// True when the creation matches the blueprint.
    pub fn is_complete(&self) -> bool {
        self.method("isComplete", ())
    }

    /// Rechecks the creation against the blueprint. Call it whenever the creation changes.
    pub fn update(&self) {
        self.method("update", ())
    }

    /// Removes the guide.
    pub fn destroy(&self) {
        self.method("destroy", ())
    }
}

object!(
/// One widget of a JsonGui, found by name with JsonGui::widget(). Client only.
pub JsonWidget = "JsonWidget"
);
impl JsonWidget {
    /// Shows or hides the widget.
    ///
    /// # Arguments
    /// * `visible` - true to show it.
    pub fn set_visible(&self, visible: bool) {
        self.method("setVisible", (visible,))
    }

    /// Moves the widget without changing the GUI's JSON.
    ///
    /// # Arguments
    /// * `x` - the new x position, in 720p units.
    /// * `y` - the new y position, in 720p units.
    pub fn set_position(&self, x: i32, y: i32) {
        self.method("setPosition", (x, y))
    }

    /// Shows a 3D preview of an item in the widget.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    pub fn set_preview(&self, item: Uuid) {
        self.method("setPreview", (item,))
    }

    /// Shows a 3D preview of a blueprint in the widget.
    ///
    /// # Arguments
    /// * `blueprint_path` - the blueprint file's path.
    pub fn set_blueprint_preview(&self, blueprint_path: &str) {
        self.method("setPreview", (blueprint_path,))
    }

    /// Removes the widget's preview.
    pub fn clear_preview(&self) {
        self.method("setPreview", ())
    }

    /// Reads a text value stored on the widget.
    ///
    /// # Arguments
    /// * `key` - the value's name.
    ///
    /// # Returns
    /// The stored text.
    pub fn user_string(&self, key: &str) -> String {
        self.method("getUserString", (key,))
    }

    /// Stores a text value on the widget, for example to remember what it shows.
    ///
    /// # Arguments
    /// * `key` - the value's name.
    /// * `value` - the text to store.
    pub fn set_user_string(&self, key: &str, value: &str) {
        self.method("setUserString", (key, value))
    }

    /// An effect attached to the widget.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// The effect.
    pub fn effect(&self, name: &str) -> Effect {
        self.method("getEffect", (name,))
    }

    /// Starts an effect attached to the widget.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    pub fn start_effect(&self, name: &str) {
        self.method("startEffect", (name,))
    }

    /// Stops an effect attached to the widget.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    /// * `immediate` - true to cut it off at once instead of letting it fade out.
    pub fn stop_effect(&self, name: &str, immediate: bool) {
        self.method("stopEffect", (name, immediate))
    }

    /// Whether an attached effect is playing.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// True while it plays.
    pub fn is_effect_playing(&self, name: &str) -> bool {
        self.method("isEffectPlaying", (name,))
    }

    /// Whether an attached effect has finished.
    ///
    /// # Arguments
    /// * `name` - the effect's name.
    ///
    /// # Returns
    /// True once it's done.
    pub fn is_effect_done(&self, name: &str) -> bool {
        self.method("isEffectDone", (name,))
    }
}

object!(
/// A GUI built from a table that describes its widgets (see the game's JsonGui documentation),
/// instead of from a .layout file. Re-render it with a changed table to update it. Client only.
pub JsonGui = "JsonGui"
);
impl JsonGui {
    /// Builds or updates the GUI from a description table.
    ///
    /// # Arguments
    /// * `dom` - the table describing the widgets.
    /// * `force_properties` - true to apply every property again, even unchanged ones.
    pub fn render(&self, dom: &Value, force_properties: bool) {
        self.method("render", (dom, force_properties))
    }

    /// Finds a widget by name.
    ///
    /// # Arguments
    /// * `name` - the widget's name.
    ///
    /// # Returns
    /// The widget.
    pub fn widget(&self, name: &str) -> JsonWidget {
        self.method("getWidget", (name,))
    }

    /// Whether the GUI is open.
    ///
    /// # Returns
    /// True while it's open.
    pub fn is_active(&self) -> bool {
        self.method("isActive", ())
    }

    /// Whether the GUI is hidden.
    ///
    /// # Returns
    /// True while it's hidden.
    pub fn is_hidden(&self) -> bool {
        self.method("isHidden", ())
    }

    /// Hides or shows the GUI without closing it.
    ///
    /// # Arguments
    /// * `hidden` - true to hide it.
    pub fn set_hidden(&self, hidden: bool) {
        self.method("setHidden", (hidden,))
    }

    /// Closes the GUI.
    pub fn close(&self) {
        self.method("close", ())
    }

    /// Removes the function the GUI runs when it closes.
    pub fn clear_on_close_callback(&self) {
        self.method("clearOnCloseCallback", ())
    }
}
pub mod json_gui {
    use super::*;

    /// A screen size, in 720p units.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ViewSize {
        pub width: i32,
        pub height: i32,
    }

    /// [client] The size of the game window, in the 720p units JsonGui layouts use.
    ///
    /// # Returns
    /// The width and height.
    pub fn view_size() -> ViewSize {
        let r = global!("sm.jsonGui.getViewSize").call_all(());
        ViewSize {
            width: r.first().map_or(0, |v| v.to_number() as i32),
            height: r.get(1).map_or(0, |v| v.to_number() as i32),
        }
    }

    /// Creates a JsonGui.
    ///
    /// # Arguments
    /// * `settings` - how the GUI behaves: isHud, isInteractive, needsCursor, hidesHotbar,
    ///   backgroundAlpha and so on (see GuiOptions). Pass &Value::nil() for the defaults.
    ///
    /// # Returns
    /// The GUI.
    pub fn create(settings: &Value) -> JsonGui {
        global!("sm.jsonGui.createGui").call((settings,))
    }
}


/// [client] Visual-only physics debris.
pub mod debris {
    use super::*;

    /// Optional settings for a piece of debris. Leave a field None to use the game's default.
    /// - `velocity`, `angular_velocity`: how it moves and spins at the start.
    /// - `color`: its paint color.
    /// - `time_to_live`: seconds before it disappears.
    /// - `gravity`, `friction`, `linear_damping`, `angular_damping`: how it moves.
    /// - `time`: how far into its life it starts.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Options {
        pub velocity: Option<Vec3>,
        pub angular_velocity: Option<Vec3>,
        pub color: Option<Color>,
        pub time_to_live: Option<f64>,
        pub gravity: Option<f64>,
        pub friction: Option<f64>,
        pub linear_damping: Option<f64>,
        pub angular_damping: Option<f64>,
        pub time: Option<f64>,
    }

    /// Drops a piece of debris shaped like a shape.
    ///
    /// # Arguments
    /// * `uuid` - the uuid of the shape it looks like.
    /// * `position` - where it appears.
    /// * `rotation` - how it's rotated.
    /// * `o` - optional motion, color and lifetime settings.
    pub fn create(uuid: Uuid, position: Vec3, rotation: Quat, o: &Options) {
        global!("sm.debris.createDebris").call::<()>((
            uuid,
            position,
            rotation,
            o.velocity,
            o.angular_velocity,
            o.color,
            o.time_to_live,
            o.gravity,
            o.friction,
            o.linear_damping,
            o.angular_damping,
            o.time,
        ))
    }

    /// Settings for a black hole: how far and how strongly it pulls (`radius`, `force`), an optional
    /// second point that makes it a line (`position2`), how much pulled debris wanders, the radius at
    /// which debris disappears, how long the hole lasts, and a channel to limit which debris it
    /// affects.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct BlackHole {
        pub radius: Option<f64>,
        pub force: Option<f64>,

        /// Makes it a line segment from the position to here.
        pub position2: Option<Vec3>,
        pub wander_force: Option<f64>,
        pub dissolve_radius: Option<f64>,

        /// Makes it a line segment from the position to here.
        pub time_to_live: Option<f64>,

        /// Makes it a line segment from the position to here.
        pub channel: Option<i32>,
    }

    /// Pulls nearby debris toward a point, or toward a line if `position2` is set.
    ///
    /// # Arguments
    /// * `position` - where the black hole is.
    /// * `b` - its settings. Pass &BlackHole::default() for the defaults.
    pub fn create_black_hole(position: Vec3, b: &BlackHole) {
        global!("sm.debris.createBlackHole").call::<()>((
            position,
            b.radius,
            b.force,
            b.position2,
            b.wander_force,
            b.dissolve_radius,
            b.time_to_live,
            b.channel,
        ))
    }
}

/// Ids of the spheres that left and entered (CullSphereGroup::delta).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CullDelta {
    pub removed: Vec<i32>,
    pub added: Vec<i32>,
}
impl CullSphereGroup {
    /// Checks which spheres a point moved into and out of since the last call.
    ///
    /// # Arguments
    /// * `position` - where the point is now.
    /// * `inner_radius` - spheres closer than this count as entered.
    /// * `outer_radius` - spheres further than this count as left.
    ///
    /// # Returns
    /// The ids of the spheres that left and entered.
    pub fn delta(&self, position: Vec3, inner_radius: f64, outer_radius: f64) -> CullDelta {
        let r = self.value().method_all("getDelta", (position, inner_radius, outer_radius));
        CullDelta {
            removed: r.first().map(|v| v.to()).unwrap_or_default(),
            added: r.get(1).map(|v| v.to()).unwrap_or_default(),
        }
    }
}

/// What remains to be built in the current builder guide stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuideStage {
    pub blocks_left: i32,
    pub parts_left: i32,
    pub joints_left: i32,
    pub connections_left: i32,
}
/// Counts of mismatches against the builder guide's blueprint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuideErrors {
    pub blocks: i32,
    pub parts: i32,
    pub joints: i32,
    pub connections: i32,
    pub connections_reversed: i32,
}
impl BuilderGuide {
    /// Reads how much is left to build in the current stage.
    ///
    /// # Returns
    /// The remaining counts.
    pub fn stage_info(&self) -> GuideStage {
        let t: Value = self.method("getStageInfo", ());
        if t.is_nil() {
            return GuideStage::default();
        }
        GuideStage {
            blocks_left: t.number("blocksLeft") as i32,
            parts_left: t.number("partsLeft") as i32,
            joints_left: t.number("jointsLeft") as i32,
            connections_left: t.number("connectionsLeft") as i32,
        }
    }

    /// Reads how many places don't match the blueprint.
    ///
    /// # Returns
    /// The mismatch counts.
    pub fn error_info(&self) -> GuideErrors {
        let t: Value = self.method("getErrorInfo", ());
        if t.is_nil() {
            return GuideErrors::default();
        }
        GuideErrors {
            blocks: t.number("blocks") as i32,
            parts: t.number("parts") as i32,
            joints: t.number("joints") as i32,
            connections: t.number("connections") as i32,
            connections_reversed: t.number("connectionsReversed") as i32,
        }
    }
}

/// Builder guides.
pub mod builder_guides {
    use super::*;

    /// Creates a guide that checks a creation against a blueprint.
    ///
    /// # Arguments
    /// * `blueprint_path` - the blueprint file's path.
    /// * `root` - the shape the creation is built from.
    /// * `ignore_block_uuid` - true to accept any block type where the blueprint has blocks.
    /// * `record_errors` - true to count mismatches for error_info().
    /// * `allow_extra_blocks` - true to allow blocks the blueprint doesn't have.
    ///
    /// # Returns
    /// The guide.
    pub fn create(
        blueprint_path: &str,
        root: &Shape,
        ignore_block_uuid: bool,
        record_errors: bool,
        allow_extra_blocks: bool,
    ) -> BuilderGuide {
        global!("sm.builderGuide.createBuilderGuide")
            .call((blueprint_path, root, ignore_block_uuid, record_errors, allow_extra_blocks))
    }
}

/// A position in 720p units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuiPosition {
    pub left: f64,
    pub top: f64,
}
impl JsonGui {
    /// Where a widget is on screen.
    ///
    /// # Arguments
    /// * `name` - the widget's name.
    ///
    /// # Returns
    /// Its position, in 720p units.
    pub fn widget_absolute_position(&self, name: &str) -> GuiPosition {
        let r = self.value().method_all("getWidgetAbsolutePosition", (name,));
        GuiPosition { left: r.first().map_or(0.0, |v| v.to_number()), top: r.get(1).map_or(0.0, |v| v.to_number()) }
    }
}
