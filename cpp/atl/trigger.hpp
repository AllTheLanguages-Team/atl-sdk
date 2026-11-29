// Area triggers (sm.areaTrigger): volumes that report what enters, stays in and leaves them.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "callback.hpp"
#include "sm.hpp"

namespace atl::detail {

/// Bookkeeping for one trigger created by the mod: its owner script and bound callbacks.
struct TriggerRecord {
    Value trigger;
    atl_value owner = 0;
    Vector<int> callbacks;
};

/// Every tracked trigger; an AreaTrigger refers to its record by index.
inline Vector<TriggerRecord *> &triggerRecords() {
    static Vector<TriggerRecord *> records;
    return records;
}

/// Frees a record's callbacks and, if destroyTrigger, destroys the trigger itself.
inline void releaseTriggerRecord(int index, bool destroyTrigger) {
    auto &records = triggerRecords();
    if (index < 0 || static_cast<size_t>(index) >= records.size() || !records[index]) return;
    TriggerRecord *rec = records[index];
    records[index] = nullptr;
    for (int id : rec->callbacks) unbindCallback(id);
    if (destroyTrigger) {
        Value destroy = rec->trigger["destroy"];
        (void)destroy.tryCall(rec->trigger);
    }
    deferred().push([rec] { delete rec; });
}

/// Destroys the triggers a script created when that script goes away.
inline void releaseTriggersOwnedBy(atl_value self, bool destroying) {
    if (destroying) return;
    auto &records = triggerRecords();
    for (size_t i = 0; i < records.size(); i++)
        if (records[i] && records[i]->owner == self) releaseTriggerRecord(static_cast<int>(i), true);
}
/// Registers the cleanup above.
inline const bool triggerCleanupRegistered = registerCleanup(&releaseTriggersOwnedBy);

} // namespace atl::detail

namespace sm {

/// A trigger volume. Triggers created through sm::areaTrigger are destroyed with
/// the script that created them, along with their callbacks.
class AreaTrigger : public atl::Object {
public:
    /// A null trigger.
    AreaTrigger() = default;
    /// Wraps an existing Lua trigger.
    explicit AreaTrigger(atl::Value v) : atl::Object(atl::move(v)) {}

