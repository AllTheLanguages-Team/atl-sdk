// Combat and AI: sm.projectile, sm.melee, sm.ai, sm.pathfinder and sm.pathNode.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm {

/// Firing projectiles. Damage is dealt by the game when a projectile hits.
namespace projectile {
/// Optional projectile settings. fakePos* set where the projectile appears to start
/// in third / first person; delay and lifetime are in ticks.
struct Options {
    Optional<Vec3> fakePosThird;
    Optional<Vec3> fakePosFirst;
    Optional<int> delay;
    Optional<double> acceleration;
    Optional<int> lifetime;
};

/// Fires a projectile from `source` (a player, unit or other object).
template <class Source>
void attack(const Uuid &projectile, int damage, Vec3 position, Vec3 velocity, const Source &source, const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.projectileAttack")
        .call<void>(projectile, damage, position, velocity, source, o.fakePosThird, o.fakePosFirst, o.delay,
                    o.acceleration, o.lifetime);
}
/// [server] Fires a projectile carrying `customData` to whatever it hits.
template <class Source>
void customAttack(const Value &customData, const Uuid &projectile, int damage, Vec3 position, Vec3 velocity,
                  const Source &source, const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.customProjectileAttack")
        .call<void>(customData, projectile, damage, position, velocity, source, o.fakePosThird, o.fakePosFirst, o.delay,
                    o.acceleration, o.lifetime);
}
/// Fires a projectile from a shape.
inline void shapeAttack(const Uuid &projectile, int damage, Vec3 position, Vec3 velocity, const Shape &source,
                        const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.shapeProjectileAttack")
        .call<void>(projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime);
}
/// [server] Fires a projectile carrying `customData` from a shape.
inline void shapeCustomAttack(const Value &customData, const Uuid &projectile, int damage, Vec3 position, Vec3 velocity,
                              const Shape &source, const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.shapeCustomProjectileAttack")
        .call<void>(customData, projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime);
}
/// Fires a projectile from a harvestable.
inline void harvestableAttack(const Uuid &projectile, int damage, Vec3 position, Vec3 velocity, const Harvestable &source,
                              const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.harvestableProjectileAttack")
        .call<void>(projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime);
}
/// [server] Fires a projectile carrying `customData` from a harvestable.
inline void harvestableCustomAttack(const Value &customData, const Uuid &projectile, int damage, Vec3 position,
                                    Vec3 velocity, const Harvestable &source, const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.harvestableCustomProjectileAttack")
        .call<void>(customData, projectile, damage, position, velocity, source, o.delay, o.acceleration, o.lifetime);
}
/// [client] Fires a projectile from the local player.
inline void playerFire(const Uuid &projectile, Vec3 position, Vec3 velocity, const Options &o = {}) {
    ATL_GLOBAL("sm.projectile.playerFire")
        .call<void>(projectile, position, velocity, o.fakePosThird, o.fakePosFirst, o.delay);
}
/// [server] Fires a projectile from a shape, optionally `amount` at once.
inline void shapeFire(const Shape &shape, const Uuid &projectile, Vec3 position, Vec3 velocity,
                      Optional<int> delay = atl::none, Optional<int> amount = atl::none) {
    ATL_GLOBAL("sm.projectile.shapeFire").call<void>(shape, projectile, position, velocity, delay, amount);
}
/// Removes projectiles fired by `source`, optionally after a delay.
template <class Source> void removeWithSource(const Source &source, Optional<int> delay = atl::none) {
    ATL_GLOBAL("sm.projectile.removeProjectilesWithSource").call<void>(source, delay);
}
/// Removes projectiles fired by a character in a given world.
inline void removeWithSource(const Character &source, Optional<int> delay, const World &world) {
    ATL_GLOBAL("sm.projectile.removeProjectilesWithSource").call<void>(source, delay, world);
}

/// A projectile type's mass and radius.
inline double mass(const Uuid &projectile) { return ATL_GLOBAL("sm.projectile.getProjectileMass").call<double>(projectile); }
inline double radius(const Uuid &projectile) {
    return ATL_GLOBAL("sm.projectile.getProjectileRadius").call<double>(projectile);
}
/// The two launch velocities that hit a target: a low and a high arc.
struct Arc {
    Vec3 low, high;
};
/// Solves the launch velocities that hit `target` from `from` at a given speed; none if out of reach.
inline Optional<Arc> solveBallisticArc(Vec3 from, Vec3 target, double velocity, double gravity) {
    auto r = ATL_GLOBAL("sm.projectile.solveBallisticArc").callAll(from, target, velocity, gravity);
    if (r.empty() || r[0].isNil()) return atl::none;
    return Arc{r[0].as<Vec3>(), r.size() > 1 ? r[1].as<Vec3>() : r[0].as<Vec3>()};
}
} // namespace projectile

