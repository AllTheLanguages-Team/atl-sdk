// sm.debugDraw: draws shapes in the world for debugging (dev mode only).
// Copyright (c) 2026 The ATL Team.

use super::*;

pub mod debug_draw {
    use super::*;

    /// Removes the shape drawn under a name, whatever kind of shape it is.
    ///
    /// # Arguments
    /// * `name` - the shape's name.
    pub fn remove(name: &str) {
        for f in [
            "sm.debugDraw.removeArrow",
            "sm.debugDraw.removeSphere",
            "sm.debugDraw.removeBox",
            "sm.debugDraw.removeText",
            "sm.debugDraw.removeTransform",
        ] {
            let _ = Value::global(f).try_call((name,));
        }
    }

    /// Draws an arrow that stays until it's removed.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `from` - where the arrow starts, in world space.
    /// * `to` - where the arrow points, in world space.
    /// * `color` - the arrow's color. Pass None for the default color.
    pub fn arrow(name: &str, from: Vec3, to: Vec3, color: Option<Color>) {
        global!("sm.debugDraw.addArrow").call((name, from, to, color))
    }

    /// Draws a sphere that stays until it's removed.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `center` - the sphere's center, in world space.
    /// * `radius` - the sphere's radius, in meters.
    /// * `color` - the sphere's color. Pass None for the default color.
    pub fn sphere(name: &str, center: Vec3, radius: f64, color: Option<Color>) {
        global!("sm.debugDraw.addSphere").call((name, center, radius, color))
    }

    /// Draws a box aligned to the world axes that stays until it's removed.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `min` - the box's minimum corner, in world space.
    /// * `max` - the box's maximum corner, in world space.
    /// * `color` - the box's color. Pass None for the default color.
    pub fn aabb(name: &str, min: Vec3, max: Vec3, color: Option<Color>) {
        global!("sm.debugDraw.addAabb").call((name, min, max, color))
    }

    /// Draws a rotated box that stays until it's removed.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `min` - the box's minimum corner, relative to `position`.
    /// * `max` - the box's maximum corner, relative to `position`.
    /// * `position` - where the box is placed in the world.
    /// * `rotation` - how the box is rotated.
    /// * `color` - the box's color. Pass None for the default color.
    pub fn box_(name: &str, min: Vec3, max: Vec3, position: Vec3, rotation: Quat, color: Option<Color>) {
        global!("sm.debugDraw.addBox").call((name, min, max, position, rotation, color))
    }

    /// Draws text floating in the world that stays until it's removed.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `text` - the text to show.
    /// * `position` - where the text is placed, in world space.
    /// * `color` - the text's color. Pass None for the default color.
    /// * `scale` - how big the text is; 1 is the default size.
    pub fn text(name: &str, text: &str, position: Vec3, color: Option<Color>, scale: f64) {
        global!("sm.debugDraw.addText").call((name, text, position, false, scale, color))
    }

    /// Draws the x, y and z axes of a position and rotation, to see which way something points.
    ///
    /// # Arguments
    /// * `name` - the shape's name; drawing under the same name again replaces it.
    /// * `origin` - where the axes start, in world space.
    /// * `rotation` - the rotation the axes show.
    /// * `scale` - the length of the axes; 1 is the default length.
    pub fn transform(name: &str, origin: Vec3, rotation: Quat, scale: f64) {
        global!("sm.debugDraw.addTransform").call((name, origin, rotation, scale))
    }

    /// Removes every named shape, or the shapes under one name.
    ///
    /// # Arguments
    /// * `name` - the name to remove. Pass None to remove everything.
    pub fn clear(name: Option<String>) {
        global!("sm.debugDraw.clear").call((name,))
    }

    /// Draws an arrow that disappears after a while.
    ///
    /// # Arguments
    /// * `from` - where the arrow starts, in world space.
    /// * `to` - where the arrow points, in world space.
    /// * `color` - the arrow's color. Pass None for the default color.
    /// * `seconds` - how long the arrow stays.
    pub fn flash_arrow(from: Vec3, to: Vec3, color: Option<Color>, seconds: f64) {
        global!("sm.debugDraw.flashArrow").call((from, to, color, seconds))
    }

    /// Draws a sphere that disappears after a while.
    ///
    /// # Arguments
    /// * `center` - the sphere's center, in world space.
    /// * `radius` - the sphere's radius, in meters.
    /// * `color` - the sphere's color. Pass None for the default color.
    /// * `seconds` - how long the sphere stays.
    pub fn flash_sphere(center: Vec3, radius: f64, color: Option<Color>, seconds: f64) {
        global!("sm.debugDraw.flashSphere").call((center, radius, color, seconds))
    }

    /// Draws a box aligned to the world axes that disappears after a while.
    ///
    /// # Arguments
    /// * `min` - the box's minimum corner, in world space.
    /// * `max` - the box's maximum corner, in world space.
    /// * `color` - the box's color. Pass None for the default color.
    /// * `seconds` - how long the box stays.
    pub fn flash_aabb(min: Vec3, max: Vec3, color: Option<Color>, seconds: f64) {
        global!("sm.debugDraw.flashAabb").call((min, max, color, seconds))
    }

    /// Draws a rotated box that disappears after a while.
    ///
    /// # Arguments
    /// * `min` - the box's minimum corner, relative to `position`.
    /// * `max` - the box's maximum corner, relative to `position`.
    /// * `position` - where the box is placed in the world.
    /// * `rotation` - how the box is rotated.
    /// * `color` - the box's color. Pass None for the default color.
    /// * `seconds` - how long the box stays.
    pub fn flash_box(min: Vec3, max: Vec3, position: Vec3, rotation: Quat, color: Option<Color>, seconds: f64) {
        global!("sm.debugDraw.flashBox").call((min, max, position, rotation, color, seconds))
    }

