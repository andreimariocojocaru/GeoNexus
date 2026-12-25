use super::*;

/// Shared label candidates (globe + flat map): priority labels (player,
/// selected, hovered) first, then ALL remaining nations ordered by GDP desc so
/// medium and smaller countries (e.g. Europe) also get cleanly labeled whenever
/// screen space allows, rather than stopping at 40.
pub(crate) fn label_candidates(
    economies: &Query<(&Nation, &mut NationEconomy)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
    let ranked: Vec<(String, f64)> = economies
        .iter()
        .map(|(nation, economy)| (nation.iso_num.clone(), economy.gdp_b))
        .collect();
    label_candidate_order(ranked, player, selected, hovered)
}

/// Pure ordering behind `label_candidates`: player, selected and hovered
/// first (priority labels), then remaining nations by GDP descending, deduplicated.
pub(crate) fn label_candidate_order(
    mut ranked: Vec<(String, f64)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut wanted: Vec<String> = Vec::new();
    let push = |iso: &str, wanted: &mut Vec<String>| {
        if !wanted.iter().any(|w| w == iso) {
            wanted.push(iso.to_string());
        }
    };
    push(player, &mut wanted);
    if let Some(iso) = selected {
        push(iso, &mut wanted);
    }
    if let Some(iso) = hovered {
        push(iso, &mut wanted);
    }
    for (iso, _) in &ranked {
        push(iso, &mut wanted);
    }
    wanted
}

