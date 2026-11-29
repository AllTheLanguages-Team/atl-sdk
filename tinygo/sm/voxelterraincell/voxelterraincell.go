// Writing the voxel grid of the cell being generated (sm.voxelTerrainCell).
// Copyright (c) 2026 The ATL Team.

package voxelterraincell

import (
	"atl"
	"atl/sm"
)

// Copies the voxels of a tile cell into the cell being generated: all of them, or a box of chunks.
//
// Parameters:
//   - tile: the tile's uuid, from terraintile.TileUuid().
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - rotationStep: how far to rotate the tile cell, in quarter turns (0 to 3).
//   - srcPos: the first chunk to copy, in chunk coordinates inside the tile cell. Leave the last
//     three arguments out to copy everything.
//   - dstPos: where the box goes, in the generated cell's voxel grid.
//   - srcSize: the size of the box to copy, in chunks.
func CopyTileCellVoxels(tile sm.Uuid, cellOffsetX, cellOffsetY, rotationStep int, srcPos, dstPos, srcSize *sm.Vec3) {
	atl.Cached("sm.voxelTerrainCell.copyTileCellVoxels").Invoke(tile, cellOffsetX, cellOffsetY, rotationStep,
		srcPos, dstPos, srcSize)
}

// Like CopyTileCellVoxels(), but only copies the tile's empty voxels, carving holes and caves
// without adding ground.
//
// Parameters:
//   - tile: the tile's uuid.
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - rotationStep: how far to rotate the tile cell, in quarter turns (0 to 3).
//   - srcPos: the first chunk to copy, inside the tile cell.
//   - dstPos: where the box goes, in the generated cell's voxel grid.
//   - srcSize: the size of the box to copy, in chunks.
func CopyTileCellVoxelsOnlyAir(tile sm.Uuid, cellOffsetX, cellOffsetY, rotationStep int, srcPos, dstPos,
	srcSize sm.Vec3) {
	atl.Cached("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAir").Invoke(tile, cellOffsetX, cellOffsetY,
		rotationStep, srcPos, dstPos, srcSize)
}

// Like CopyTileCellVoxels(), but only copies the tile's filled voxels, adding ground without
// removing any.
//
// Parameters:
//   - tile: the tile's uuid.
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - rotationStep: how far to rotate the tile cell, in quarter turns (0 to 3).
//   - srcPos: the first chunk to copy, inside the tile cell.
//   - dstPos: where the box goes, in the generated cell's voxel grid.
//   - srcSize: the size of the box to copy, in chunks.
func CopyTileCellVoxelsOnlyFilled(tile sm.Uuid, cellOffsetX, cellOffsetY, rotationStep int, srcPos, dstPos,
	srcSize sm.Vec3) {
	atl.Cached("sm.voxelTerrainCell.copyTileCellVoxelsOnlyFilled").Invoke(tile, cellOffsetX, cellOffsetY,
		rotationStep, srcPos, dstPos, srcSize)
}

// Like CopyTileCellVoxelsOnlyAir(), but only carves into ground of the materials in `voxelFilter`.
//
// Parameters:
//   - tile: the tile's uuid.
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - rotationStep: how far to rotate the tile cell, in quarter turns (0 to 3).
//   - srcPos: the first chunk to copy, inside the tile cell.
//   - dstPos: where the box goes, in the generated cell's voxel grid.
//   - srcSize: the size of the box to copy, in chunks.
//   - voxelFilter: a mask of the voxel materials that may be carved
//     (sm.voxelTerrainCell.voxelFilter).
func CopyTileCellVoxelsOnlyAirAndMasked(tile sm.Uuid, cellOffsetX, cellOffsetY, rotationStep int, srcPos, dstPos,
	srcSize sm.Vec3, voxelFilter int) {
	atl.Cached("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAirAndMasked").Invoke(tile, cellOffsetX, cellOffsetY,
		rotationStep, srcPos, dstPos, srcSize, voxelFilter)
}

