// Terrain generation: sm.terrainData, sm.terrainTile, sm.terrainGeneration,
// sm.voxelTerrainCell, sm.terrainHarvestable and sm.tunnelGenerator, mostly for
// terrain scripts (sm::TerrainScript in script.hpp).
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm {

/// The world's saved terrain data.
namespace terrainData {
/// True if terrain data was saved.
inline bool exists() { return ATL_GLOBAL("sm.terrainData.exists").call<bool>(); }
/// The saved terrain data.
inline Value load() { return ATL_GLOBAL("sm.terrainData.load").call(); }
/// Saves the data and shares it from the server with clients.
template <class T> void save(const T &data) { ATL_GLOBAL("sm.terrainData.save").call<void>(data); }
} // namespace terrainData

/// Reading tile files (.tile). `tile` is a tile uuid from tileUuid(path); cellOffsetX/Y pick the cell in the tile.
namespace terrainTile {
/// The uuid of a tile file.
inline Uuid tileUuid(StringView path) { return ATL_GLOBAL("sm.terrainTile.getTileUuid").call<Uuid>(path); }
/// The number of cells along one side of a tile.
inline int size(StringView path) { return ATL_GLOBAL("sm.terrainTile.getSize").call<int>(path); }
/// The id of the tile's creator.
inline String creatorId(StringView path) { return ATL_GLOBAL("sm.terrainTile.getCreatorId").call<String>(path); }

/// Terrain height at a vertex of a tile cell.
inline double heightAt(const Uuid &tile, int cellOffsetX, int cellOffsetY, int lod, int x, int y) {
    return ATL_GLOBAL("sm.terrainTile.getHeightAt").call<double>(tile, cellOffsetX, cellOffsetY, lod, x, y);
}
/// Terrain color at a vertex of a tile cell.
inline TerrainColor colorAt(const Uuid &tile, int cellOffsetX, int cellOffsetY, int lod, int x, int y) {
    auto r = ATL_GLOBAL("sm.terrainTile.getColorAt").callAll(tile, cellOffsetX, cellOffsetY, lod, x, y);
    auto at = [&](size_t i) { return i < r.size() ? r[i].toNumber() : 0; };
    return {at(0), at(1), at(2)};
}
/// The 8 terrain material weights at a vertex of a tile cell.
inline MaterialWeights materialAt(const Uuid &tile, int cellOffsetX, int cellOffsetY, int lod, int x, int y) {
    auto r = ATL_GLOBAL("sm.terrainTile.getMaterialAt").callAll(tile, cellOffsetX, cellOffsetY, lod, x, y);
    MaterialWeights m;
    for (size_t i = 0; i < 8 && i < r.size(); i++) m.weights[i] = r[i].toNumber();
    return m;
}
/// The clutter index at a point of a tile cell.
inline int clutterIdxAt(const Uuid &tile, int cellOffsetX, int cellOffsetY, int x, int y) {
    return ATL_GLOBAL("sm.terrainTile.getClutterIdxAt").call<int>(tile, cellOffsetX, cellOffsetY, x, y);
}

/// A cell's contents, as the tables the matching TerrainScript::Get...ForCell returns.
inline Value assetsForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY, int sizeLevel) {
    return ATL_GLOBAL("sm.terrainTile.getAssetsForCell").call(tile, cellOffsetX, cellOffsetY, sizeLevel);
}
inline Value harvestablesForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY, int sizeLevel) {
    return ATL_GLOBAL("sm.terrainTile.getHarvestablesForCell").call(tile, cellOffsetX, cellOffsetY, sizeLevel);
}
inline Value kinematicsForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY, int sizeLevel) {
    return ATL_GLOBAL("sm.terrainTile.getKinematicsForCell").call(tile, cellOffsetX, cellOffsetY, sizeLevel);
}
inline Value creationsForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY) {
    return ATL_GLOBAL("sm.terrainTile.getCreationsForCell").call(tile, cellOffsetX, cellOffsetY);
}
inline Value nodesForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY) {
    return ATL_GLOBAL("sm.terrainTile.getNodesForCell").call(tile, cellOffsetX, cellOffsetY);
}
inline Value decalsForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY) {
    return ATL_GLOBAL("sm.terrainTile.getDecalsForCell").call(tile, cellOffsetX, cellOffsetY);
}
inline Value prefabsForCell(const Uuid &tile, int cellOffsetX, int cellOffsetY) {
    return ATL_GLOBAL("sm.terrainTile.getPrefabsForCell").call(tile, cellOffsetX, cellOffsetY);
}

