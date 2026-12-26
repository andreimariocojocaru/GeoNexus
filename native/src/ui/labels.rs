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

#[derive(Clone)]
pub(crate) struct CountryLabelAnchor {
    pub(crate) display_name: String,
    pub(crate) lat_lon: (f32, f32),
    pub(crate) major_span: f32,
    pub(crate) label_angle: f32,
}

pub(crate) type LabelsByIso = std::collections::BTreeMap<String, CountryLabelAnchor>;

pub(crate) fn labels_by_iso(centroids: &Query<(&Nation, &NationCentroid)>) -> LabelsByIso {
    centroids
        .iter()
        .map(|(nation, centroid)| {
            (
                nation.iso_num.clone(),
                CountryLabelAnchor {
                    display_name: hoi4_country_label(&nation.iso_num, &nation.name),
                    lat_lon: centroid.lat_lon,
                    major_span: centroid
                        .major_span
                        .max(centroid.lon_span)
                        .max(centroid.lat_span * 0.72),
                    label_angle: centroid.label_angle,
                },
            )
        })
        .collect()
}

/// Cached immutable country anchor map (centroids and Italian names never move
/// at runtime): avoids cloning 173 strings and rebuilding a BTreeMap every frame.
fn labels_by_iso_cached(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
) -> std::sync::Arc<LabelsByIso> {
    let id = egui::Id::new("geonexus_cached_country_labels_by_iso");
    if let Some(cached) = ctx.data(|d| d.get_temp::<std::sync::Arc<LabelsByIso>>(id)) {
        if cached.len() == centroids.iter().len() && !cached.is_empty() {
            return cached;
        }
    }
    let built = std::sync::Arc::new(labels_by_iso(centroids));
    ctx.data_mut(|d| d.insert_temp(id, built.clone()));
    built
}

#[derive(Clone)]
struct CachedLabelCandidates {
    player: String,
    selected: Option<String>,
    hovered: Option<String>,
    count: usize,
    order: std::sync::Arc<Vec<String>>,
}

