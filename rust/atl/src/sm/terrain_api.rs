// Terrain generation: sm.terrainData, sm.terrainTile, sm.terrainGeneration,
// sm.voxelTerrainCell, sm.terrainHarvestable and sm.tunnelGenerator, mostly for
// terrain scripts (TerrainScript in script.rs).
// Copyright (c) 2026 The ATL Team.

use super::*;

/// The world's saved terrain data.
pub mod terrain_data {
    use super::*;

    /// Stores terrain data for this world and sends it to every client.
    ///
    /// Call it on the server, usually at the end of `Create`. The data is kept with the world's save,
    /// so exists() and load() see it the next time the world starts.
    ///
    /// # Arguments
    /// * `data` - any value Lua can hold: a number, string, table, Vec3, ...
    pub fn save(data: &impl IntoLua) {
        global!("sm.terrainData.save").call::<()>((data,))
    }

    /// Checks whether this world has terrain data yet.
    ///
    /// Call it in a terrain script's `Load`: false means the world is new and `Create` still has to
    /// generate the terrain, true means load() can read back what save() stored.
    ///
    /// # Returns
    /// True if save() has been called for this world, false for a new world.
    pub fn exists() -> bool {
        global!("sm.terrainData.exists").call(())
    }

    /// Reads the data that save() stored for this world.
    ///
    /// # Returns
    /// The saved value, or nil if exists() is false.
    pub fn load() -> Value {
        global!("sm.terrainData.load").call(())
    }
}
/// Reading tile files (.tile). `tile` is a tile uuid from tileUuid(path); cellOffsetX/Y pick the cell in the tile.
pub mod terrain_tile {
    use super::*;

    /// The terrain color at one vertex of a tile cell.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `lod` - the level of detail, 0 (full detail) to 5.
    /// * `x` - the vertex's x position inside the cell.
    /// * `y` - the vertex's y position inside the cell.
    ///
    /// # Returns
    /// The color's red, green and blue values, from 0 to 1.
    pub fn color_at(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, lod: i32, x: i32, y: i32) -> TerrainColor {
        let r = global!("sm.terrainTile.getColorAt").call_all((tile, cell_offset_x, cell_offset_y, lod, x, y));
        let at = |i: usize| r.get(i).map_or(0.0, |v| v.to_number());
        TerrainColor { r: at(0), g: at(1), b: at(2) }
    }

    /// How much of each of the 8 ground materials is painted at one vertex of a tile cell.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `lod` - the level of detail, 0 (full detail) to 5.
    /// * `x` - the vertex's x position inside the cell.
    /// * `y` - the vertex's y position inside the cell.
    ///
    /// # Returns
    /// The 8 material weights, in the order of the world's material set.
    pub fn material_at(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, lod: i32, x: i32, y: i32) -> MaterialWeights {
        let r = global!("sm.terrainTile.getMaterialAt").call_all((tile, cell_offset_x, cell_offset_y, lod, x, y));
        let mut m = MaterialWeights::default();
        for (i, v) in r.iter().take(8).enumerate() {
            m.weights[i] = v.to_number();
        }
        m
    }

    /// Everything in a prefab file, as returned by content_from_prefab(). Each field is a list in the
    /// same format as the matching `...ForCell` function returns.
    #[derive(Clone, Debug, Default)]
    pub struct PrefabContent {
        pub creations: Value,
        pub prefabs: Value,
        pub nodes: Value,
        pub assets: Value,
        pub decals: Value,
        pub harvestables: Value,
        pub kinematics: Value,
    }

    /// Reads everything placed in a prefab file.
    ///
    /// # Arguments
    /// * `path` - the prefab's path.
    /// * `load_flags` - which kinds of content to load, as the bit mask a terrain script's
    ///   `PrepareCell` receives. Pass None to load everything.
    ///
    /// # Returns
    /// The prefab's creations, prefabs, nodes, assets, decals, harvestables and kinematics.
    pub fn content_from_prefab(path: &str, load_flags: Option<i32>) -> PrefabContent {
        let r = global!("sm.terrainTile.getContentFromPrefab").call_all((path, load_flags));
        let at = |i: usize| r.get(i).cloned().unwrap_or_default();
        PrefabContent {
            creations: at(0),
            prefabs: at(1),
            nodes: at(2),
            assets: at(3),
            decals: at(4),
            harvestables: at(5),
            kinematics: at(6),
        }
    }