/// True for labels with top priority in decluttering (player, selected, hovered).
pub(crate) fn is_priority_label(
    iso: &str,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> bool {
    iso == player || selected == Some(iso) || hovered == Some(iso)
}

pub(crate) struct CountryLabelAnchor {
    pub(crate) name: String,
    pub(crate) lat_lon: (f32, f32),
    pub(crate) lon_span: f32,
    pub(crate) lat_span: f32,
}

pub(crate) type LabelsByIso = std::collections::BTreeMap<String, CountryLabelAnchor>;

pub(crate) fn labels_by_iso(centroids: &Query<(&Nation, &NationCentroid)>) -> LabelsByIso {
    centroids
        .iter()
        .map(|(nation, centroid)| {
            (
                nation.iso_num.clone(),
                CountryLabelAnchor {
                    name: nation.name.clone(),
                    lat_lon: centroid.lat_lon,
                    lon_span: centroid.lon_span,
                    lat_span: centroid.lat_span,
                },
            )
        })
        .collect()
}

/// Maximum number of accepted labels on the globe: generous enough to label
/// Europe & visible continents cleanly while scaling up when zoomed in.
pub(crate) fn globe_label_budget(camera_distance: f32) -> usize {
    if camera_distance >= 5.5 {
        30
    } else if camera_distance >= 4.0 {
        48
    } else {
        72
    }
}

/// Shared viewport/shell gating: margin inside the viewport rect and the full
/// estimated label box must stay on screen and clear of every shell rect.
pub(crate) fn label_box_visible(
    rect: &egui::Rect,
    block: &ShellPointerBlock,
    label_rect: &egui::Rect,
) -> bool {
    let inner = rect.shrink(28.0);
    if !inner.contains(label_rect.center()) || !rect.contains_rect(*label_rect) {
        return false;
    }
    ![
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ]
    .into_iter()
    .flatten()
    .any(|shell_rect| {
        let expanded = egui::Rect::from_min_max(
            egui::pos2(shell_rect.min.x - 4.0, shell_rect.min.y - 4.0),
            egui::pos2(shell_rect.max.x + 4.0, shell_rect.max.y + 4.0),
        );
        expanded.intersects(*label_rect)
    })
}

pub(crate) const NATION_LABEL_PADDING: f32 = 3.0;
#[allow(dead_code)]
pub(crate) const PROVINCE_LABEL_PADDING: f32 = 10.0;
pub(crate) const CITY_LABEL_PADDING: f32 = 5.0;
/// Flat-map ortho height below which city (capoluoghi) labels are shown.
pub(crate) const PROVINCE_ZOOM_GATE: f32 = 120.0;
/// Globe camera distance below which city (capoluoghi) labels appear.
pub(crate) const GLOBE_CITY_ZOOM_GATE: f32 = 4.25;

/// Close-zoom fade of country labels: clear and opaque when zoomed out,
/// smoothly turning more transparent as you zoom in so cities, borders, and
/// power plants stay completely legible.
pub(crate) const NATION_LABEL_FADE_START: f32 = 135.0;
pub(crate) const NATION_LABEL_FADE_END: f32 = 32.0;
pub(crate) const NATION_LABEL_MIN_FADE: f32 = 0.22;
pub(crate) const NATION_LABEL_PRIORITY_MIN_FADE: f32 = 0.34;

pub(crate) fn province_labels_allowed(ortho_height: f32) -> bool {
    ortho_height < PROVINCE_ZOOM_GATE
}

pub(crate) const PROVINCE_LABEL_FADE_START: f32 = 120.0;
pub(crate) const PROVINCE_LABEL_FADE_END: f32 = 40.0;
pub(crate) const PROVINCE_LABEL_MIN_FADE: f32 = 0.45;

#[allow(dead_code)]
pub(crate) fn province_label_fade(ortho_height: f32) -> f32 {
    if !ortho_height.is_finite() || ortho_height >= PROVINCE_LABEL_FADE_START {
        return 1.0;
    }
    if ortho_height <= PROVINCE_LABEL_FADE_END {
        return PROVINCE_LABEL_MIN_FADE;
    }
    let t = (PROVINCE_LABEL_FADE_START - ortho_height)
        / (PROVINCE_LABEL_FADE_START - PROVINCE_LABEL_FADE_END);
    (1.0 + (PROVINCE_LABEL_MIN_FADE - 1.0) * t).clamp(PROVINCE_LABEL_MIN_FADE, 1.0)
}

pub(crate) fn province_label_font(nation_font_size: f32) -> f32 {
    (nation_font_size * 0.8).clamp(7.0, 11.5)
}

/// Zoom-in transparency for flat-map nation labels: 1.0 when zoomed out
/// (`ortho_height >= 135`), fading smoothly toward a transparent cartographic
/// watermark when zoomed in close (`ortho_height -> 32`), restoring full
/// clarity as soon as the player zooms out again.
pub(crate) fn nation_label_fade(ortho_height: f32, priority: bool) -> f32 {
    let min_fade = if priority {
        NATION_LABEL_PRIORITY_MIN_FADE
    } else {
        NATION_LABEL_MIN_FADE
    };
    if !ortho_height.is_finite() || ortho_height >= NATION_LABEL_FADE_START {
        return 1.0;
    }
    if ortho_height <= NATION_LABEL_FADE_END {
        return min_fade;
    }
    let t = (NATION_LABEL_FADE_START - ortho_height)
        / (NATION_LABEL_FADE_START - NATION_LABEL_FADE_END);
    (1.0 + (min_fade - 1.0) * t).clamp(min_fade, 1.0)
}

/// Zoom-in transparency for 3D globe nation labels: full opacity when zoomed
/// out (`dist >= 4.2`), smoothly fading to a light watermark when zoomed close
/// (`dist <= 2.7`).
pub(crate) fn globe_nation_label_fade(camera_distance: f32, priority: bool) -> f32 {
    const FAR: f32 = 4.2;
    const CLOSE: f32 = 2.7;
    let min_fade = if priority { 0.42 } else { 0.28 };
    if !camera_distance.is_finite() || camera_distance >= FAR {
        return 1.0;
    }
    if camera_distance <= CLOSE {
        return min_fade;
    }
    let t = (FAR - camera_distance) / (FAR - CLOSE);
    (1.0 + (min_fade - 1.0) * t).clamp(min_fade, 1.0)
}

/// Compute `(font_size, extra_letter_spacing)` so a country label subtly spans
/// along the country's projected screen extent without spilling wildly outside
/// small nations.
pub(crate) fn country_label_style(
    name: &str,
    base_font: f32,
    projected_span_px: f32,
) -> (f32, f32) {
    let chars = name.chars().count().max(2) as f32;
    let span = projected_span_px.max(12.0);
    // Desired label width: ~62% of the country's projected span, clamped so
    // tiny states stay readable and continents don't turn absurdly huge.
    let target_w = (span * 0.62).clamp(chars * 5.2, chars * 16.0);
    let fitted_font =
        (target_w / (chars * 0.64)).clamp(base_font * 0.82, (base_font * 1.38).min(17.5));
    let natural_w = chars * fitted_font * 0.60;
    let extra = if target_w > natural_w && chars > 2.0 {
        ((target_w - natural_w) / (chars - 1.0)).clamp(0.0, 5.5)
    } else {
        0.0
    };
    (fitted_font.clamp(8.5, 17.5), extra)
}

/// Estimated label box for decluttering, accounting for optional letter spacing.
pub(crate) fn label_box_spaced(
    pos: egui::Pos2,
    name: &str,
    font_size: f32,
    extra_spacing: f32,
) -> egui::Rect {
    let chars = name.chars().count() as f32;
    let width = 0.62 * font_size * chars + extra_spacing * (chars - 1.0).max(0.0);
    egui::Rect::from_center_size(pos, egui::vec2(width, font_size + 2.0))
}

#[allow(dead_code)]
pub(crate) fn label_box(pos: egui::Pos2, name: &str, font_size: f32) -> egui::Rect {
    label_box_spaced(pos, name, font_size, 0.0)
}

/// Greedy declutter: accept the label only if its estimated box, inflated
/// by `padding`, intersects none of the already-accepted boxes.
pub(crate) fn label_box_accepted(
    accepted: &mut Vec<egui::Rect>,
    label_rect: egui::Rect,
    padding: f32,
) -> bool {
    let candidate = label_rect.expand(padding);
    if accepted.iter().any(|b| candidate.intersects(*b)) {
        return false;
    }
    accepted.push(label_rect);
    true
}

/// `(font_size, ortho_height)` measured from the orthographic map camera.
pub(crate) fn map_label_metrics(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    rect: &egui::Rect,
) -> (f32, f32) {
    let (Ok(p0), Ok(p1)) = (
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 0.0, 0.01)),
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 1.0, 0.01)),
    ) else {
        return (11.0, f32::MAX);
    };
    let px_per_unit = (p1 - p0).length();
    if px_per_unit <= 0.0 || rect.height() <= 0.0 {
        return (11.0, f32::MAX);
    }
    let ortho_height = rect.height() / px_per_unit;
    ((2200.0 / ortho_height).clamp(9.0, 14.5), ortho_height)
}