/// Everything in a prefab file.
struct PrefabContent {
    Value creations, prefabs, nodes, assets, decals, harvestables, kinematics;
};
/// Loads a prefab file. `loadFlags` is the PrepareCell mask.
inline PrefabContent contentFromPrefab(StringView path, Optional<int> loadFlags = atl::none) {
    auto r = ATL_GLOBAL("sm.terrainTile.getContentFromPrefab").callAll(path, loadFlags);
    auto at = [&](size_t i) { return i < r.size() ? r[i] : Value(); };
    return {at(0), at(1), at(2), at(3), at(4), at(5), at(6)};
}
} // namespace terrainTile

/// Data a terrain script keeps between runs and shares with game scripts.
namespace terrainGeneration {
/// Reads stored data.
template <class K> Value loadGameStorage(const K &key) {
    return ATL_GLOBAL("sm.terrainGeneration.loadGameStorage").call(key);
}
/// Stores data and saves it.
template <class K, class T> void saveGameStorage(const K &key, const T &data) {
    ATL_GLOBAL("sm.terrainGeneration.saveGameStorage").call<void>(key, data);
}
/// Stores data, saves it and sends it to clients.
template <class K, class T> void saveAndSyncGameStorage(const K &key, const T &data) {
    ATL_GLOBAL("sm.terrainGeneration.saveAndSyncGameStorage").call<void>(key, data);
}
/// Stores data without saving it, optionally sending it to clients.
template <class K, class T> void setGameStorageNoSave(const K &key, const T &data) {
    ATL_GLOBAL("sm.terrainGeneration.setGameStorageNoSave").call<void>(key, data);
}
template <class K, class T> void setAndSyncGameStorageNoSave(const K &key, const T &data) {
    ATL_GLOBAL("sm.terrainGeneration.setAndSyncGameStorageNoSave").call<void>(key, data);
}
/// Temporary (unsaved) data.
template <class K> Value tempData(const K &key) { return ATL_GLOBAL("sm.terrainGeneration.getTempData").call(key); }
/// Sets temporary (unsaved) data.
template <class K, class T> void setTempData(const K &key, const T &data) {
    ATL_GLOBAL("sm.terrainGeneration.setTempData").call<void>(key, data);
}
} // namespace terrainGeneration