/// Melee attacks.
namespace melee {
/// Performs a melee attack from `origin` in `directionRange` (direction scaled by reach).
/// `ignore` lists characters the attack passes through.
template <class Source>
void attack(const Uuid &melee, int damage, Vec3 origin, Vec3 directionRange, const Source &source,
            Optional<int> delay = atl::none, Optional<double> power = atl::none,
            const Vector<Character> &ignore = {}) {
    Optional<Vector<Character>> ignoreArg;
    if (!ignore.empty()) ignoreArg = ignore;
    ATL_GLOBAL("sm.melee.meleeAttack").call<void>(melee, damage, origin, directionRange, source, delay, power, ignoreArg);
}
/// What a unit's melee attack would hit, without attacking.
inline Vector<physics::RaycastHit> attackHits(const Uuid &melee, Vec3 origin, Vec3 directionRange, const Unit &source) {
    Value results = ATL_GLOBAL("sm.melee.getMeleeAttackHits").call(melee, origin, directionRange, source);
    Vector<physics::RaycastHit> out;
    if (!results.is(atl::Type::Table)) return out;
    for (int i = 1, n = results.length(); i <= n; i++) {
        Vector<Value> r;
        r.push(Value::from(true));
        r.push(results[i]);
        if (auto hit = physics::toHit(r)) out.push(*hit);
    }
    return out;
}
} // namespace melee

/// Helpers for AI units.
namespace ai {
/// True if the unit can walk to `position`.
inline bool isReachable(const Unit &unit, Vec3 position) { return ATL_GLOBAL("sm.ai.isReachable").call<bool>(unit, position); }
/// True if there is a straight unobstructed path within `range`.
inline bool directPathAvailable(const Unit &unit, Vec3 position, double range) {
    return ATL_GLOBAL("sm.ai.directPathAvailable").call<bool>(unit, position, range);
}
/// Where the character should aim to hit `target`, or none if it can't.
template <class T>
Optional<Vec3> aimPosition(const Character &character, const T &target, double range, double width,
                           Optional<int> attack = atl::none) {
    Vector<Value> r = ATL_GLOBAL("sm.ai.getAimPosition").callAll(character, target, range, width, attack);
    if (r.size() < 2 || !r[0].truthy()) return atl::none;
    return r[1].as<Vec3>();
}
/// A blocking object the unit could break through, and where.
struct Breach {
    Vec3 position;
    Target object;
};
/// Something the unit could break through on the way to `position`.
inline Optional<Breach> breachablePosition(const Unit &unit, Vec3 position, double range, int attackLevel) {
    auto r = ATL_GLOBAL("sm.ai.getBreachablePosition").callAll(unit, position, range, attackLevel);
    if (r.empty() || !r[0].truthy()) return atl::none;
    return Breach{r.size() > 1 ? r[1].as<Vec3>() : Vec3{}, r.size() > 2 ? r[2].as<Target>() : Target()};
}
/// The nearest player character the unit can see.
inline Character closestVisiblePlayerCharacter(const Unit &unit) {
    return ATL_GLOBAL("sm.ai.getClosestVisiblePlayerCharacter").call<Character>(unit);
}
/// The nearest visible character of a given type.
inline Character closestVisibleCharacterType(const Unit &unit, const Uuid &characterType) {
    return ATL_GLOBAL("sm.ai.getClosestVisibleCharacterType").call<Character>(unit, characterType);
}
/// The nearest visible character not on the given team.
inline Character closestVisibleTeamOpponent(const Unit &unit, Color teamColor) {
    return ATL_GLOBAL("sm.ai.getClosestVisibleTeamOpponent").call<Character>(unit, teamColor);
}
/// The nearest visible crop.
inline Harvestable closestVisibleCrop(const Unit &unit) {
    return ATL_GLOBAL("sm.ai.getClosestVisibleCrop").call<Harvestable>(unit);
}
/// The nearest tree to a position.
inline Harvestable closestTree(Vec3 position, const World &world = {}) {
    return ATL_GLOBAL("sm.ai.getClosestTree").call<Harvestable>(position, world);
}
/// A random point on a creation's body.
inline Vec3 randomCreationPosition(const Body &body) {
    return ATL_GLOBAL("sm.ai.getRandomCreationPosition").call<Vec3>(body);
}
} // namespace ai