    /// Looks up the uuid of a tile file, which the other functions use to refer to the tile.
    ///
    /// # Arguments
    /// * `path` - the tile's path, for example "$CONTENT_DATA/Terrain/Tiles/start.tile".
    ///
    /// # Returns
    /// The tile's uuid.
    pub fn tile_uuid(path: &str) -> Uuid {
        global!("sm.terrainTile.getTileUuid").call((path,))
    }

    /// The size of a tile, as the number of cells along one side. A tile is always square.
    ///
    /// # Arguments
    /// * `path` - the tile's path.
    ///
    /// # Returns
    /// The number of cells per side.
    pub fn size(path: &str) -> i32 {
        global!("sm.terrainTile.getSize").call((path,))
    }

    /// The Steam id of the player who made a tile.
    ///
    /// # Arguments
    /// * `path` - the tile's path.
    ///
    /// # Returns
    /// The creator's id, as a string.
    pub fn creator_id(path: &str) -> String {
        global!("sm.terrainTile.getCreatorId").call((path,))
    }

    /// The terrain height at one vertex of a tile cell.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `lod` - the level of detail, 0 (full detail) to 5.
    /// * `x` - the vertex's x position inside the cell.
    /// * `y` - the vertex's y position inside the cell.
    ///
    /// # Returns
    /// The height in meters.
    pub fn height_at(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, lod: i32, x: i32, y: i32) -> f64 {
        global!("sm.terrainTile.getHeightAt").call((tile, cell_offset_x, cell_offset_y, lod, x, y))
    }

    /// Which clutter (grass, small plants) grows at one point of a tile cell.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `x` - the point's x position inside the cell.
    /// * `y` - the point's y position inside the cell.
    ///
    /// # Returns
    /// The clutter index, or -1 for none.
    pub fn clutter_idx_at(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, x: i32, y: i32) -> i32 {
        global!("sm.terrainTile.getClutterIdxAt").call((tile, cell_offset_x, cell_offset_y, x, y))
    }

    /// The assets (rocks, buildings and other static meshes) placed in one tile cell.
    ///
    /// The result is in the format a terrain script's `GetAssetsForCell` returns, so a script can pass
    /// it straight through.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `size_level` - which size class of assets to return, as the engine asks for them.
    ///
    /// # Returns
    /// A list of asset tables.
    pub fn assets_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, size_level: i32) -> Value {
        global!("sm.terrainTile.getAssetsForCell").call((tile, cell_offset_x, cell_offset_y, size_level))
    }

    /// The harvestables (trees, stones, plants) placed in one tile cell, in the format of
    /// `GetHarvestablesForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `size_level` - which size class of harvestables to return, 0 to 3.
    ///
    /// # Returns
    /// A list of harvestable tables.
    pub fn harvestables_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, size_level: i32) -> Value {
        global!("sm.terrainTile.getHarvestablesForCell").call((tile, cell_offset_x, cell_offset_y, size_level))
    }

    /// The kinematics (moving scenery) placed in one tile cell, in the format of
    /// `GetKinematicsForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `size_level` - which size class of kinematics to return, 0 to 3.
    ///
    /// # Returns
    /// A list of kinematic tables.
    pub fn kinematics_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, size_level: i32) -> Value {
        global!("sm.terrainTile.getKinematicsForCell").call((tile, cell_offset_x, cell_offset_y, size_level))
    }

    /// The creations (blueprints) placed in one tile cell, in the format of `GetCreationsForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    ///
    /// # Returns
    /// A list of creation tables.
    pub fn creations_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32) -> Value {
        global!("sm.terrainTile.getCreationsForCell").call((tile, cell_offset_x, cell_offset_y))
    }

    /// The nodes (named points used by scripts, such as spawn points) placed in one tile cell, in the
    /// format of `GetNodesForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    ///
    /// # Returns
    /// A list of node tables.
    pub fn nodes_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32) -> Value {
        global!("sm.terrainTile.getNodesForCell").call((tile, cell_offset_x, cell_offset_y))
    }

    /// The decals (painted ground details) placed in one tile cell, in the format of
    /// `GetDecalsForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    ///
    /// # Returns
    /// A list of decal tables.
    pub fn decals_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32) -> Value {
        global!("sm.terrainTile.getDecalsForCell").call((tile, cell_offset_x, cell_offset_y))
    }

    /// The prefabs placed in one tile cell, in the format of `GetPrefabsForCell`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    ///
    /// # Returns
    /// A list of prefab tables.
    pub fn prefabs_for_cell(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32) -> Value {
        global!("sm.terrainTile.getPrefabsForCell").call((tile, cell_offset_x, cell_offset_y))
    }
}
/// Writing the voxel grid of the cell being generated.
pub mod voxel_terrain_cell {
    use super::*;

