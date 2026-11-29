// Combat and AI: sm.projectile, sm.melee, sm.ai, sm.pathfinder and sm.pathNode.
// Copyright (c) 2026 The ATL Team.

use super::*;

/// Firing projectiles. Damage is dealt by the game when a projectile hits.
pub mod projectile {
    use super::*;

    /// Optional settings for a fired projectile. Leave a field None to use the game's default.
    ///
    /// - `fake_pos_third`, `fake_pos_first`: where the projectile appears to start in third and first
    ///   person, such as a gun's muzzle, while it really starts at `position`.
    /// - `delay`: ticks to wait before firing.
    /// - `acceleration`: extra acceleration along the flight direction.
    /// - `lifetime`: ticks before the projectile disappears if it hits nothing.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Options {
        pub fake_pos_third: Option<Vec3>,
        pub fake_pos_first: Option<Vec3>,
        pub delay: Option<i32>,
        pub acceleration: Option<f64>,
        pub lifetime: Option<i32>,
    }

    /// Fires a projectile on behalf of a player, unit or other object, which counts as the shooter.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the shooter: a Player, Unit, Character or other object.
    /// * `o` - optional settings such as delay and lifetime.
    pub fn attack(projectile: Uuid, damage: i32, position: Vec3, velocity: Vec3, source: &impl IntoLua, o: &Options) {
        global!("sm.projectile.projectileAttack").call::<()>((
            projectile,
            damage,
            position,
            velocity,
            source,
            o.fake_pos_third,
            o.fake_pos_first,
            o.delay,
            o.acceleration,
            o.lifetime,
        ))
    }

    /// [server] Fires a projectile that carries extra data to whatever it hits; the target's
    /// `server_on_projectile` receives it as ProjectileHit::customData.
    ///
    /// # Arguments
    /// * `custom_data` - any value to send along with the hit.
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the shooter: a Player, Unit, Character or other object.
    /// * `o` - optional settings such as delay and lifetime.
    pub fn custom_attack(
        custom_data: &Value,
        projectile: Uuid,
        damage: i32,
        position: Vec3,
        velocity: Vec3,
        source: &impl IntoLua,
        o: &Options,
    ) {
        global!("sm.projectile.customProjectileAttack").call::<()>((
            custom_data,
            projectile,
            damage,
            position,
            velocity,
            source,
            o.fake_pos_third,
            o.fake_pos_first,
            o.delay,
            o.acceleration,
            o.lifetime,
        ))
    }

    /// Fires a projectile from a shape, such as a turret part, which counts as the shooter.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the shape firing it.
    /// * `o` - optional settings; the fake start positions are ignored for shapes.
    pub fn shape_attack(projectile: Uuid, damage: i32, position: Vec3, velocity: Vec3, source: &Shape, o: &Options) {
        global!("sm.projectile.shapeProjectileAttack")
            .call::<()>((projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime))
    }

    /// [server] Fires a projectile from a shape that carries extra data to whatever it hits.
    ///
    /// # Arguments
    /// * `custom_data` - any value to send along with the hit.
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the shape firing it.
    /// * `o` - optional settings; the fake start positions are ignored for shapes.
    pub fn shape_custom_attack(
        custom_data: &Value,
        projectile: Uuid,
        damage: i32,
        position: Vec3,
        velocity: Vec3,
        source: &Shape,
        o: &Options,
    ) {
        global!("sm.projectile.shapeCustomProjectileAttack")
            .call::<()>((custom_data, projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime))
    }

    /// Fires a projectile from a harvestable, which counts as the shooter.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the harvestable firing it.
    /// * `o` - optional settings; the fake start positions are ignored for harvestables.
    pub fn harvestable_attack(
        projectile: Uuid,
        damage: i32,
        position: Vec3,
        velocity: Vec3,
        source: &Harvestable,
        o: &Options,
    ) {
        global!("sm.projectile.harvestableProjectileAttack")
            .call::<()>((projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime))
    }

    /// [server] Fires a projectile from a harvestable that carries extra data to whatever it hits.
    ///
    /// # Arguments
    /// * `custom_data` - any value to send along with the hit.
    /// * `projectile` - the projectile type's uuid.
    /// * `damage` - how much damage it deals on hit.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `source` - the harvestable firing it.
    /// * `o` - optional settings; the fake start positions are ignored for harvestables.
    pub fn harvestable_custom_attack(
        custom_data: &Value,
        projectile: Uuid,
        damage: i32,
        position: Vec3,
        velocity: Vec3,
        source: &Harvestable,
        o: &Options,
    ) {
        global!("sm.projectile.harvestableCustomProjectileAttack")
            .call::<()>((custom_data, projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime))
    }

    /// [client] Fires a projectile as the local player, for example from a held tool.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    /// * `position` - where it starts, in world space.
    /// * `velocity` - its starting direction and speed, in meters per second.
    /// * `o` - optional settings; only the fake start positions and delay are used.
    pub fn player_fire(projectile: Uuid, position: Vec3, velocity: Vec3, o: &Options) {
        global!("sm.projectile.playerFire")
            .call::<()>((projectile, position, velocity, o.fake_pos_third, o.fake_pos_first, o.delay))
    }

    /// Removes every projectile in flight that a shooter fired.
    ///
    /// # Arguments
    /// * `source` - the shooter whose projectiles to remove.
    /// * `delay` - ticks to wait before removing them. Pass None to remove them now.
    pub fn remove_with_source(source: &impl IntoLua, delay: Option<i32>) {
        global!("sm.projectile.removeProjectilesWithSource").call::<()>((source, delay))
    }

    /// The two launch velocities that hit a target at the same speed: a flat, direct shot (`low`) and a
    /// high, lobbed one (`high`).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Arc {
        pub low: Vec3,
        pub high: Vec3,
    }

    /// Works out how to aim a projectile so gravity carries it onto a target.
    ///
    /// # Arguments
    /// * `from` - where the projectile starts.
    /// * `target` - where it should land.
    /// * `velocity` - the projectile's launch speed, in meters per second.
    /// * `gravity` - the downward acceleration, in meters per second squared.
    ///
    /// # Returns
    /// The low and high launch velocities, or None if the target is out of reach at this speed.
    pub fn solve_ballistic_arc(from: Vec3, target: Vec3, velocity: f64, gravity: f64) -> Option<Arc> {
        let r = global!("sm.projectile.solveBallisticArc").call_all((from, target, velocity, gravity));
        if r.is_empty() || r[0].is_nil() {
            return None;
        }
        let low: Vec3 = r[0].to();
        Some(Arc { low, high: r.get(1).map_or(low, |v| v.to()) })
    }

    /// [server] Fires one or more projectiles from a shape at once, like a shotgun spread.
    ///
    /// # Arguments
    /// * `shape` - the shape firing them.
    /// * `projectile` - the projectile type's uuid.
    /// * `position` - where they start, relative to the shape.
    /// * `velocity` - their starting direction and speed, relative to the shape.
    /// * `delay` - ticks to wait before firing. Pass None to fire now.
    /// * `amount` - how many to fire. Pass None for one.
    pub fn shape_fire(shape: &Shape, projectile: Uuid, position: Vec3, velocity: Vec3, delay: Option<i32>, amount: Option<i32>) {
        global!("sm.projectile.shapeFire").call((shape, projectile, position, velocity, delay, amount))
    }

    /// Removes every projectile in flight that a character fired in one world.
    ///
    /// # Arguments
    /// * `source` - the character whose projectiles to remove.
    /// * `delay` - ticks to wait before removing them.
    /// * `world` - the world to remove them from.
    pub fn remove_with_source_in_world(source: &Character, delay: Option<i32>, world: &World) {
        global!("sm.projectile.removeProjectilesWithSource").call((source, delay, world))
    }

    /// The mass of a projectile type, which decides how hard it pushes what it hits.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    ///
    /// # Returns
    /// The mass, in kilograms.
    pub fn mass(projectile: Uuid) -> f64 {
        global!("sm.projectile.getProjectileMass").call((projectile,))
    }

    /// The size of a projectile type.
    ///
    /// # Arguments
    /// * `projectile` - the projectile type's uuid.
    ///
    /// # Returns
    /// The radius, in meters.
    pub fn radius(projectile: Uuid) -> f64 {
        global!("sm.projectile.getProjectileRadius").call((projectile,))
    }
}
/// Helpers for AI units.
pub mod ai {
    use super::*;