/// Cartographic nation label with soft dark halo, optional letter spacing so
/// the name spans nicely across the country, and zoom-dependent alpha.
pub(crate) fn paint_nation_label_spaced(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    extra_spacing: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.02 {
        return;
    }
    let make_job = |color: egui::Color32| {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            name,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(font_size),
                color,
                extra_letter_spacing: extra_spacing,
                ..Default::default()
            },
        );
        job
    };
    let shadow_color = egui::Color32::from_black_alpha((175.0 * alpha).round() as u8);
    let shadow_galley = painter.layout_job(make_job(shadow_color));
    let half = shadow_galley.size() * 0.5;
    painter.galley(
        pos - half + egui::vec2(1.0, 1.0),
        shadow_galley,
        shadow_color,
    );

    let halo_color = egui::Color32::from_black_alpha((110.0 * alpha).round() as u8);
    let halo_galley = painter.layout_job(make_job(halo_color));
    painter.galley(pos - half + egui::vec2(-0.8, -0.8), halo_galley, halo_color);

    let [r, g, b, _] = crate::theme::TEXT_PRIMARY.to_array();
    let fg = egui::Color32::from_rgba_unmultiplied(r, g, b, (245.0 * alpha).round() as u8);
    let main_galley = painter.layout_job(make_job(fg));
    painter.galley(pos - half, main_galley, fg);
}

#[allow(dead_code)]
pub(crate) fn paint_nation_label(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    alpha: f32,
) {
    paint_nation_label_spaced(painter, name, pos, font_size, 0.0, alpha);
}