    /// Optional simplex noise that roughens the surface of a convex hull, so carved shapes don't look
    /// perfectly smooth. Both values are optional: frequency defaults to 1, intensity to 0 (no noise).
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Noise {
        pub frequency: Option<f64>,
        pub intensity: Option<f64>,
    }

    /// Copies the voxels of a tile cell into the cell being generated: all of them, or a box of chunks.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid, from terrain_tile::tile_uuid().
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `rotation_step` - how far to rotate the tile cell, in quarter turns (0 to 3).
    /// * `src_pos` - the first chunk to copy, in chunk coordinates inside the tile cell. Leave the last
    ///   three arguments out to copy everything.
    /// * `dst_pos` - where the box goes, in the generated cell's voxel grid.
    /// * `src_size` - the size of the box to copy, in chunks.
    pub fn copy_tile_cell_voxels(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, rotation_step: i32, src_pos: Option<Vec3>, dst_pos: Option<Vec3>, src_size: Option<Vec3>) {
        global!("sm.voxelTerrainCell.copyTileCellVoxels").call((tile, cell_offset_x, cell_offset_y, rotation_step, src_pos, dst_pos, src_size))
    }

    /// Like copy_tile_cell_voxels(), but only copies the tile's empty voxels, carving holes and caves
    /// without adding ground.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid.
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `rotation_step` - how far to rotate the tile cell, in quarter turns (0 to 3).
    /// * `src_pos` - the first chunk to copy, inside the tile cell.
    /// * `dst_pos` - where the box goes, in the generated cell's voxel grid.
    /// * `src_size` - the size of the box to copy, in chunks.
    pub fn copy_tile_cell_voxels_only_air(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, rotation_step: i32, src_pos: Vec3, dst_pos: Vec3, src_size: Vec3) {
        global!("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAir").call((tile, cell_offset_x, cell_offset_y, rotation_step, src_pos, dst_pos, src_size))
    }

    /// Like copy_tile_cell_voxels(), but only copies the tile's filled voxels, adding ground without
    /// removing any.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid.
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `rotation_step` - how far to rotate the tile cell, in quarter turns (0 to 3).
    /// * `src_pos` - the first chunk to copy, inside the tile cell.
    /// * `dst_pos` - where the box goes, in the generated cell's voxel grid.
    /// * `src_size` - the size of the box to copy, in chunks.
    pub fn copy_tile_cell_voxels_only_filled(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, rotation_step: i32, src_pos: Vec3, dst_pos: Vec3, src_size: Vec3) {
        global!("sm.voxelTerrainCell.copyTileCellVoxelsOnlyFilled").call((tile, cell_offset_x, cell_offset_y, rotation_step, src_pos, dst_pos, src_size))
    }

    /// Like copy_tile_cell_voxels_only_air(), but only carves into ground of the materials in
    /// `voxelFilter`.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid.
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `rotation_step` - how far to rotate the tile cell, in quarter turns (0 to 3).
    /// * `src_pos` - the first chunk to copy, inside the tile cell.
    /// * `dst_pos` - where the box goes, in the generated cell's voxel grid.
    /// * `src_size` - the size of the box to copy, in chunks.
    /// * `voxel_filter` - a mask of the voxel materials that may be carved
    ///   (sm.voxelTerrainCell.voxelFilter).
    pub fn copy_tile_cell_voxels_only_air_and_masked(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, rotation_step: i32, src_pos: Vec3, dst_pos: Vec3, src_size: Vec3, voxel_filter: i32) {
        global!("sm.voxelTerrainCell.copyTileCellVoxelsOnlyAirAndMasked").call((tile, cell_offset_x, cell_offset_y, rotation_step, src_pos, dst_pos, src_size, voxel_filter))
    }