/// Cached GDP-ordered label candidate list (recomputed only when selection,
/// hover, or player changes, eliminating 173 string allocations + sort per frame).
fn label_candidates_cached(
    ctx: &egui::Context,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> std::sync::Arc<Vec<String>> {
    let id = egui::Id::new("geonexus_cached_label_candidates");
    let count = economies.iter().len();
    if let Some(cached) = ctx.data(|d| d.get_temp::<CachedLabelCandidates>(id)) {
        if cached.count == count
            && cached.player == player
            && cached.selected.as_deref() == selected
            && cached.hovered.as_deref() == hovered
        {
            return cached.order;
        }
    }
    let order = std::sync::Arc::new(label_candidates(economies, player, selected, hovered));
    ctx.data_mut(|d| {
        d.insert_temp(
            id,
            CachedLabelCandidates {
                player: player.to_string(),
                selected: selected.map(str::to_string),
                hovered: hovered.map(str::to_string),
                count,
                order: order.clone(),
            },
        );
    });
    order
}

/// Clean uppercase Italian cartographic label for a country (uses Italian names
/// from `world_2026.json` instead of English GeoJSON names).
pub(crate) fn hoi4_country_label(iso: &str, name: &str) -> String {
    let italian = match iso {
        "784" => "EMIRATI ARABI",
        "203" => "REP. CECA",
        "140" => "REP. CENTRAFRICANA",
        "180" => "RD CONGO",
        "214" => "REP. DOMINICANA",
        "070" => "BOSNIA",
        "807" => "MACEDONIA",
        "304" => "GROENLANDIA",
        "010" => "ANTARTIDE",
        "732" => "SAHARA OCCIDENTALE",
        "238" => "ISOLE FALKLAND",
        "540" => "NUOVA CALEDONIA",
        "630" => "PORTO RICO",
        _ => {
            if let Some(it) = crate::economy::nation_name(iso) {
                return it.to_uppercase();
            }
            name
        }
    };
    italian.to_uppercase()
}

/// Curated world oceans, seas, gulfs and channels in Italian, rendered in
/// Hearts of Iron IV engraved italic serif style on both 2D map and 3D globe.
pub(crate) struct SeaLabel {
    pub(crate) name: &'static str,
    pub(crate) lat: f32,
    pub(crate) lon: f32,
    /// Visual water expanse in degrees, used to scale & track the italic label.
    pub(crate) span_deg: f32,
    /// Clockwise screen angle in degrees (positive = NW→SE, negative = SW→NE).
    pub(crate) angle_deg: f32,
    /// 1 = Grand Oceans, 2 = Major Seas & Gulfs, 3 = Regional Seas & Channels.
    pub(crate) tier: u8,
}

pub(crate) const WORLD_SEA_LABELS: &[SeaLabel] = &[
    // Tier 1 — Grand Oceans
    SeaLabel {
        name: "OCEANO ATLANTICO",
        lat: 31.0,
        lon: -41.0,
        span_deg: 34.0,
        angle_deg: -10.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO ATLANTICO",
        lat: -24.0,
        lon: -17.0,
        span_deg: 34.0,
        angle_deg: 8.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO PACIFICO",
        lat: 19.0,
        lon: 158.0,
        span_deg: 38.0,
        angle_deg: -6.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO PACIFICO",
        lat: 12.0,
        lon: -134.0,
        span_deg: 40.0,
        angle_deg: 6.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO PACIFICO",
        lat: -27.0,
        lon: -124.0,
        span_deg: 40.0,
        angle_deg: 0.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO INDIANO",
        lat: -19.5,
        lon: 77.5,
        span_deg: 36.0,
        angle_deg: 0.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO ARTICO",
        lat: 78.5,
        lon: 18.0,
        span_deg: 32.0,
        angle_deg: 0.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO ARTICO",
        lat: 77.5,
        lon: -146.0,
        span_deg: 32.0,
        angle_deg: 0.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO ANTARTICO",
        lat: -62.0,
        lon: 14.0,
        span_deg: 36.0,
        angle_deg: 0.0,
        tier: 1,
    },
    SeaLabel {
        name: "OCEANO ANTARTICO",
        lat: -62.0,
        lon: -118.0,
        span_deg: 36.0,
        angle_deg: 0.0,
        tier: 1,
    },
    // Tier 2 — Major Seas & Gulfs
    SeaLabel {
        name: "MAR MEDITERRANEO",
        lat: 35.4,
        lon: 17.8,
        span_deg: 21.0,
        angle_deg: 4.0,
        tier: 2,
    },
    SeaLabel {
        name: "MARE DEL NORD",
        lat: 56.6,
        lon: 3.2,
        span_deg: 7.2,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI NORVEGIA",
        lat: 67.4,
        lon: 2.2,
        span_deg: 12.5,
        angle_deg: -18.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR BALTICO",
        lat: 58.0,
        lon: 19.8,
        span_deg: 8.2,
        angle_deg: -28.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR NERO",
        lat: 43.3,
        lon: 34.2,
        span_deg: 8.4,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR CASPIO",
        lat: 41.8,
        lon: 50.8,
        span_deg: 5.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR ROSSO",
        lat: 20.2,
        lon: 38.6,
        span_deg: 11.0,
        angle_deg: 54.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR ARABICO",
        lat: 15.5,
        lon: 64.5,
        span_deg: 15.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "GOLFO DEL BENGALA",
        lat: 14.2,
        lon: 88.5,
        span_deg: 12.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR CINESE MERIDIONALE",
        lat: 13.0,
        lon: 114.2,
        span_deg: 13.5,
        angle_deg: -14.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR CINESE ORIENTALE",
        lat: 29.0,
        lon: 125.6,
        span_deg: 8.8,
        angle_deg: -14.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DEL GIAPPONE",
        lat: 40.2,
        lon: 134.8,
        span_deg: 9.2,
        angle_deg: -32.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI OKHOTSK",
        lat: 53.5,
        lon: 148.5,
        span_deg: 11.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI BERING",
        lat: 58.0,
        lon: -175.0,
        span_deg: 14.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DELLE FILIPPINE",
        lat: 20.0,
        lon: 134.5,
        span_deg: 14.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DEI CORALLI",
        lat: -17.5,
        lon: 155.5,
        span_deg: 13.5,
        angle_deg: 12.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI TASMAN",
        lat: -38.0,
        lon: 160.5,
        span_deg: 11.5,
        angle_deg: -12.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DEI CARAIBI",
        lat: 15.2,
        lon: -74.5,
        span_deg: 15.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "GOLFO DEL MESSICO",
        lat: 25.0,
        lon: -90.0,
        span_deg: 11.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "BAIA DI HUDSON",
        lat: 59.5,
        lon: -85.0,
        span_deg: 10.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DEL LABRADOR",
        lat: 58.2,
        lon: -54.0,
        span_deg: 10.5,
        angle_deg: 24.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI BARENTS",
        lat: 74.0,
        lon: 37.0,
        span_deg: 13.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI KARA",
        lat: 75.0,
        lon: 76.0,
        span_deg: 11.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "GOLFO DI GUINEA",
        lat: 0.8,
        lon: 2.5,
        span_deg: 12.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "CANALE DI MOZAMBICO",
        lat: -19.2,
        lon: 40.8,
        span_deg: 10.0,
        angle_deg: -46.0,
        tier: 2,
    },
    SeaLabel {
        name: "GOLFO DI ALASKA",
        lat: 56.5,
        lon: -145.0,
        span_deg: 12.5,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI GIAVA",
        lat: -5.5,
        lon: 111.5,
        span_deg: 9.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI BANDA",
        lat: -5.5,
        lon: 127.5,
        span_deg: 8.0,
        angle_deg: 0.0,
        tier: 2,
    },
    SeaLabel {
        name: "MAR DI ARAFURA",
        lat: -9.5,
        lon: 135.5,
        span_deg: 8.5,
        angle_deg: 0.0,
        tier: 2,
    },
    // Tier 3 — Regional Seas & Channels (appear on medium/close zoom)
    SeaLabel {
        name: "MAR TIRRENO",
        lat: 40.1,
        lon: 12.6,
        span_deg: 4.8,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR ADRIATICO",
        lat: 43.2,
        lon: 15.6,
        span_deg: 5.8,
        angle_deg: 38.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR IONIO",
        lat: 37.4,
        lon: 18.4,
        span_deg: 4.8,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR LIGURE",
        lat: 43.8,
        lon: 8.9,
        span_deg: 3.0,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR EGEO",
        lat: 38.3,
        lon: 25.3,
        span_deg: 4.6,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "CANALE DELLA MANICA",
        lat: 50.1,
        lon: -1.8,
        span_deg: 4.8,
        angle_deg: -12.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR D'IRLANDA",
        lat: 53.6,
        lon: -4.8,
        span_deg: 3.4,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "GOLFO DI BISCAGLIA",
        lat: 45.3,
        lon: -4.8,
        span_deg: 5.2,
        angle_deg: 12.0,
        tier: 3,
    },
    SeaLabel {
        name: "GOLFO PERSICO",
        lat: 26.6,
        lon: 51.8,
        span_deg: 5.8,
        angle_deg: 26.0,
        tier: 3,
    },
    SeaLabel {
        name: "GOLFO DI ADEN",
        lat: 12.5,
        lon: 48.0,
        span_deg: 6.0,
        angle_deg: -14.0,
        tier: 3,
    },
    SeaLabel {
        name: "MAR GIALLO",
        lat: 35.5,
        lon: 123.5,
        span_deg: 5.2,
        angle_deg: 0.0,
        tier: 3,
    },
    SeaLabel {
        name: "GOLFO DI CALIFORNIA",
        lat: 27.5,
        lon: -111.5,
        span_deg: 6.2,
        angle_deg: 46.0,
        tier: 3,
    },
];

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
    !overlaps_shell(block, label_rect)
}

