# GeoNexus Performance Analysis - Main Upstream Pull

## Build Status
- ✅ Pull from upstream/main completed successfully
- ✅ Release build compiles and runs
- ✅ All 385 tests pass
- ✅ cargo fmt and clippy pass

## Performance Bottlenecks Identified

### 1. Globe Texture Generation (`native/src/globe.rs`)
The `generate_globe_textures()` function is the heaviest startup operation:
- Generates 1024×512 equirectangular textures (≈524K pixels)
- Runs fbm_wrap and ridged_wrap noise functions per pixel
- Processes mountain belts, biome patches, sea grain for each pixel
- Creates relief shading with slope calculations
- **Impact**: Significant startup time, but only runs once

### 2. Country Mesh Generation (`native/src/map.rs`)
- `full_flat_quad_mesh()` generates country polygons from GeoJSON shapes
- `rasterize_land()` and `generate_terrain_image()` process all countries
- **Impact**: Startup time, proportional to number of countries

### 3. Plant Badge Overlay (`native/src/ui/plants.rs`)
The `draw_plant_badges_overlay()` function runs every frame:
- Iterates through all player economies
- Resolves plant coordinates via `resolve_nation_plant_coords()` 
- Which calls `CountryLandIndex::sample_land_sites()` - uses greedy farthest-point sampling
- Projects coordinates to screen space, checks visibility, draws egui badges
- **Impact**: Per-frame CPU cost, scales with number of plants/nations

### 4. Bevy Hierarchy Warnings
```
warning[B0004]: The Fuselage/Wing/Tailplane/Fin entity with InheritedVisibility
has a parent without InheritedVisibility.
```
- Affects trade plane entities (840+ entities visible in logs)
- Causes inconsistent visibility behaviors
- **Impact**: Rendering overhead, potential flicker/glitches

### 5. Save System Compatibility
```
Warning: Legacy save slot.json is not valid JSON; left untouched
Warning: Corrupted or incompatible save: missing field `intel`
```
- Old save files from previous versions fail to deserialize
- **Impact**: User data loss risk, but not direct FPS impact

## Recommendations

### Short-term (Immediate FPS gains)
1. **Batch plant badge updates**: Only redraw when plant data actually changes, not every frame
2. **Cache globe textures**: Globe textures are already generated once; ensure they're not regenerated
3. **Fix InheritedVisibility**: Add InheritedVisibility to trade plane parent entities to eliminate B0004 warnings
4. **Optimize plant coordinate resolution**: Cache land index lookups, avoid re-sampling every frame

### Medium-term
1. **Level-of-detail for plant badges**: Reduce badge detail when zoomed out
2. **Threaded texture generation**: Move globe texture generation to background thread
3. **Merge B0004 entities**: Consolidate trade plane hierarchy to avoid InheritedVisibility issues

### Long-term
1. **Profiling**: Use Bevy's built-in frame timing or implement FPS profiling
2. **Asset streaming**: Load country meshes progressively rather than all at startup
3. **GPU instancing**: For plant markers and flags, consider GPU instancing

## Key Code Areas to Target

| Area | File | Issue | Fix Priority |
|------|------|-------|-------------|
| Plant badges | `ui/plants.rs:232-335` | Per-frame loop over all economies | HIGH |
| Globe textures | `globe.rs:696-899` | Heavy one-time generation | MEDIUM |
| Country meshes | `map.rs:114-213` | Country polygon generation | MEDIUM |
| Hierarchy warnings | Various | InheritedVisibility missing | HIGH |
| Save system | `save.rs` | Legacy format compatibility | LOW |

## Next Steps
1. Run with FPS meter enabled to see actual frame times
2. Profile the `draw_plant_badges_overlay` function
3. Fix InheritedVisibility on trade plane entities
4. Add caching to plant coordinate resolution