/// Writing the voxel grid of the cell being generated.
namespace voxelTerrainCell {
/// Copies a tile cell's voxels (or a box of chunks of them) into the grid. `rotationStep` is 0..3.
inline void copyTileCellVoxels(const Uuid &tile, int cellOffsetX, int cellOffsetY, int rotationStep,
                               Optional<Vec3> srcPos = atl::none, Optional<Vec3> dstPos = atl::none,
                               Optional<Vec3> srcSize = atl::none) {
    ATL_GLOBAL("sm.voxelTerrainCell.copyTileCellVoxels")
        .call<void>(tile, cellOffsetX, cellOffsetY, rotationStep, srcPos, dstPos, srcSize);
}
/// Like copyTileCellVoxels, but only copies empty voxels / filled voxels / empty voxels matching voxelFilter.
inline void copyTileCellVoxelsOnlyAir(const Uuid &tile, int cellOffsetX, int cellOffsetY, int rotationStep, Vec3 srcPos,
                                      Vec3 dstPos, Vec3 srcSize) {
    ATL_GLOBAL("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAir")
        .call<void>(tile, cellOffsetX, cellOffsetY, rotationStep, srcPos, dstPos, srcSize);
}
inline void copyTileCellVoxelsOnlyFilled(const Uuid &tile, int cellOffsetX, int cellOffsetY, int rotationStep,
                                         Vec3 srcPos, Vec3 dstPos, Vec3 srcSize) {
    ATL_GLOBAL("sm.voxelTerrainCell.copyTileCellVoxelsOnlyFilled")
        .call<void>(tile, cellOffsetX, cellOffsetY, rotationStep, srcPos, dstPos, srcSize);
}
inline void copyTileCellVoxelsOnlyAirAndMasked(const Uuid &tile, int cellOffsetX, int cellOffsetY, int rotationStep,
                                               Vec3 srcPos, Vec3 dstPos, Vec3 srcSize, int voxelFilter) {
    ATL_GLOBAL("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAirAndMasked")
        .call<void>(tile, cellOffsetX, cellOffsetY, rotationStep, srcPos, dstPos, srcSize, voxelFilter);
}
/// Writes all of a tile cell's voxels into the grid.
inline void writeTileCellVoxels(const Uuid &tile, int cellOffsetX, int cellOffsetY, int rotationStep) {
    ATL_GLOBAL("sm.voxelTerrainCell.writeTileCellVoxels").call<void>(tile, cellOffsetX, cellOffsetY, rotationStep);
}

/// Roughens a convex hull's surface with simplex noise.
struct Noise {
    Optional<double> frequency, intensity;
};
/// Sets the density, material, or both of the voxels inside a convex hull.
inline void setDensityConvexHull(const Vector<Vec3> &vertices, double margin, double density,
                                 Optional<int> voxelFilter = atl::none, const Noise &n = {}) {
    ATL_GLOBAL("sm.voxelTerrainCell.setDensityConvexHull")
        .call<void>(vertices, margin, density, voxelFilter, n.frequency, n.intensity);
}
inline void setMaterialConvexHull(const Vector<Vec3> &vertices, double margin, int material,
                                  Optional<int> voxelFilter = atl::none, const Noise &n = {}) {
    ATL_GLOBAL("sm.voxelTerrainCell.setMaterialConvexHull")
        .call<void>(vertices, margin, material, voxelFilter, n.frequency, n.intensity);
}
inline void setMaterialAndDensityConvexHull(const Vector<Vec3> &vertices, double margin, int material, double density,
                                            Optional<int> voxelFilter = atl::none, const Noise &n = {}) {
    ATL_GLOBAL("sm.voxelTerrainCell.setMaterialAndDensityConvexHull")
        .call<void>(vertices, margin, material, density, voxelFilter, n.frequency, n.intensity);
}
/// Fills voxels inside a convex hull whose density is below `densityThreshold`.
inline void fillEmptyConvexHull(const Vector<Vec3> &vertices, double margin, double densityThreshold, int material,
                                double density, const Noise &n = {}) {
    ATL_GLOBAL("sm.voxelTerrainCell.fillEmptyConvexHull")
        .call<void>(vertices, margin, densityThreshold, material, density, n.frequency, n.intensity);
}
} // namespace voxelTerrainCell

namespace terrainHarvestable {
/// The Harvestable::initialHash() a kinematic placed like this will have.
inline double initialHash(const Uuid &uuid, const World &world, Vec3 position, Quat rotation) {
    return ATL_GLOBAL("sm.terrainHarvestable.calculateInitialHash").call<double>(uuid, world, position, rotation);
}
} // namespace terrainHarvestable

namespace tunnelGenerator {
/// Paths tunnels through the box min..max (see the game's docs for the table formats).
inline Value generate(int seed, Vec3 min, Vec3 max, const Value &pathingSettings, const Value &tunnelRequests,
                      const Value &blockers, double gridSize) {
    return ATL_GLOBAL("sm.tunnelGenerator.generate")
        .call(seed, min, max, pathingSettings, tunnelRequests, blockers, gridSize);
}
} // namespace tunnelGenerator

} // namespace sm