/// Crisp city (capoluogo) marker dot + label. Capitals receive a warm brass
/// ringed dot; major regional cities receive a crisp cream dot with dark edge.
pub(crate) fn paint_city_marker(
    painter: &egui::Painter,
    city: &crate::cities::CityAnchor,
    pos: egui::Pos2,
    font_size: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.05 {
        return;
    }
    let a_u8 = (255.0 * alpha).round() as u8;
    if city.is_capital {
        painter.circle_filled(
            pos,
            3.8,
            egui::Color32::from_rgba_unmultiplied(16, 18, 22, (230.0 * alpha).round() as u8),
        );
        painter.circle_filled(
            pos,
            2.7,
            egui::Color32::from_rgba_unmultiplied(232, 198, 122, a_u8),
        );
        painter.circle_filled(
            pos,
            1.1,
            egui::Color32::from_rgba_unmultiplied(255, 248, 232, a_u8),
        );
    } else {
        painter.circle_filled(
            pos,
            2.9,
            egui::Color32::from_rgba_unmultiplied(16, 18, 22, (215.0 * alpha).round() as u8),
        );
        painter.circle_filled(
            pos,
            1.9,
            egui::Color32::from_rgba_unmultiplied(232, 226, 214, a_u8),
        );
    }
    let text_pos = pos + egui::vec2(6.0, 0.0);
    let font = egui::FontId::proportional(font_size);
    painter.text(
        text_pos + egui::vec2(1.0, 1.0),
        egui::Align2::LEFT_CENTER,
        &city.name,
        font.clone(),
        egui::Color32::from_black_alpha((165.0 * alpha).round() as u8),
    );
    let color = if city.is_capital {
        egui::Color32::from_rgba_unmultiplied(245, 229, 186, a_u8)
    } else {
        egui::Color32::from_rgba_unmultiplied(228, 226, 220, (232.0 * alpha).round() as u8)
    };
    painter.text(text_pos, egui::Align2::LEFT_CENTER, &city.name, font, color);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_globe_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
    cities: Option<&crate::cities::WorldCities>,
) {
    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let cam_pos = cam_transform.translation();
    if cam_pos.length_squared() == 0.0 {
        return;
    }
    let cam_dir = cam_pos.normalize();
    let camera_distance = cam_pos.length();
    let base_font = (58.0 / camera_distance).clamp(9.0, 13.5);
    let budget = globe_label_budget(camera_distance);

    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("globe-labels"),
    ));
    let mut accepted: Vec<egui::Rect> = Vec::new();
    let mut drawn = 0usize;
    for iso in &wanted {
        if drawn >= budget {
            break;
        }
        let Some(anchor) = by_iso.get(iso) else {
            continue;
        };
        let (lat, lon) = anchor.lat_lon;
        let world = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.02);
        if world.normalize_or_zero().dot(cam_dir) <= 0.22 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        // Estimate screen span along the country's longitude extent.
        let half_lon = (anchor.lon_span * 0.45).clamp(0.5, 22.0);
        let span_px = match (
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(lat, lon - half_lon, GLOBE_RADIUS + 0.02),
            ),
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(lat, lon + half_lon, GLOBE_RADIUS + 0.02),
            ),
        ) {
            (Ok(a), Ok(b)) => (b - a).length(),
            _ => base_font * anchor.name.chars().count() as f32 * 0.7,
        };
        let (font_size, spacing) = country_label_style(&anchor.name, base_font, span_px);
        let label_rect = label_box_spaced(pos, &anchor.name, font_size, spacing);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let fade = globe_nation_label_fade(
            camera_distance,
            is_priority_label(iso, player, selected, hovered),
        );
        paint_nation_label_spaced(&painter, &anchor.name, pos, font_size, spacing, fade);
        drawn += 1;
    }

    // Major cities (capoluoghi, <= 5 per nation) appear smoothly when zoomed in on the globe.
    if camera_distance >= GLOBE_CITY_ZOOM_GATE {
        return;
    }
    let Some(world_cities) = cities else {
        return;
    };
    let city_alpha = ((GLOBE_CITY_ZOOM_GATE - camera_distance) / 0.8).clamp(0.25, 0.95);
    let city_font = province_label_font(base_font);
    let mut city_accepted: Vec<egui::Rect> = Vec::new();
    for city in &world_cities.cities {
        let world = lat_lon_to_vec3(city.lat, city.lon, GLOBE_RADIUS + 0.025);
        if world.normalize_or_zero().dot(cam_dir) <= 0.30 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let width = 8.0 + 0.60 * city_font * city.name.chars().count() as f32;
        let city_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 4.0, pos.y - city_font * 0.55),
            egui::vec2(width, city_font * 1.15),
        );
        if !label_box_visible(&rect, block, &city_rect) {
            continue;
        }
        if !label_box_accepted(&mut city_accepted, city_rect, CITY_LABEL_PADDING) {
            continue;
        }
        paint_city_marker(&painter, city, pos, city_font, city_alpha);
    }
}

