// sm.item: static information about item and shape uuids.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm::item {

/// What kind of item a uuid is.
inline bool isBlock(const Uuid &u) { return ATL_GLOBAL("sm.item.isBlock").call<bool>(u); }
inline bool isPart(const Uuid &u) { return ATL_GLOBAL("sm.item.isPart").call<bool>(u); }
inline bool isTool(const Uuid &u) { return ATL_GLOBAL("sm.item.isTool").call<bool>(u); }
inline bool isJoint(const Uuid &u) { return ATL_GLOBAL("sm.item.isJoint").call<bool>(u); }
inline bool isHarvestablePart(const Uuid &u) { return ATL_GLOBAL("sm.item.isHarvestablePart").call<bool>(u); }
/// True if the item can burn.
inline bool isFlammable(const Uuid &u) { return ATL_GLOBAL("sm.item.isFlammable").call<bool>(u); }

/// The item's display name and description.
inline String title(const Uuid &u) { return ATL_GLOBAL("sm.shape.getShapeTitle").call<String>(u); }
inline String description(const Uuid &u) { return ATL_GLOBAL("sm.shape.getShapeDescription").call<String>(u); }
/// How many fit in one inventory slot.
inline int stackSize(const Uuid &u) { return ATL_GLOBAL("sm.item.getStackSize").call<int>(u); }
/// The item's quality level.
inline int qualityLevel(const Uuid &u) { return ATL_GLOBAL("sm.item.getQualityLevel").call<int>(u); }
/// The physics material name and id.
inline String material(const Uuid &u) { return ATL_GLOBAL("sm.item.getMaterial").call<String>(u); }
inline int materialId(const Uuid &u) { return ATL_GLOBAL("sm.item.getMaterialId").call<int>(u); }

/// Size in blocks (the part's bounding box).
inline Vec3 size(const Uuid &u) { return ATL_GLOBAL("sm.item.getShapeSize").call<Vec3>(u); }
/// Offset of the part's origin within its bounding box.
inline Vec3 offset(const Uuid &u) { return ATL_GLOBAL("sm.item.getShapeOffset").call<Vec3>(u); }
/// The color the item has when first placed.
inline Color defaultColor(const Uuid &u) { return ATL_GLOBAL("sm.item.getShapeDefaultColor").call<Color>(u); }
/// The rotation for one of the part's rotation-set indices.
inline Quat rotation(const Uuid &u, int rotationIndex = 0) {
    return ATL_GLOBAL("sm.item.getShapeRotation").call<Quat>(u, rotationIndex);
}

/// The 1 to 10 ratings shown in the inventory.
struct Ratings {
    int density = 0, durability = 0, friction = 0, buoyancy = 0;
};
/// Reads all four ratings of an item.
inline Ratings ratings(const Uuid &u) {
    return {ATL_GLOBAL("sm.item.getDensityRating").call<int>(u), ATL_GLOBAL("sm.item.getDurabilityRating").call<int>(u),
            ATL_GLOBAL("sm.item.getFrictionRating").call<int>(u), ATL_GLOBAL("sm.item.getBuoyancyRating").call<int>(u)};
}

/// Raw definition tables; nil when the item has no such feature.
inline Value featureData(const Uuid &u) { return ATL_GLOBAL("sm.item.getFeatureData").call(u); }
inline Value edible(const Uuid &u) { return ATL_GLOBAL("sm.item.getEdible").call(u); }
inline Value plantable(const Uuid &u) { return ATL_GLOBAL("sm.item.getPlantable").call(u); }

/// Every interactable item of a type, e.g. "chest", "engine", "seat".
inline Vector<Uuid> interactablesOfType(StringView type) {
    return ATL_GLOBAL("sm.item.getInteractablesUuidsOfType").call<Vector<Uuid>>(type);
}
/// Every item that can be planted.
inline Vector<Uuid> plantables() { return ATL_GLOBAL("sm.item.getPlantableUuids").call<Vector<Uuid>>(); }
/// True for an item made of several shapes.
inline bool isMultiShape(const Uuid &u) { return ATL_GLOBAL("sm.item.isMultiShape").call<bool>(u); }

/// The character a "character shape" item places.
struct CharacterShape {
    Uuid characterUuid;
    double placementSphereRadius = 0;
};
/// Reads an item's character shape; empty if it has none.
inline CharacterShape characterShape(const Uuid &u) {
    Value t = ATL_GLOBAL("sm.item.getCharacterShape").call(u);
    if (t.isNil()) return {};
    return {t.get<Uuid>("characterUuid"), t.number("placementSphereRadius")};
}

/// [client] Starts / stops tracking placement and use of an item (`type` is sm.item's tracking type).
inline void addTracked(const Uuid &u, int type) { ATL_GLOBAL("sm.item.addTrackedItem").call<void>(u, type); }
inline void removeTracked(const Uuid &u, int type) { ATL_GLOBAL("sm.item.removeTrackedItem").call<void>(u, type); }

} // namespace sm::item