    /// Works out where a character should aim to hit a target, taking obstacles into account.
    ///
    /// # Arguments
    /// * `character` - the character that aims.
    /// * `target` - what to hit: a character, shape, harvestable or position.
    /// * `range` - the attack's reach, in meters.
    /// * `width` - the attack's width, in meters.
    /// * `attack` - the attack type. Pass None for the default.
    ///
    /// # Returns
    /// The position to aim at, or None if the target can't be hit.
    pub fn aim_position(
        character: &Character,
        target: &impl IntoLua,
        range: f64,
        width: f64,
        attack: Option<i32>,
    ) -> Option<Vec3> {
        let r = global!("sm.ai.getAimPosition").call_all((character, target, range, width, attack));
        if r.len() < 2 || !r[0].truthy() {
            return None;
        }
        Some(r[1].to())
    }

    /// Something in a unit's way that it could break through: where to attack, and what's there.
    #[derive(Clone, Debug, Default)]
    pub struct Breach {
        pub position: Vec3,
        pub object: Target,
    }

    /// Finds something the unit could break through to get to a position, such as a wall of blocks.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    /// * `position` - where it wants to go.
    /// * `range` - the furthest distance to check, in meters.
    /// * `attack_level` - how strong the unit's attacks are; tougher materials need a higher level.
    ///
    /// # Returns
    /// Where to attack and the object there, or None if nothing breakable is in the way.
    pub fn breachable_position(unit: &Unit, position: Vec3, range: f64, attack_level: i32) -> Option<Breach> {
        let r = global!("sm.ai.getBreachablePosition").call_all((unit, position, range, attack_level));
        if r.is_empty() || !r[0].truthy() {
            return None;
        }
        Some(Breach {
            position: r.get(1).map(|v| v.to()).unwrap_or_default(),
            object: r.get(2).map(|v| v.to()).unwrap_or_default(),
        })
    }