/// Visibility gate for wide spanning HOI4 country & ocean labels: checks the
/// label center is inside the viewport and avoids shell chrome without dropping
/// large continental labels just because a wide letter grazes the screen edge.
fn wide_label_visible(
    rect: &egui::Rect,
    block: &ShellPointerBlock,
    label_rect: &egui::Rect,
) -> bool {
    let inner = rect.shrink(20.0);
    if !inner.contains(label_rect.center()) {
        return false;
    }
    let core = egui::Rect::from_center_size(
        label_rect.center(),
        egui::vec2(label_rect.width() * 0.65, label_rect.height()),
    );
    !overlaps_shell(block, &core)
}

fn overlaps_shell(block: &ShellPointerBlock, label_rect: &egui::Rect) -> bool {
    [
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
pub(crate) const CITY_LABEL_PADDING: f32 = 6.0;
/// Flat-map ortho height below which city (capoluoghi) labels are shown.
pub(crate) const PROVINCE_ZOOM_GATE: f32 = 120.0;
/// Globe camera distance below which city (capoluoghi) labels appear.
pub(crate) const GLOBE_CITY_ZOOM_GATE: f32 = 4.35;

/// Close-zoom fade of country labels: bold and opaque when zoomed out,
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

#[allow(dead_code)]
pub(crate) fn province_label_font(nation_font_size: f32) -> f32 {
    (nation_font_size * 0.8).clamp(7.0, 11.5)
}

/// Crisp, sleek geometric font size for major cities (capoluoghi).
pub(crate) fn city_label_font(base_font: f32, is_capital: bool) -> f32 {
    if is_capital {
        (base_font * 1.08).clamp(12.5, 14.8)
    } else {
        (base_font * 0.96).clamp(11.5, 13.2)
    }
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

/// Compute `(font_size, extra_letter_spacing)` in bold grand-strategy style so
/// a country's Italian uppercase name stretches proudly and visibly across its territory.
pub(crate) fn country_label_style(
    name: &str,
    base_font: f32,
    projected_span_px: f32,
) -> (f32, f32) {
    let chars = name.chars().count().max(2) as f32;
    let span = projected_span_px.max(16.0);
    // Grand-strategy target width: ~86% of the country's projected major span.
    let target_w = (span * 0.86).clamp(chars * 6.4, chars * 34.0);
    let max_font = (base_font * 2.85).clamp(17.0, 39.0);
    let min_font = (base_font * 0.88).clamp(9.8, 14.0);
    let fitted_font = (target_w / (chars * 0.68)).clamp(min_font, max_font);
    let natural_w = chars * fitted_font * 0.65;
    let extra = if target_w > natural_w && chars > 1.5 {
        ((target_w - natural_w) / (chars - 1.0)).clamp(0.6, (fitted_font * 0.72).min(19.0))
    } else {
        (fitted_font * 0.08).clamp(0.5, 2.2)
    };
    (fitted_font.clamp(9.8, 39.0), extra)
}

/// Compute `(font_size, extra_letter_spacing)` for HOI4 italic ocean & sea labels.
pub(crate) fn sea_label_style(name: &str, projected_span_px: f32, tier: u8) -> (f32, f32) {
    let chars = name.chars().count().max(4) as f32;
    let (min_f, max_f) = match tier {
        1 => (12.0, 24.0),
        2 => (9.5, 16.5),
        _ => (8.5, 13.0),
    };
    let target_w = (projected_span_px * 0.74).clamp(chars * 6.0, chars * 22.0);
    let font = (target_w / (chars * 0.72)).clamp(min_f, max_f);
    let natural_w = chars * font * 0.60;
    let extra = if target_w > natural_w {
        ((target_w - natural_w) / (chars - 1.0)).clamp(1.2, (font * 0.65).min(12.0))
    } else {
        (font * 0.14).clamp(0.8, 3.0)
    };
    (font, extra)
}

/// Estimated label box for decluttering, accounting for optional letter spacing
/// and rotation angle (shrunk slightly for diagonal labels so neighbors keep space).
pub(crate) fn label_box_angled(
    pos: egui::Pos2,
    name: &str,
    font_size: f32,
    extra_spacing: f32,
    angle: f32,
) -> egui::Rect {
    let chars = name.chars().count() as f32;
    let w = 0.62 * font_size * chars + extra_spacing * (chars - 1.0).max(0.0);
    let h = font_size + 2.0;
    if angle.abs() < 0.03 {
        egui::Rect::from_center_size(pos, egui::vec2(w, h))
    } else {
        let (s, c) = angle.abs().sin_cos();
        let rw = (w * c + h * s) * 0.78;
        let rh = (w * s + h * c) * 0.78;
        egui::Rect::from_center_size(pos, egui::vec2(rw, rh))
    }
}

#[allow(dead_code)]
pub(crate) fn label_box_spaced(
    pos: egui::Pos2,
    name: &str,
    font_size: f32,
    extra_spacing: f32,
) -> egui::Rect {
    label_box_angled(pos, name, font_size, extra_spacing, 0.0)
}

#[allow(dead_code)]
pub(crate) fn label_box(pos: egui::Pos2, name: &str, font_size: f32) -> egui::Rect {
    label_box_angled(pos, name, font_size, 0.0, 0.0)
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

/// Paint a centered, optionally rotated `Galley` using `TextShape::with_angle`.
fn paint_centered_rotated_galley(
    painter: &egui::Painter,
    center: egui::Pos2,
    galley: std::sync::Arc<egui::Galley>,
    color: egui::Color32,
    angle: f32,
) {
    let half = galley.size() * 0.5;
    let top_left = if angle.abs() < 1e-4 {
        center - half
    } else {
        let (sin, cos) = angle.sin_cos();
        egui::pos2(
            center.x - (half.x * cos - half.y * sin),
            center.y - (half.x * sin + half.y * cos),
        )
    };
    let shape = egui::epaint::TextShape::new(top_left, galley, color).with_angle(angle);
    painter.add(egui::Shape::Text(shape));
}

/// Rich 3D embossed warm champagne-gold country label in Italian: uses a
/// SINGLE `Color32::WHITE` shaped `Galley` tinted per pass via
/// `TextShape::override_text_color` (4× fewer text shapings and 2× fewer draw
/// shapes than before for huge FPS gains while keeping deep 3D sculpted relief!).
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_nation_label_hoi4(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    extra_spacing: f32,
    angle: f32,
    alpha: f32,
    highlighted: bool,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.02 {
        return;
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(
        name,
        0.0,
        egui::TextFormat {
            font_id: crate::theme::font_carto_country(painter.ctx(), font_size),
            color: egui::Color32::PLACEHOLDER,
            extra_letter_spacing: extra_spacing,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);

    // 1. Deep 3D stepped extrusion shadow (2 sculpted steps for bold raised plaque look).
    let depth = (font_size * 0.16).clamp(1.8, 4.4);
    let deep_shadow = egui::Color32::from_rgba_unmultiplied(10, 9, 14, (190.0 * alpha) as u8);
    let mid_bronze = egui::Color32::from_rgba_unmultiplied(54, 38, 16, (205.0 * alpha) as u8);
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(depth * 0.76, depth * 1.05),
        galley.clone(),
        deep_shadow,
        angle,
    );
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(depth * 0.42, depth * 0.56),
        galley.clone(),
        mid_bronze,
        angle,
    );

    // 2. Tight dark engraved contour (2 crisp diagonal passes instead of 8).
    let outline_r = (font_size * 0.065).clamp(0.9, 1.8);
    let outline_color = egui::Color32::from_rgba_unmultiplied(14, 12, 16, (200.0 * alpha) as u8);
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(-outline_r, -outline_r * 0.7),
        galley.clone(),
        outline_color,
        angle,
    );
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(outline_r, -outline_r * 0.7),
        galley.clone(),
        outline_color,
        angle,
    );

    // 3. Top-left metallic gold-white catchlight bevel for true 3D pop.
    let bevel_color = egui::Color32::from_rgba_unmultiplied(255, 248, 220, (170.0 * alpha) as u8);
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(-0.65, -0.80),
        galley.clone(),
        bevel_color,
        angle,
    );

    // 4. Warm Imperial Gold-Champagne foreground (vibrant, never dull grey!).
    let fg = if highlighted {
        egui::Color32::from_rgba_unmultiplied(255, 228, 138, (255.0 * alpha).round() as u8)
    } else {
        egui::Color32::from_rgba_unmultiplied(248, 224, 164, (248.0 * alpha).round() as u8)
    };
    paint_centered_rotated_galley(painter, pos, galley, fg, angle);
}

/// Hearts of Iron IV-style italic serif ocean & sea label engraved gently over water
/// (single text shaping reused for shadow + foreground for high FPS).
fn paint_sea_label(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    extra_spacing: f32,
    angle: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.04 {
        return;
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(
        name,
        0.0,
        egui::TextFormat {
            font_id: crate::theme::font_carto_sea(painter.ctx(), font_size),
            color: egui::Color32::PLACEHOLDER,
            extra_letter_spacing: extra_spacing,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let shadow_color = egui::Color32::from_rgba_unmultiplied(6, 14, 26, (175.0 * alpha) as u8);
    paint_centered_rotated_galley(
        painter,
        pos + egui::vec2(1.1, 1.2),
        galley.clone(),
        shadow_color,
        angle,
    );
    let sea_fg =
        egui::Color32::from_rgba_unmultiplied(178, 208, 232, (218.0 * alpha).round() as u8);
    paint_centered_rotated_galley(painter, pos, galley, sea_fg, angle);
}

/// Sleek grand-strategy city marker: capitals wear a crisp golden diamond
/// star emblem; regional cities wear a subtle ivory-silver pin dot; labels use
/// crisp geometric bold sans over a refined dark cartographic pill (single text
/// layout per city for 5× higher FPS and cleaner typography).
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
    let rim_a = (235.0 * alpha).round() as u8;
    if city.is_capital {
        // Capital: refined antique-gold diamond emblem with dark obsidian rim & ivory core.
        let r = 5.4;
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(pos.x, pos.y - r),
                egui::pos2(pos.x + r, pos.y),
                egui::pos2(pos.x, pos.y + r),
                egui::pos2(pos.x - r, pos.y),
            ],
            egui::Color32::from_rgba_unmultiplied(14, 16, 22, rim_a),
            egui::Stroke::NONE,
        ));
        let ri = 3.9;
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(pos.x, pos.y - ri),
                egui::pos2(pos.x + ri, pos.y),
                egui::pos2(pos.x, pos.y + ri),
                egui::pos2(pos.x - ri, pos.y),
            ],
            egui::Color32::from_rgba_unmultiplied(238, 198, 108, a_u8),
            egui::Stroke::NONE,
        ));
        painter.circle_filled(
            pos,
            1.35,
            egui::Color32::from_rgba_unmultiplied(255, 250, 232, a_u8),
        );
    } else {
        // Regional city: subtle sleek ivory-silver pin with dark slate rim (no garish red dot).
        painter.circle_filled(
            pos,
            3.5,
            egui::Color32::from_rgba_unmultiplied(14, 18, 24, rim_a),
        );
        painter.circle_filled(
            pos,
            2.3,
            egui::Color32::from_rgba_unmultiplied(216, 226, 238, a_u8),
        );
    }

    let font = crate::theme::font_ui_bold(painter.ctx(), font_size);
    let fg = if city.is_capital {
        egui::Color32::from_rgba_unmultiplied(252, 236, 188, a_u8)
    } else {
        egui::Color32::from_rgba_unmultiplied(228, 235, 244, (238.0 * alpha).round() as u8)
    };
    let galley = painter.layout_no_wrap(city.name.clone(), font, fg);
    let text_pos = egui::pos2(pos.x + 8.0, pos.y - galley.size().y * 0.5);
    let pill = egui::Rect::from_min_size(
        text_pos - egui::vec2(4.0, 1.5),
        galley.size() + egui::vec2(8.0, 3.0),
    );
    painter.rect(
        pill,
        egui::CornerRadius::same(3),
        egui::Color32::from_rgba_unmultiplied(12, 16, 22, (165.0 * alpha).round() as u8),
        if city.is_capital {
            egui::Stroke::new(
                0.8,
                egui::Color32::from_rgba_unmultiplied(214, 182, 114, (135.0 * alpha).round() as u8),
            )
        } else {
            egui::Stroke::NONE
        },
        egui::StrokeKind::Inside,
    );
    painter.galley(text_pos, galley, fg);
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
    let base_font = (58.0 / camera_distance).clamp(9.5, 14.0);
    let budget = globe_label_budget(camera_distance);

    let wanted = label_candidates_cached(ctx, economies, player, selected, hovered);
    let by_iso = labels_by_iso_cached(ctx, centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("globe-labels"),
    ));

    // 1. Oceans & Seas (HOI4 engraved italic serif) underneath country & city labels.
    let mut sea_accepted: Vec<egui::Rect> = Vec::new();
    for sea in WORLD_SEA_LABELS {
        let allowed = match sea.tier {
            1 => true,
            2 => camera_distance <= 5.8,
            _ => camera_distance <= 3.7,
        };
        if !allowed {
            continue;
        }
        let world = lat_lon_to_vec3(sea.lat, sea.lon, GLOBE_RADIUS + 0.016);
        if world.normalize_or_zero().dot(cam_dir) <= 0.28 {
            continue;
        }
        let Ok(vp) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(vp.x, vp.y);
        let half_lon = (sea.span_deg * 0.45).clamp(1.0, 22.0);
        let span_px = match (
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(sea.lat, sea.lon - half_lon, GLOBE_RADIUS + 0.016),
            ),
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(sea.lat, sea.lon + half_lon, GLOBE_RADIUS + 0.016),
            ),
        ) {
            (Ok(a), Ok(b)) => (b - a).length(),
            _ => 90.0,
        };
        let min_span = match sea.tier {
            1 => 56.0,
            2 => 44.0,
            _ => 34.0,
        };
        if span_px < min_span {
            continue;
        }
        let (font_size, spacing) = sea_label_style(sea.name, span_px, sea.tier);
        let angle = sea.angle_deg.to_radians();
        let box_rect = label_box_angled(pos, sea.name, font_size, spacing, angle);
        if !wide_label_visible(&rect, block, &box_rect) {
            continue;
        }
        if !label_box_accepted(&mut sea_accepted, box_rect, 8.0) {
            continue;
        }
        let tier_alpha = match sea.tier {
            1 => 0.72,
            2 => 0.66,
            _ => 0.62,
        };
        paint_sea_label(
            &painter, sea.name, pos, font_size, spacing, angle, tier_alpha,
        );
    }

    // 2. Country names (HOI4 bold uppercase serif stretched across each nation).
    let mut accepted: Vec<egui::Rect> = Vec::new();
    let mut drawn = 0usize;
    for iso in wanted.iter() {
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
        let display_name = anchor.display_name.as_str();
        let half_span = (anchor.major_span * 0.45).clamp(0.7, 26.0);
        let (s_ang, c_ang) = anchor.label_angle.sin_cos();
        let d_lon = half_span * c_ang;
        let d_lat = -half_span * s_ang;
        let span_px = match (
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(lat - d_lat, lon - d_lon, GLOBE_RADIUS + 0.02),
            ),
            camera.world_to_viewport(
                cam_transform,
                lat_lon_to_vec3(lat + d_lat, lon + d_lon, GLOBE_RADIUS + 0.02),
            ),
        ) {
            (Ok(a), Ok(b)) => (b - a).length(),
            _ => base_font * display_name.chars().count() as f32 * 0.75,
        };
        let (font_size, spacing) = country_label_style(display_name, base_font, span_px);
        let angle = anchor.label_angle * 0.75;
        let label_rect = label_box_angled(pos, display_name, font_size, spacing, angle);
        if !wide_label_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let highlighted = is_priority_label(iso, player, selected, hovered);
        let fade = globe_nation_label_fade(camera_distance, highlighted);
        paint_nation_label_hoi4(
            &painter,
            display_name,
            pos,
            font_size,
            spacing,
            angle,
            fade,
            highlighted,
        );
        drawn += 1;
    }

    // 3. Major cities (capoluoghi, <= 5 per nation) with red dot & crisp serif font.
    if camera_distance >= GLOBE_CITY_ZOOM_GATE {
        return;
    }
    let Some(world_cities) = cities else {
        return;
    };
    let city_alpha = ((GLOBE_CITY_ZOOM_GATE - camera_distance) / 0.85).clamp(0.32, 0.96);
    let mut city_accepted: Vec<egui::Rect> = Vec::new();
    for city in &world_cities.cities {
        // Declutter: tier 3 minor capitals only appear at close zoom, tier 2 at medium zoom.
        let tier_allowed = match city.tier {
            1 => true,
            2 => camera_distance <= 3.80,
            _ => {
                camera_distance <= 3.25
                    || city.iso_num == player
                    || selected == Some(city.iso_num.as_str())
            }
        };
        if !tier_allowed {
            continue;
        }
        let world = lat_lon_to_vec3(city.lat, city.lon, GLOBE_RADIUS + 0.025);
        if world.normalize_or_zero().dot(cam_dir) <= 0.30 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let city_font = city_label_font(base_font, city.is_capital);
        let width = 12.0 + 0.62 * city_font * city.name.chars().count() as f32;
        let city_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 5.0, pos.y - city_font * 0.6),
            egui::vec2(width, city_font * 1.2),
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