    /// Replaces the generated cell's voxels with all of a tile cell's voxels.
    ///
    /// # Arguments
    /// * `tile` - the tile's uuid.
    /// * `cell_offset_x` - the cell's x position inside the tile.
    /// * `cell_offset_y` - the cell's y position inside the tile.
    /// * `rotation_step` - how far to rotate the tile cell, in quarter turns (0 to 3).
    pub fn write_tile_cell_voxels(tile: Uuid, cell_offset_x: i32, cell_offset_y: i32, rotation_step: i32) {
        global!("sm.voxelTerrainCell.writeTileCellVoxels").call((tile, cell_offset_x, cell_offset_y, rotation_step))
    }

    /// Sets the density of every voxel inside a convex hull: 0 carves it out, 1 fills it.
    ///
    /// # Arguments
    /// * `vertices` - the corners of the hull, in the cell's voxel grid.
    /// * `margin` - extra distance around the hull that is affected too.
    /// * `density` - the new density, from 0 (empty) to 1 (solid).
    /// * `voxel_filter` - a mask of the voxel materials that may change. Pass None to change all.
    /// * `n` - optional noise to roughen the hull's surface.
    pub fn set_density_convex_hull(vertices: &[Vec3], margin: f64, density: f64, voxel_filter: Option<i32>, n: &Noise) {
        global!("sm.voxelTerrainCell.setDensityConvexHull").call((vertices, margin, density, voxel_filter, n.frequency, n.intensity))
    }

    /// Sets the material of every voxel inside a convex hull, keeping its density.
    ///
    /// # Arguments
    /// * `vertices` - the corners of the hull, in the cell's voxel grid.
    /// * `margin` - extra distance around the hull that is affected too.
    /// * `material` - the new voxel material.
    /// * `voxel_filter` - a mask of the voxel materials that may change. Pass None to change all.
    /// * `n` - optional noise to roughen the hull's surface.
    pub fn set_material_convex_hull(vertices: &[Vec3], margin: f64, material: i32, voxel_filter: Option<i32>, n: &Noise) {
        global!("sm.voxelTerrainCell.setMaterialConvexHull").call((vertices, margin, material, voxel_filter, n.frequency, n.intensity))
    }

    /// Sets both the material and the density of every voxel inside a convex hull.
    ///
    /// # Arguments
    /// * `vertices` - the corners of the hull, in the cell's voxel grid.
    /// * `margin` - extra distance around the hull that is affected too.
    /// * `material` - the new voxel material.
    /// * `density` - the new density, from 0 (empty) to 1 (solid).
    /// * `voxel_filter` - a mask of the voxel materials that may change. Pass None to change all.
    /// * `n` - optional noise to roughen the hull's surface.
    pub fn set_material_and_density_convex_hull(vertices: &[Vec3], margin: f64, material: i32, density: f64, voxel_filter: Option<i32>, n: &Noise) {
        global!("sm.voxelTerrainCell.setMaterialAndDensityConvexHull").call((vertices, margin, material, density, voxel_filter, n.frequency, n.intensity))
    }

    /// Fills only the empty space inside a convex hull, leaving existing ground alone.
    ///
    /// # Arguments
    /// * `vertices` - the corners of the hull, in the cell's voxel grid.
    /// * `margin` - extra distance around the hull that is affected too.
    /// * `density_threshold` - voxels are filled only where their density is below this, from 0 to 1.
    /// * `material` - the material of the new ground.
    /// * `density` - the density of the new ground, from 0 to 1.
    /// * `n` - optional noise to roughen the hull's surface.
    pub fn fill_empty_convex_hull(vertices: &[Vec3], margin: f64, density_threshold: f64, material: i32, density: f64, n: &Noise) {
        global!("sm.voxelTerrainCell.fillEmptyConvexHull").call((vertices, margin, density_threshold, material, density, n.frequency, n.intensity))
    }
}
pub mod terrain_harvestable {
    use super::*;