// Replaces the generated cell's voxels with all of a tile cell's voxels.
//
// Parameters:
//   - tile: the tile's uuid.
//   - cellOffsetX: the cell's x position inside the tile.
//   - cellOffsetY: the cell's y position inside the tile.
//   - rotationStep: how far to rotate the tile cell, in quarter turns (0 to 3).
func WriteTileCellVoxels(tile sm.Uuid, cellOffsetX, cellOffsetY, rotationStep int) {
	atl.Cached("sm.voxelTerrainCell.writeTileCellVoxels").Invoke(tile, cellOffsetX, cellOffsetY, rotationStep)
}

// Optional simplex noise that roughens the surface of a convex hull, so carved shapes don't look
// perfectly smooth. Both values are optional: frequency defaults to 1, intensity to 0 (no noise).
type Noise struct {
	Frequency, Intensity *float64
}

// Sets the density of every voxel inside a convex hull: 0 carves it out, 1 fills it.
//
// Parameters:
//   - vertices: the corners of the hull, in the cell's voxel grid.
//   - margin: extra distance around the hull that is affected too.
//   - density: the new density, from 0 (empty) to 1 (solid).
//   - voxelFilter: a mask of the voxel materials that may change. Pass nil to change all.
//   - n: optional noise to roughen the hull's surface.
func SetDensityConvexHull(vertices []sm.Vec3, margin, density float64, voxelFilter *int, n Noise) {
	atl.Cached("sm.voxelTerrainCell.setDensityConvexHull").Invoke(atl.List(vertices), margin, density, voxelFilter,
		n.Frequency, n.Intensity)
}

// Sets the material of every voxel inside a convex hull, keeping its density.
//
// Parameters:
//   - vertices: the corners of the hull, in the cell's voxel grid.
//   - margin: extra distance around the hull that is affected too.
//   - material: the new voxel material.
//   - voxelFilter: a mask of the voxel materials that may change. Pass nil to change all.
//   - n: optional noise to roughen the hull's surface.
func SetMaterialConvexHull(vertices []sm.Vec3, margin float64, material int, voxelFilter *int, n Noise) {
	atl.Cached("sm.voxelTerrainCell.setMaterialConvexHull").Invoke(atl.List(vertices), margin, material,
		voxelFilter, n.Frequency, n.Intensity)
}

// Sets both the material and the density of every voxel inside a convex hull.
//
// Parameters:
//   - vertices: the corners of the hull, in the cell's voxel grid.
//   - margin: extra distance around the hull that is affected too.
//   - material: the new voxel material.
//   - density: the new density, from 0 (empty) to 1 (solid).
//   - voxelFilter: a mask of the voxel materials that may change. Pass nil to change all.
//   - n: optional noise to roughen the hull's surface.
func SetMaterialAndDensityConvexHull(vertices []sm.Vec3, margin float64, material int, density float64,
	voxelFilter *int, n Noise) {
	atl.Cached("sm.voxelTerrainCell.setMaterialAndDensityConvexHull").Invoke(atl.List(vertices), margin, material,
		density, voxelFilter, n.Frequency, n.Intensity)
}

// Fills only the empty space inside a convex hull, leaving existing ground alone.
//
// Parameters:
//   - vertices: the corners of the hull, in the cell's voxel grid.
//   - margin: extra distance around the hull that is affected too.
//   - densityThreshold: voxels are filled only where their density is below this, from 0 to 1.
//   - material: the material of the new ground.
//   - density: the density of the new ground, from 0 to 1.
//   - n: optional noise to roughen the hull's surface.
func FillEmptyConvexHull(vertices []sm.Vec3, margin, densityThreshold float64, material int, density float64,
	n Noise) {
	atl.Cached("sm.voxelTerrainCell.fillEmptyConvexHull").Invoke(atl.List(vertices), margin, densityThreshold,
		material, density, n.Frequency, n.Intensity)
}
