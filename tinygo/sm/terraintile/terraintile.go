// Reading tile files (.tile) (sm.terrainTile). `tile` is a tile uuid from TileUuid(path);
// cellOffsetX/Y pick the cell in the tile.
// Copyright (c) 2026 The ATL Team.

package terraintile

import (
	"atl"
	"atl/sm"
)

// Looks up the uuid of a tile file, which the other functions use to refer to the tile.
//
// Parameters:
//   - path: the tile's path, for example "$CONTENT_DATA/Terrain/Tiles/start.tile".
//
// Returns: the tile's uuid.
func TileUuid(path string) sm.Uuid {
	return atl.CallAs[sm.Uuid](atl.Cached("sm.terrainTile.getTileUuid"), path)
}

// The size of a tile, as the number of cells along one side. A tile is always square.
//
// Parameters:
//   - path: the tile's path.
//
// Returns: the number of cells per side.
func Size(path string) int { return atl.CallAs[int](atl.Cached("sm.terrainTile.getSize"), path) }

// The Steam id of the player who made a tile.
//
// Parameters:
//   - path: the tile's path.
//
// Returns: the creator's id, as a string.
func CreatorID(path string) string {
	return atl.CallAs[string](atl.Cached("sm.terrainTile.getCreatorId"), path)
}

// The terrain height at one vertex of a tile cell.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - lod: the level of detail, 0 (full detail) to 5.
//   - x: the vertex's x position inside the cell.
//   - y: the vertex's y position inside the cell.
//
// Returns: the height in meters.
func HeightAt(tile sm.Uuid, cellOffsetX, cellOffsetY, lod, x, y int) float64 {
	return atl.CallAs[float64](atl.Cached("sm.terrainTile.getHeightAt"), tile, cellOffsetX, cellOffsetY, lod, x, y)
}

// The terrain color at one vertex of a tile cell.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - lod: the level of detail, 0 (full detail) to 5.
//   - x: the vertex's x position inside the cell.
//   - y: the vertex's y position inside the cell.
//
// Returns: the color's red, green and blue values, from 0 to 1.
func ColorAt(tile sm.Uuid, cellOffsetX, cellOffsetY, lod, x, y int) sm.TerrainColor {
	r := atl.Cached("sm.terrainTile.getColorAt").CallAll(tile, cellOffsetX, cellOffsetY, lod, x, y)
	return sm.TerrainColor{R: sm.At[float64](r, 0), G: sm.At[float64](r, 1), B: sm.At[float64](r, 2)}
}

// How much of each of the 8 ground materials is painted at one vertex of a tile cell.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - lod: the level of detail, 0 (full detail) to 5.
//   - x: the vertex's x position inside the cell.
//   - y: the vertex's y position inside the cell.
//
// Returns: the 8 material weights, in the order of the world's material set.
func MaterialAt(tile sm.Uuid, cellOffsetX, cellOffsetY, lod, x, y int) sm.MaterialWeights {
	r := atl.Cached("sm.terrainTile.getMaterialAt").CallAll(tile, cellOffsetX, cellOffsetY, lod, x, y)
	var m sm.MaterialWeights
	for i := 0; i < 8 && i < len(r); i++ {
		m.Weights[i] = r[i].ToNumber()
	}
	return m
}

// Which clutter (grass, small plants) grows at one point of a tile cell.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - x: the point's x position inside the cell.
//   - y: the point's y position inside the cell.
//
// Returns: the clutter index, or -1 for none.
func ClutterIdxAt(tile sm.Uuid, cellOffsetX, cellOffsetY, x, y int) int {
	return atl.CallAs[int](atl.Cached("sm.terrainTile.getClutterIdxAt"), tile, cellOffsetX, cellOffsetY, x, y)
}