    /// Draws text floating in the world that disappears after a while.
    ///
    /// # Arguments
    /// * `text` - the text to show.
    /// * `position` - where the text is placed, in world space.
    /// * `color` - the text's color. Pass None for the default color.
    /// * `scale` - how big the text is; 1 is the default size.
    /// * `seconds` - how long the text stays.
    pub fn flash_text(text: &str, position: Vec3, color: Option<Color>, scale: f64, seconds: f64) {
        global!("sm.debugDraw.flashText").call((text, position, false, scale, color, seconds))
    }
    /// The top-down (map) view: drawn for one frame, or flashed for `seconds`.
    pub mod top_down {
        use super::*;

        /// Draws an arrow on the map for one frame.
        ///
        /// # Arguments
        /// * `from` - where the arrow starts.
        /// * `to` - where the arrow points.
        /// * `color` - the arrow's color. Pass None for the default color.
        pub fn arrow(from: Vec3, to: Vec3, color: Option<Color>) {
            global!("sm.debugDraw.drawArrowTopDown").call((from, to, color))
        }

        /// Draws a rotated box on the map for one frame.
        ///
        /// # Arguments
        /// * `min` - the box's minimum corner, relative to `position`.
        /// * `max` - the box's maximum corner, relative to `position`.
        /// * `position` - where the box is placed.
        /// * `rotation` - how the box is rotated.
        /// * `color` - the box's color. Pass None for the default color.
        pub fn box_(min: Vec3, max: Vec3, position: Vec3, rotation: Quat, color: Option<Color>) {
            global!("sm.debugDraw.drawBoxTopDown").call((min, max, position, rotation, color))
        }

        /// Draws a circle on the map for one frame.
        ///
        /// # Arguments
        /// * `center` - the circle's center.
        /// * `radius` - the circle's radius, in meters.
        /// * `color` - the circle's color. Pass None for the default color.
        pub fn circle(center: Vec3, radius: f64, color: Option<Color>) {
            global!("sm.debugDraw.drawCircleTopDown").call((center, radius, color))
        }

        /// Draws a rectangle aligned to the map's axes for one frame.
        ///
        /// # Arguments
        /// * `min` - the rectangle's minimum corner.
        /// * `max` - the rectangle's maximum corner.
        /// * `color` - the rectangle's color. Pass None for the default color.
        pub fn rect(min: Vec3, max: Vec3, color: Option<Color>) {
            global!("sm.debugDraw.drawRectTopDown").call((min, max, color))
        }

        /// Draws a sphere on the map for one frame, seen from above as a circle.
        ///
        /// # Arguments
        /// * `center` - the sphere's center.
        /// * `radius` - the sphere's radius, in meters.
        /// * `color` - the sphere's color. Pass None for the default color.
        pub fn sphere(center: Vec3, radius: f64, color: Option<Color>) {
            global!("sm.debugDraw.drawSphereTopDown").call((center, radius, color))
        }

        /// Draws an arrow on the map that disappears after a while.
        ///
        /// # Arguments
        /// * `from` - where the arrow starts.
        /// * `to` - where the arrow points.
        /// * `color` - the arrow's color. Pass None for the default color.
        /// * `seconds` - how long the arrow stays.
        pub fn flash_arrow(from: Vec3, to: Vec3, color: Option<Color>, seconds: f64) {
            global!("sm.debugDraw.flashArrowTopDown").call((from, to, color, seconds))
        }

        /// Draws a rotated box on the map that disappears after a while.
        ///
        /// # Arguments
        /// * `min` - the box's minimum corner, relative to `position`.
        /// * `max` - the box's maximum corner, relative to `position`.
        /// * `position` - where the box is placed.
        /// * `rotation` - how the box is rotated.
        /// * `color` - the box's color. Pass None for the default color.
        /// * `seconds` - how long the box stays.
        pub fn flash_box(min: Vec3, max: Vec3, position: Vec3, rotation: Quat, color: Option<Color>, seconds: f64) {
            global!("sm.debugDraw.flashBoxTopDown").call((min, max, position, rotation, color, seconds))
        }

        /// Draws a circle on the map that disappears after a while.
        ///
        /// # Arguments
        /// * `center` - the circle's center.
        /// * `radius` - the circle's radius, in meters.
        /// * `color` - the circle's color. Pass None for the default color.
        /// * `seconds` - how long the circle stays.
        pub fn flash_circle(center: Vec3, radius: f64, color: Option<Color>, seconds: f64) {
            global!("sm.debugDraw.flashCircleTopDown").call((center, radius, color, seconds))
        }

        /// Draws a rectangle aligned to the map's axes that disappears after a while.
        ///
        /// # Arguments
        /// * `min` - the rectangle's minimum corner.
        /// * `max` - the rectangle's maximum corner.
        /// * `color` - the rectangle's color. Pass None for the default color.
        /// * `seconds` - how long the rectangle stays.
        pub fn flash_rect(min: Vec3, max: Vec3, color: Option<Color>, seconds: f64) {
            global!("sm.debugDraw.flashRectTopDown").call((min, max, color, seconds))
        }

        /// Draws a sphere on the map that disappears after a while.
        ///
        /// # Arguments
        /// * `center` - the sphere's center.
        /// * `radius` - the sphere's radius, in meters.
        /// * `color` - the sphere's color. Pass None for the default color.
        /// * `seconds` - how long the sphere stays.
        pub fn flash_sphere(center: Vec3, radius: f64, color: Option<Color>, seconds: f64) {
            global!("sm.debugDraw.flashSphereTopDown").call((center, radius, color, seconds))
        }
    }
}