    /// Whether a unit can walk to a position.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    /// * `position` - where it wants to go.
    ///
    /// # Returns
    /// True if there is a path.
    pub fn is_reachable(unit: &Unit, position: Vec3) -> bool {
        global!("sm.ai.isReachable").call((unit, position))
    }

    /// Whether a unit can move to a position in a straight line, with nothing in the way.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    /// * `position` - where it wants to go.
    /// * `range` - the furthest distance to check, in meters.
    ///
    /// # Returns
    /// True if the straight path is clear.
    pub fn direct_path_available(unit: &Unit, position: Vec3, range: f64) -> bool {
        global!("sm.ai.directPathAvailable").call((unit, position, range))
    }

    /// The nearest player character the unit can see.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    ///
    /// # Returns
    /// The character, or an empty one if no player is visible.
    pub fn closest_visible_player_character(unit: &Unit) -> Character {
        global!("sm.ai.getClosestVisiblePlayerCharacter").call((unit,))
    }

    /// The nearest character of one type that the unit can see.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    /// * `character_type` - the character type's uuid.
    ///
    /// # Returns
    /// The character, or an empty one if none is visible.
    pub fn closest_visible_character_type(unit: &Unit, character_type: Uuid) -> Character {
        global!("sm.ai.getClosestVisibleCharacterType").call((unit, character_type))
    }

    /// The nearest visible character that isn't on the unit's team.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    /// * `team_color` - the unit's team color.
    ///
    /// # Returns
    /// The character, or an empty one if none is visible.
    pub fn closest_visible_team_opponent(unit: &Unit, team_color: Color) -> Character {
        global!("sm.ai.getClosestVisibleTeamOpponent").call((unit, team_color))
    }

    /// The nearest crop the unit can see, for units that eat or destroy farms.
    ///
    /// # Arguments
    /// * `unit` - the unit.
    ///
    /// # Returns
    /// The crop, or an empty one if none is visible.
    pub fn closest_visible_crop(unit: &Unit) -> Harvestable {
        global!("sm.ai.getClosestVisibleCrop").call((unit,))
    }

    /// The tree nearest to a position.
    ///
    /// # Arguments
    /// * `position` - the position to search from.
    /// * `world` - the world to search. Pass &World::default() for the current world.
    ///
    /// # Returns
    /// The tree, or an empty one if there is none.
    pub fn closest_tree(position: Vec3, world: &World) -> Harvestable {
        global!("sm.ai.getClosestTree").call((position, world))
    }