// The assets (rocks, buildings and other static meshes) placed in one tile cell.
//
// The result is in the format a terrain script's `GetAssetsForCell` returns, so a script can pass
// it straight through.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - sizeLevel: which size class of assets to return, as the engine asks for them.
//
// Returns: a list of asset tables.
func AssetsForCell(tile sm.Uuid, cellOffsetX, cellOffsetY, sizeLevel int) atl.Value {
	return atl.Cached("sm.terrainTile.getAssetsForCell").Call(tile, cellOffsetX, cellOffsetY, sizeLevel)
}

// The harvestables (trees, stones, plants) placed in one tile cell, in the format of
// `GetHarvestablesForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - sizeLevel: which size class of harvestables to return, 0 to 3.
//
// Returns: a list of harvestable tables.
func HarvestablesForCell(tile sm.Uuid, cellOffsetX, cellOffsetY, sizeLevel int) atl.Value {
	return atl.Cached("sm.terrainTile.getHarvestablesForCell").Call(tile, cellOffsetX, cellOffsetY, sizeLevel)
}

// The kinematics (moving scenery) placed in one tile cell, in the format of
// `GetKinematicsForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - sizeLevel: which size class of kinematics to return, 0 to 3.
//
// Returns: a list of kinematic tables.
func KinematicsForCell(tile sm.Uuid, cellOffsetX, cellOffsetY, sizeLevel int) atl.Value {
	return atl.Cached("sm.terrainTile.getKinematicsForCell").Call(tile, cellOffsetX, cellOffsetY, sizeLevel)
}

// The creations (blueprints) placed in one tile cell, in the format of `GetCreationsForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//
// Returns: a list of creation tables.
func CreationsForCell(tile sm.Uuid, cellOffsetX, cellOffsetY int) atl.Value {
	return atl.Cached("sm.terrainTile.getCreationsForCell").Call(tile, cellOffsetX, cellOffsetY)
}

// The nodes (named points used by scripts, such as spawn points) placed in one tile cell, in the
// format of `GetNodesForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//
// Returns: a list of node tables.
func NodesForCell(tile sm.Uuid, cellOffsetX, cellOffsetY int) atl.Value {
	return atl.Cached("sm.terrainTile.getNodesForCell").Call(tile, cellOffsetX, cellOffsetY)
}

// The decals (painted ground details) placed in one tile cell, in the format of
// `GetDecalsForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//
// Returns: a list of decal tables.
func DecalsForCell(tile sm.Uuid, cellOffsetX, cellOffsetY int) atl.Value {
	return atl.Cached("sm.terrainTile.getDecalsForCell").Call(tile, cellOffsetX, cellOffsetY)
}

// The prefabs placed in one tile cell, in the format of `GetPrefabsForCell`.
//
// Parameters:
//   - tile: the tile's uuid, from TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//
// Returns: a list of prefab tables.
func PrefabsForCell(tile sm.Uuid, cellOffsetX, cellOffsetY int) atl.Value {
	return atl.Cached("sm.terrainTile.getPrefabsForCell").Call(tile, cellOffsetX, cellOffsetY)
}

// Everything in a prefab file, as returned by ContentFromPrefab(). Each field is a list in the
// same format as the matching `...ForCell` function returns.
type PrefabContent struct {
	Creations, Prefabs, Nodes, Assets, Decals, Harvestables, Kinematics atl.Value
}

// Reads everything placed in a prefab file.
//
// Parameters:
//   - path: the prefab's path.
//   - loadFlags: which kinds of content to load, as the bit mask a terrain script's
//     `PrepareCell` receives. Pass nil to load everything.
//
// Returns: the prefab's creations, prefabs, nodes, assets, decals, harvestables and kinematics.
func ContentFromPrefab(path string, loadFlags *int) PrefabContent {
	r := atl.Cached("sm.terrainTile.getContentFromPrefab").CallAll(path, loadFlags)
	at := func(i int) atl.Value { return sm.At[atl.Value](r, i) }
	return PrefabContent{at(0), at(1), at(2), at(3), at(4), at(5), at(6)}
}