    /// The trigger's id.
    int id() const { return call<int>("getId"); }
    /// Position and rotation in the world.
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    Quat worldRotation() const { return call<Quat>("getWorldRotation"); }
    void setWorldPosition(Vec3 p) const { call("setWorldPosition", p); }
    void setWorldRotation(Quat q) const { call("setWorldRotation", q); }
    /// Size of the volume (box extents, or radius and length for spheres and cylinders).
    Vec3 size() const { return call<Vec3>("getSize"); }
    void setSize(Vec3 s) const { call("setSize", s); }
    /// The world-space bounding box.
    Aabb worldBounds() const { return {call<Vec3>("getWorldMin"), call<Vec3>("getWorldMax")}; }
    /// The world the trigger is in.
    World world() const { return call<World>("getWorld"); }
    /// The user data passed at creation.
    Value userData() const { return call<Value>("getUserData"); }
    /// The interactable the trigger is attached to, if any.
    Interactable hostInteractable() const { return call<Interactable>("getHostInteractable"); }
    /// Everything currently inside.
    Vector<Target> contents() const { return call<Vector<Target>>("getContents"); }
    /// Only the shapes, characters or harvestables inside.
    Vector<Shape> shapes() const { return call<Vector<Shape>>("getShapes"); }
    Vector<Character> characters() const { return call<Vector<Character>>("getCharacters"); }
    Vector<Harvestable> harvestables() const { return call<Vector<Harvestable>>("getHarvestables"); }
    /// Chooses which kinds of object the trigger detects.
    void setShapeDetection(bool on) const { call("setShapeDetection", on); }
    void setCharacterDetection(bool on) const { call("setCharacterDetection", on); }
    void setHarvestableDetection(bool on) const { call("setHarvestableDetection", on); }
    /// Whether contents() lists shapes individually.
    void setIncludeShapesInContent(bool on) const { call("setIncludeShapesInContent", on); }
    /// Destroys the trigger and frees its callbacks.
    void destroy() {
        if (record_ >= 0) atl::detail::releaseTriggerRecord(record_, true);
        else call("destroy");
        record_ = -1;
    }
    /// Called with the objects that entered, left, or stayed inside this tick.
    AreaTrigger &onEnter(atl::Function<void(Vector<Target>)> fn) { return bindContents("bindOnEnter", atl::move(fn)); }
    AreaTrigger &onExit(atl::Function<void(Vector<Target>)> fn) { return bindContents("bindOnExit", atl::move(fn)); }
    AreaTrigger &onStay(atl::Function<void(Vector<Target>)> fn) { return bindContents("bindOnStay", atl::move(fn)); }
    /// Called when a projectile hits the trigger.
    AreaTrigger &onProjectile(atl::Function<void(const ProjectileHit &)> fn) {
        return bind("bindOnProjectile", [fn](const Value &a) { fn(ProjectileHit::fromArgs(a, 2)); });
    }
    /// Called when a melee attack hits the trigger.
    AreaTrigger &onMelee(atl::Function<void(const MeleeHit &)> fn) {
        return bind("bindOnMelee", [fn](const Value &a) { fn(MeleeHit::fromArgs(a, 2)); });
    }
    /// Called when a character interacts with the trigger.
    AreaTrigger &onInteract(atl::Function<void(Character, bool)> fn) {
        return bind("bindOnInteract", [fn](const Value &a) { fn(a[2].as<Character>(), a[3].truthy()); });
    }
    /// Decides whether a character may interact with the trigger.
    AreaTrigger &canInteract(atl::Function<bool(Character)> fn) {
        return bind("bindCanInteract", [fn](const Value &a) { return fn(a[2].as<Character>()); });
    }
    /// Called when the trigger is destroyed.
    AreaTrigger &onDestroy(atl::Function<void()> fn) {
        return bind("bindOnDestroy", [fn](const Value &) { fn(); });
    }
    /// Called when the object the trigger is attached to is destroyed / unloaded (host only).
    AreaTrigger &onHostDestroy(atl::Function<void()> fn) {
        return bind("bindOnHostDestroy", [fn](const Value &) { fn(); });
    }
    AreaTrigger &onHostUnload(atl::Function<void()> fn) {
        return bind("bindOnHostUnload", [fn](const Value &) { fn(); });
    }
    /// [client] For erasable triggers: decides whether erasing is allowed, and is told when it happens.
    AreaTrigger &canErase(atl::Function<bool()> fn) {
        return bind("bindCanErase", [fn](const Value &) { return fn(); });
    }
    AreaTrigger &onErase(atl::Function<void()> fn) {
        return bind("bindOnErase", [fn](const Value &) { fn(); });
    }
    /// How long erasing takes, and whether erasing destroys the trigger.
    void setEraseTime(double seconds) const { call("setEraseTime", seconds); }
    void setDestroyOnErase(bool destroy) const { call("setDestroyOnErase", destroy); }

    /// Makes the trigger a liquid (sm.areaTrigger.liquidType).
    void setWaterType(int liquidType) const { call("setWaterType", liquidType); }
    /// True when touching voxel terrain.
    bool hasVoxelTerrainContact() const { return call<bool>("hasVoxelTerrainContact"); }
    /// Whether the trigger can destroy voxel terrain.
    void setVoxelDestructible(bool destructible) const { call("setVoxelDestructible", destructible); }

private:
    friend AreaTrigger trackTrigger(Value v);

    atl::detail::TriggerRecord &record() {
        if (record_ < 0) track();
        return *atl::detail::triggerRecords()[record_];
    }
    void track() {
        auto *rec = new atl::detail::TriggerRecord();
        rec->trigger = v_;
        rec->owner = atl::detail::currentSelf();
        auto &records = atl::detail::triggerRecords();
        records.push(rec);
        record_ = static_cast<int>(records.size() - 1);
    }