    /// A random point on a creation, for units that attack vehicles and buildings.
    ///
    /// # Arguments
    /// * `body` - any body of the creation.
    ///
    /// # Returns
    /// The point, in world space.
    pub fn random_creation_position(body: &Body) -> Vec3 {
        global!("sm.ai.getRandomCreationPosition").call((body,))
    }
}
/// Navigation-mesh pathfinding.
pub mod pathfinder {
    use super::*;

    /// How a unit can move, for pathfinding: whether it can walk and whether it can swim. Leave a field
    /// None to use the game's default.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Abilities {
        pub can_walk: Option<bool>,
        pub can_swim: Option<bool>,
    }

    /// How much a unit prefers to avoid each kind of ground when pathfinding: a higher cost makes a
    /// route through it less likely. Leave a field None to use the game's default.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Costs {
        pub ground: Option<f64>,
        pub water: Option<f64>,
        pub chemicals: Option<f64>,
        pub oil: Option<f64>,
        pub lava: Option<f64>,
    }
    fn abilities(a: Option<&Abilities>) -> Value {
        let Some(a) = a else { return Value::nil() };
        let t = Value::table();
        if let Some(v) = a.can_walk {
            t.set("canWalk", &v);
        }
        if let Some(v) = a.can_swim {
            t.set("canSwim", &v);
        }
        t
    }
    fn costs(c: Option<&Costs>) -> Value {
        let Some(c) = c else { return Value::nil() };
        let t = Value::table();
        for (k, v) in [("ground", c.ground), ("water", c.water), ("chemicals", c.chemicals), ("oil", c.oil), ("lava", c.lava)] {
            if let Some(v) = v {
                t.set(k, &v);
            }
        }
        t
    }

    /// [server] The nearest point a unit can stand on.
    ///
    /// # Arguments
    /// * `world` - the world to search; the navigation mesh is per world.
    /// * `point` - the point to start from.
    /// * `a` - how the unit moves. Pass None for the default.
    ///
    /// # Returns
    /// The nearest point on the navigation mesh.
    pub fn constrain_to_nav_mesh(world: &World, point: Vec3, a: Option<&Abilities>) -> Vec3 {
        global!("sm.pathfinder.constrainPointToNavMesh").call((world, point, abilities(a)))
    }

    /// [server] A random point a unit could reach, near a position, for wandering.
    ///
    /// # Arguments
    /// * `world` - the world to search; the navigation mesh is per world.
    /// * `point` - the center to search around.
    /// * `radius` - the furthest distance from `point`, in meters.
    /// * `a` - how the unit moves. Pass None for the default.
    ///
    /// # Returns
    /// The random point.
    pub fn random_point(world: &World, point: Vec3, radius: f64, a: Option<&Abilities>) -> Vec3 {
        global!("sm.pathfinder.getRandomPoint").call((world, point, radius, abilities(a)))
    }

    /// [server] Finds a route for a character to a destination.
    ///
    /// # Arguments
    /// * `character` - the character that will walk.
    /// * `destination` - where it should go.
    /// * `ground_position` - whether to snap the destination to the ground first. Pass None for the
    ///   default.
    /// * `a` - how the character moves. Pass None for the default.
    /// * `c` - how much it avoids each kind of ground. Pass None for the default.
    ///
    /// # Returns
    /// The path, in the game's path table format.
    pub fn path(
        character: &Character,
        destination: Vec3,
        ground_position: Option<bool>,
        a: Option<&Abilities>,
        c: Option<&Costs>,
    ) -> Value {
        global!("sm.pathfinder.getPath").call((character, destination, ground_position, abilities(a), costs(c)))
    }

    /// [server] Finds a route between two points as a list of path nodes.
    ///
    /// # Arguments
    /// * `world` - the world to search; the navigation mesh is per world.
    /// * `start` - where the route starts.
    /// * `destination` - where it ends.
    /// * `a` - how the unit moves. Pass None for the default.
    /// * `c` - how much it avoids each kind of ground. Pass None for the default.
    ///
    /// # Returns
    /// The path nodes along the route, in order.
    pub fn world_path(world: &World, start: Vec3, destination: Vec3, a: Option<&Abilities>, c: Option<&Costs>) -> Vec<PathNode> {
        global!("sm.pathfinder.getWorldPath").call((world, start, destination, abilities(a), costs(c)))
    }

    /// The result of traversable_raycast(): whether the way is clear, and how far along it the unit
    /// could get, as a fraction from 0 to 1.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Traversal {
        pub clear: bool,
        pub fraction: f64,
    }

    /// [server] Checks whether a unit could move in a straight line between two points.
    ///
    /// # Arguments
    /// * `world` - the world to check in; the navigation mesh is per world.
    /// * `start` - where the movement starts.
    /// * `destination` - where it ends.
    /// * `a` - how the unit moves. Pass None for the default.
    ///
    /// # Returns
    /// Whether the way is clear, and how far along it the unit gets.
    pub fn traversable_raycast(world: &World, start: Vec3, destination: Vec3, a: Option<&Abilities>) -> Traversal {
        let r = global!("sm.pathfinder.traversableRaycast").call_all((world, start, destination, abilities(a)));
        Traversal { clear: r.first().is_some_and(|v| v.truthy()), fraction: r.get(1).map_or(0.0, |v| v.to_number()) }
    }

    /// [server] The path nodes within a distance range of a position, nearest first.
    ///
    /// # Arguments
    /// * `position` - the position to measure from.
    /// * `min_distance` - the nearest distance to include, in meters.
    /// * `max_distance` - the furthest distance to include, in meters.
    ///
    /// # Returns
    /// The path nodes, nearest first.
    pub fn sorted_nodes(position: Vec3, min_distance: f64, max_distance: f64) -> Vec<PathNode> {
        global!("sm.pathfinder.getSortedNodes").call((position, min_distance, max_distance))
    }
}
/// Placed path nodes.
pub mod path_nodes {
    use super::*;