    /// Works out the Harvestable::initial_hash() a harvestable placed with these values will have, so a
    /// terrain script can recognise it later, for example to remember which trees were cut.
    ///
    /// # Arguments
    /// * `uuid` - the harvestable's uuid.
    /// * `world` - the world it's placed in.
    /// * `position` - where it's placed.
    /// * `rotation` - how it's rotated.
    ///
    /// # Returns
    /// The hash.
    pub fn initial_hash(uuid: Uuid, world: &World, position: Vec3, rotation: Quat) -> f64 {
        global!("sm.terrainHarvestable.calculateInitialHash").call((uuid, world, position, rotation))
    }
}
pub mod tunnel_generator {
    use super::*;

    /// Finds tunnel paths through the box from `min` to `max`. The three tables use the game's own
    /// formats; see the Scrap Mechanic Lua documentation for sm.tunnelGenerator.generate.
    ///
    /// # Arguments
    /// * `seed` - the random seed, so the same inputs give the same tunnels.
    /// * `min` - the box's minimum corner.
    /// * `max` - the box's maximum corner.
    /// * `pathing_settings` - how tunnels may bend and branch.
    /// * `tunnel_requests` - the tunnels to make, with their start and end points.
    /// * `blockers` - areas tunnels must avoid.
    /// * `grid_size` - the size of one step of the path grid.
    ///
    /// # Returns
    /// The generated tunnel paths.
    pub fn generate(seed: i32, min: Vec3, max: Vec3, pathing_settings: &Value, tunnel_requests: &Value, blockers: &Value, grid_size: f64) -> Value {
        global!("sm.tunnelGenerator.generate").call((seed, min, max, pathing_settings, tunnel_requests, blockers, grid_size))
    }
}


pub mod terrain_generation {
    use super::*;

    /// Reads a value from game storage.
    ///
    /// # Arguments
    /// * `key` - the key the value was stored under.
    ///
    /// # Returns
    /// The stored value, or nil if nothing was stored under `key`.
    pub fn load_game_storage(key: &impl IntoLua) -> Value {
        global!("sm.terrainGeneration.loadGameStorage").call((key,))
    }

    /// Stores a value in game storage and saves it, so later sessions can read it too. Clients don't
    /// get a copy; use save_and_sync_game_storage() for that.
    ///
    /// # Arguments
    /// * `key` - the key to store the value under.
    /// * `data` - the value to store.
    pub fn save_game_storage(key: &impl IntoLua, data: &impl IntoLua) {
        global!("sm.terrainGeneration.saveGameStorage").call::<()>((key, data))
    }

    /// Stores a value in game storage, saves it, and sends it to every client.
    ///
    /// # Arguments
    /// * `key` - the key to store the value under.
    /// * `data` - the value to store.
    pub fn save_and_sync_game_storage(key: &impl IntoLua, data: &impl IntoLua) {
        global!("sm.terrainGeneration.saveAndSyncGameStorage").call::<()>((key, data))
    }

    /// Stores a value in game storage for this session only, without saving it or sending it to
    /// clients.
    ///
    /// # Arguments
    /// * `key` - the key to store the value under.
    /// * `data` - the value to store.
    pub fn set_game_storage_no_save(key: &impl IntoLua, data: &impl IntoLua) {
        global!("sm.terrainGeneration.setGameStorageNoSave").call::<()>((key, data))
    }

    /// Stores a value in game storage for this session only and sends it to every client. It isn't
    /// saved.
    ///
    /// # Arguments
    /// * `key` - the key to store the value under.
    /// * `data` - the value to store.
    pub fn set_and_sync_game_storage_no_save(key: &impl IntoLua, data: &impl IntoLua) {
        global!("sm.terrainGeneration.setAndSyncGameStorageNoSave").call::<()>((key, data))
    }

    /// Reads a value stored with set_temp_data().
    ///
    /// # Arguments
    /// * `key` - the key the value was stored under.
    ///
    /// # Returns
    /// The stored value, or nil if nothing was stored under `key`.
    pub fn temp_data(key: &impl IntoLua) -> Value {
        global!("sm.terrainGeneration.getTempData").call((key,))
    }

    /// Stores a temporary value that lasts until the game closes. It isn't saved or sent to clients.
    ///
    /// # Arguments
    /// * `key` - the key to store the value under.
    /// * `data` - the value to store.
    pub fn set_temp_data(key: &impl IntoLua, data: &impl IntoLua) {
        global!("sm.terrainGeneration.setTempData").call::<()>((key, data))
    }
}