/// Flat-map country labels (spanning along country width and fading smoothly
/// on close zoom) plus up to 5 major cities (capoluoghi) per nation when zoomed in.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_map_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
    cities: Option<&crate::cities::WorldCities>,
) {
    const MAP_LABEL_Z: f32 = 0.01;

    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("map-labels"),
    ));
    let (base_font, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    let px_per_deg = if ortho_height > 0.0 && ortho_height.is_finite() {
        rect.height() / ortho_height
    } else {
        4.0
    };
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in &wanted {
        let Some(anchor) = by_iso.get(iso) else {
            continue;
        };
        let (lat, lon) = anchor.lat_lon;
        let projected = crate::map::flat_project(lon as f64, lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let span_px = anchor.lon_span.max(anchor.lat_span * 0.7) * px_per_deg;
        let (font_size, spacing) = country_label_style(&anchor.name, base_font, span_px);
        let label_rect = label_box_spaced(pos, &anchor.name, font_size, spacing);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let fade = nation_label_fade(
            ortho_height,
            is_priority_label(iso, player, selected, hovered),
        );
        paint_nation_label_spaced(&painter, &anchor.name, pos, font_size, spacing, fade);
    }

    // Major cities (capoluoghi, strictly <= 5 per nation), visible when zoomed in.
    if !province_labels_allowed(ortho_height) {
        return;
    }
    let Some(world_cities) = cities else {
        return;
    };
    let city_font = province_label_font(base_font);
    let city_alpha = ((PROVINCE_ZOOM_GATE - ortho_height) / 30.0).clamp(0.35, 0.96);
    let mut city_accepted: Vec<egui::Rect> = Vec::new();
    for city in &world_cities.cities {
        let projected = crate::map::flat_project(city.lon as f64, city.lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let width = 8.0 + 0.60 * city_font * city.name.chars().count() as f32;
        let city_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 4.0, pos.y - city_font * 0.55),
            egui::vec2(width, city_font * 1.15),
        );
        if !label_box_visible(&rect, block, &city_rect) {
            continue;
        }
        if !label_box_accepted(&mut city_accepted, city_rect, CITY_LABEL_PADDING) {
            continue;
        }
        paint_city_marker(&painter, city, pos, city_font, city_alpha);
    }
}

/// Admin-1 hover outline on the flat map: rendered strictly edge-by-edge via
/// `clipped_segment_pieces` + `painter.line_segment` (NEVER `Shape::closed_line`),
/// eliminating the 180° hairpin miter spike bug (e.g. Southern Ireland / Munster)
/// and antimeridian streaks, and looking up the exact hovered province index so
/// duplicate province names never highlight another continent.
pub(crate) fn draw_province_highlight(
    ctx: &egui::Context,
    camera: &Camera,
    cam_transform: &GlobalTransform,
    hovered_province_index: Option<usize>,
    hovered_province: Option<&str>,
    index: Option<&crate::map::ProvinceIndex>,
) {
    let Some(index) = index else {
        return;
    };
    let province = hovered_province_index
        .and_then(|idx| index.provinces.get(idx))
        .or_else(|| {
            hovered_province.and_then(|name| index.provinces.iter().find(|p| p.name == name))
        });
    let Some(province) = province else {
        return;
    };
    let rect = ctx.viewport_rect();
    let (_, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    if !crate::picking::province_highlight_allowed(ortho_height, true, true, false) {
        return;
    }
    let (y_min, y_max) = crate::map::flat_y_range();
    let zoom = (y_max - y_min) / ortho_height.max(1.0);
    let vis = (0.55 + ((zoom - 2.2) / 0.8) * 0.35).clamp(0.25, 0.90);
    let dark = egui::Color32::from_rgba_unmultiplied(20, 24, 30, (165.0 * vis) as u8);
    let accent = egui::Color32::from_rgba_unmultiplied(236, 224, 194, (205.0 * vis) as u8);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("province-highlight"),
    ));
    let dark_stroke = egui::Stroke::new(2.0, dark);
    let accent_stroke = egui::Stroke::new(1.0, accent);
    let expanded_rect = rect.expand(64.0);
    for ring in &province.rings {
        for pair in ring.windows(2) {
            if pair[0] == pair[1] {
                continue;
            }
            for (pa, pb) in crate::map::clipped_segment_pieces(pair[0], pair[1]) {
                if (pb - pa).length_squared() < 1e-8 {
                    continue;
                }
                let (Ok(va), Ok(vb)) = (
                    camera.world_to_viewport(cam_transform, Vec3::new(pa.x, pa.y, 0.006)),
                    camera.world_to_viewport(cam_transform, Vec3::new(pb.x, pb.y, 0.006)),
                ) else {
                    continue;
                };
                let p0 = egui::pos2(va.x, va.y);
                let p1 = egui::pos2(vb.x, vb.y);
                if !p0.x.is_finite()
                    || !p0.y.is_finite()
                    || !p1.x.is_finite()
                    || !p1.y.is_finite()
                    || (p1 - p0).length_sq() < 0.25
                {
                    continue;
                }
                if !expanded_rect.contains(p0) && !expanded_rect.contains(p1) {
                    continue;
                }
                painter.line_segment([p0, p1], dark_stroke);
                painter.line_segment([p0, p1], accent_stroke);
            }
        }
    }
}