/// Flat-map HOI4 oceans/seas, bold serif country labels stretched across each
/// nation (fading smoothly on close zoom), plus up to 5 major cities per nation.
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
    let wanted = label_candidates_cached(ctx, economies, player, selected, hovered);
    let by_iso = labels_by_iso_cached(ctx, centroids);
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

    // 1. Oceans & Seas (HOI4 italic serif engraved into the sea).
    let mut sea_accepted: Vec<egui::Rect> = Vec::new();
    for sea in WORLD_SEA_LABELS {
        let allowed = match sea.tier {
            1 => true,
            2 => ortho_height <= 195.0,
            _ => ortho_height <= 88.0,
        };
        if !allowed {
            continue;
        }
        let projected = crate::map::flat_project(sea.lon as f64, sea.lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let span_px = sea.span_deg * px_per_deg;
        let min_span = match sea.tier {
            1 => 64.0,
            2 => 44.0,
            _ => 34.0,
        };
        if span_px < min_span {
            continue;
        }
        let (font_size, spacing) = sea_label_style(sea.name, span_px, sea.tier);
        let angle = sea.angle_deg.to_radians();
        let box_rect = label_box_angled(pos, sea.name, font_size, spacing, angle);
        if !wide_label_visible(&rect, block, &box_rect) {
            continue;
        }
        if !label_box_accepted(&mut sea_accepted, box_rect, 8.0) {
            continue;
        }
        let base_alpha = match sea.tier {
            1 => 0.72,
            2 => 0.66,
            _ => 0.62,
        };
        paint_sea_label(
            &painter, sea.name, pos, font_size, spacing, angle, base_alpha,
        );
    }

    // 2. Country names stretched across each nation in bold HOI4 uppercase serif.
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in wanted.iter() {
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
        let display_name = anchor.display_name.as_str();
        let span_px = anchor.major_span * px_per_deg;
        let (font_size, spacing) = country_label_style(display_name, base_font, span_px);
        let label_rect =
            label_box_angled(pos, display_name, font_size, spacing, anchor.label_angle);
        if !wide_label_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let highlighted = is_priority_label(iso, player, selected, hovered);
        let fade = nation_label_fade(ortho_height, highlighted);
        paint_nation_label_hoi4(
            &painter,
            display_name,
            pos,
            font_size,
            spacing,
            anchor.label_angle,
            fade,
            highlighted,
        );
    }

    // 3. Major cities (capoluoghi, strictly <= 5 per nation), red dot + crisp serif font.
    if !province_labels_allowed(ortho_height) {
        return;
    }
    let Some(world_cities) = cities else {
        return;
    };
    let city_alpha = ((PROVINCE_ZOOM_GATE - ortho_height) / 28.0).clamp(0.40, 0.98);
    let mut city_accepted: Vec<egui::Rect> = Vec::new();
    for city in &world_cities.cities {
        // Declutter: minor capitals (tier 3) stay hidden until zoomed in close so
        // continents like Africa aren't crowded with red dots at medium zoom.
        let tier_allowed = match city.tier {
            1 => true,
            2 => ortho_height <= 92.0,
            _ => {
                ortho_height <= 64.0
                    || city.iso_num == player
                    || selected == Some(city.iso_num.as_str())
            }
        };
        if !tier_allowed {
            continue;
        }
        let projected = crate::map::flat_project(city.lon as f64, city.lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let city_font = city_label_font(base_font, city.is_capital);
        let width = 12.0 + 0.62 * city_font * city.name.chars().count() as f32;
        let city_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 5.0, pos.y - city_font * 0.6),
            egui::vec2(width, city_font * 1.2),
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