/// Navigation-mesh pathfinding.
namespace pathfinder {
/// Movement abilities; unset fields keep the game's defaults.
struct Abilities {
    Optional<bool> canWalk;
    Optional<bool> canSwim;
};
/// Per-terrain movement costs; unset fields keep the game's defaults.
struct Costs {
    Optional<double> ground, water, chemicals, oil, lava;
};

namespace detail {
/// Converts abilities and costs to the tables the game expects (nil when unset).
inline Value abilities(const Optional<Abilities> &a) {
    if (!a) return {};
    Value t = Value::table();
    if (a->canWalk) t.set("canWalk", *a->canWalk);
    if (a->canSwim) t.set("canSwim", *a->canSwim);
    return t;
}
inline Value costs(const Optional<Costs> &c) {
    if (!c) return {};
    Value t = Value::table();
    if (c->ground) t.set("ground", *c->ground);
    if (c->water) t.set("water", *c->water);
    if (c->chemicals) t.set("chemicals", *c->chemicals);
    if (c->oil) t.set("oil", *c->oil);
    if (c->lava) t.set("lava", *c->lava);
    return t;
}
} // namespace detail

/// [server] The nearest point to `point` on the navigation mesh.
inline Vec3 constrainToNavMesh(const World &world, Vec3 point, const Optional<Abilities> &a = atl::none) {
    return ATL_GLOBAL("sm.pathfinder.constrainPointToNavMesh").call<Vec3>(world, point, detail::abilities(a));
}
/// [server] A random reachable point within `radius` of `point`.
inline Vec3 randomPoint(const World &world, Vec3 point, double radius, const Optional<Abilities> &a = atl::none) {
    return ATL_GLOBAL("sm.pathfinder.getRandomPoint").call<Vec3>(world, point, radius, detail::abilities(a));
}
/// [server] A path for a character to `destination`, as the game's path table.
inline Value path(const Character &character, Vec3 destination, Optional<bool> groundPosition = atl::none,
                  const Optional<Abilities> &a = atl::none, const Optional<Costs> &c = atl::none) {
    return ATL_GLOBAL("sm.pathfinder.getPath")
        .call(character, destination, groundPosition, detail::abilities(a), detail::costs(c));
}
/// [server] The nodes of a path between two points in a world.
inline Vector<PathNode> worldPath(const World &world, Vec3 start, Vec3 destination,
                                  const Optional<Abilities> &a = atl::none, const Optional<Costs> &c = atl::none) {
    return ATL_GLOBAL("sm.pathfinder.getWorldPath")
        .call<Vector<PathNode>>(world, start, destination, detail::abilities(a), detail::costs(c));
}
/// [server] Path nodes around `position` between the two distances, nearest first.
inline Vector<PathNode> sortedNodes(Vec3 position, double minDistance, double maxDistance) {
    return ATL_GLOBAL("sm.pathfinder.getSortedNodes").call<Vector<PathNode>>(position, minDistance, maxDistance);
}
/// Result of traversableRaycast: whether the way is clear, and how far it got (0..1).
struct Traversal {
    bool clear = false;
    double fraction = 0;
};
/// [server] Checks whether a unit can move in a straight line from `start` to `destination`.
inline Traversal traversableRaycast(const World &world, Vec3 start, Vec3 destination,
                                    const Optional<Abilities> &a = atl::none) {
    auto r = ATL_GLOBAL("sm.pathfinder.traversableRaycast").callAll(world, start, destination, detail::abilities(a));
    return {r.size() > 0 && r[0].truthy(), r.size() > 1 ? r[1].toNumber() : 0};
}
} // namespace pathfinder

/// Placed path nodes.
namespace pathNodes {
/// [server] Creates a path node; a temporary one isn't saved.
inline PathNode create(Vec3 position, double radius, bool temporary = false) {
    return ATL_GLOBAL("sm.pathNode.createPathNode").call<PathNode>(position, radius, temporary);
}
} // namespace pathNodes

} // namespace sm