    template <class F> AreaTrigger &bind(StringView binder, F fn) {
        int id;
        String name = atl::detail::bindCallback(atl::move(fn), &id);
        record().callbacks.push(id);
        v_.method<void>(binder, name);
        return *this;
    }
    AreaTrigger &bindContents(StringView binder, atl::Function<void(Vector<Target>)> fn) {
        return bind(binder, [fn](const Value &a) { fn(a[2].as<Vector<Target>>()); });
    }

    int record_ = -1;
};

/// Wraps a Lua trigger so it's destroyed with the current script.
inline AreaTrigger trackTrigger(Value v) {
    AreaTrigger t(atl::move(v));
    t.track();
    return t;
}

namespace detail {
template <> inline constexpr const char *typeName<AreaTrigger> = "AreaTrigger";
}

namespace areaTrigger {

/// A trigger filter value by name (sm.areaTrigger.filter[name]).
inline int filter(StringView name) { return ATL_GLOBAL("sm.areaTrigger.filter")[name].as<int>(); }

/// Creation options shared by every trigger shape.
struct Options {
    Quat rotation;
    Optional<int> filter;
    Value userData;
    bool detectCharacters = true;
    bool detectShapes = true;
    bool detectHarvestables = true;
};

/// Applies the detection options to a new trigger and tracks it.
inline AreaTrigger created(Value v, const Options &o) {
    AreaTrigger t = trackTrigger(atl::move(v));
    t.setCharacterDetection(o.detectCharacters);
    t.setShapeDetection(o.detectShapes);
    t.setHarvestableDetection(o.detectHarvestables);
    return t;
}

/// A box, sphere or cylinder at a world position.
inline AreaTrigger createBox(Vec3 size, Vec3 position, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createBox").call(size, position, o.rotation, o.filter, o.userData), o);
}
inline AreaTrigger createSphere(double radius, Vec3 position, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createSphere").call(radius, position, o.rotation, o.filter, o.userData), o);
}
inline AreaTrigger createCylinder(double radius, double halfLength, Vec3 position, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createCylinder").call(radius, halfLength, position, o.rotation, o.filter, o.userData), o);
}
/// A box, sphere or cylinder attached to a shape, character, harvestable or other host, moving with it.
template <class Host> AreaTrigger attachedBox(const Host &host, Vec3 size, Vec3 offset = {}, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createAttachedBox").call(host, size, offset, o.rotation, o.filter, o.userData), o);
}
template <class Host> AreaTrigger attachedSphere(const Host &host, double radius, Vec3 offset = {}, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createAttachedSphere").call(host, radius, offset, o.rotation, o.filter, o.userData), o);
}
template <class Host>
AreaTrigger attachedCylinder(const Host &host, double radius, double halfLength, Vec3 offset = {}, const Options &o = {}) {
    return created(ATL_GLOBAL("sm.areaTrigger.createAttachedCylinder")
                            .call(host, radius, halfLength, offset, o.rotation, o.filter, o.userData), o);
}
/// A trigger shaped like a collision hull (`hull` is a mesh path); `proxyType` is sm.areaTrigger's proxy type.
inline AreaTrigger createHull(StringView hull, Vec3 position, const Options &o = {}, const World &world = {},
                              Optional<int> proxyType = atl::none) {
    return created(ATL_GLOBAL("sm.areaTrigger.createHull").call(hull, position, o.rotation, o.filter, o.userData, world, proxyType), o);
}
/// A hull trigger attached to a host, optionally to one of its bones.
template <class Host>
AreaTrigger attachedHull(const Host &host, StringView hull, Vec3 offset = {}, const Options &o = {},
                         Optional<int> proxyType = atl::none, StringView bone = {}) {
    Optional<StringView> boneArg;
    if (!bone.empty()) boneArg = bone;
    return created(ATL_GLOBAL("sm.areaTrigger.createAttachedHull")
                       .call(host, hull, offset, o.rotation, o.filter, o.userData, proxyType, boneArg), o);
}

} // namespace areaTrigger

/// The area trigger a raycast hit.
inline AreaTrigger physics::RaycastHit::areaTrigger() const { return raw.method<AreaTrigger>("getAreaTrigger"); }
} // namespace sm