    /// [server] Places a path node.
    ///
    /// # Arguments
    /// * `position` - where to place it.
    /// * `radius` - how close a unit must get to count as reaching it, in meters.
    /// * `temporary` - true to drop the node when the world unloads instead of saving it.
    ///
    /// # Returns
    /// The new node.
    pub fn create(position: Vec3, radius: f64, temporary: bool) -> PathNode {
        global!("sm.pathNode.createPathNode").call((position, radius, temporary))
    }
}


/// Melee attacks.
pub mod melee {
    use super::*;

    /// Performs a melee attack that hits along a line in front of the attacker.
    ///
    /// # Arguments
    /// * `melee` - the melee type's uuid, from the game's melee definitions.
    /// * `damage` - how much damage it deals.
    /// * `origin` - where the attack starts, such as the attacker's eyes.
    /// * `direction_range` - the attack's direction, scaled to its reach in meters.
    /// * `source` - the attacker: a Player, Unit, Character or other object. It isn't hit by its own attack.
    /// * `delay` - ticks to wait before the attack lands. Pass None to hit now.
    /// * `power` - how hard it pushes what it hits. Pass None for the default.
    /// * `ignore` - characters the attack passes through, such as the attacker itself.
    pub fn attack(
        melee: Uuid,
        damage: i32,
        origin: Vec3,
        direction_range: Vec3,
        source: &impl IntoLua,
        delay: Option<i32>,
        power: Option<f64>,
        ignore: &[Character],
    ) {
        let ignore = if ignore.is_empty() { None } else { Some(ignore) };
        global!("sm.melee.meleeAttack").call::<()>((melee, damage, origin, direction_range, source, delay, power, ignore))
    }

    /// Checks what a unit's melee attack would hit, without attacking.
    ///
    /// # Arguments
    /// * `melee` - the melee type's uuid.
    /// * `origin` - where the attack would start.
    /// * `direction_range` - the attack's direction, scaled to its reach in meters.
    /// * `source` - the unit that would attack.
    ///
    /// # Returns
    /// Everything the attack would hit.
    pub fn attack_hits(melee: Uuid, origin: Vec3, direction_range: Vec3, source: &Unit) -> Vec<physics::RaycastHit> {
        let results: Value = global!("sm.melee.getMeleeAttackHits").call((melee, origin, direction_range, source));
        if !results.is(crate::Type::Table) {
            return Vec::new();
        }
        (1..=results.length())
            .filter_map(|i| physics::to_hit(&[Value::from(&true), results.field(i)]))
            .collect()
    }
}
