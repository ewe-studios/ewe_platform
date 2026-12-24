//! Perceptual font lettering fingerprinting, index packing, and candidate ranking.
//!
//! Measures 36 normalized geometric and ink-density features from binarized text
//! crops and ranks font index candidates by gross width/weight gap plus fitted
//! z-score distance.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use super::metrics::to_gray;
use super::raster::{js_round, resize_bilinear, round_fixed, ImageError, ImageLimits, RgbaImage};

/// Ordered names of the 36 perceptual font fingerprint features.
pub const FEATURE_NAMES: [&str; 36] = [
    "advance",
    "advTall",
    "advX",
    "advCV",
    "gap",
    "xRatio",
    "descRatio",
    "stemW",
    "contrast",
    "serif",
    "roundFrac",
    "densTall",
    "densX",
    "runDensity",
    "vprof0",
    "vprof1",
    "vprof2",
    "vprof3",
    "vprof4",
    "vprof5",
    "vprof6",
    "vprof7",
    "vprof8",
    "vprof9",
    "hrun25",
    "hrun50",
    "hrun75",
    "hrun90",
    "vrun25",
    "vrun50",
    "vrun75",
    "vrun90",
    "colq25",
    "colq75",
    "wq25",
    "wq75",
];

/// Fitted `(standard_deviation, weight)` table aligned with [`FEATURE_NAMES`].
const FITTED_STATS: [(f64, f64); 36] = [
    (0.07648, 0.0), // advance
    (0.25331, 0.0), // advTall
    (0.05144, 1.5), // advX
    (0.08570, 1.0), // advCV
    (0.02668, 1.0), // gap
    (0.02315, 1.0), // xRatio
    (0.17831, 1.0), // descRatio
    (0.01922, 1.0), // stemW
    (0.05969, 3.0), // contrast
    (0.31477, 0.5), // serif
    (0.09341, 1.0), // roundFrac
    (0.05708, 2.0), // densTall
    (0.07666, 0.0), // densX
    (0.18199, 1.0), // runDensity
    (0.01178, 1.0), // vprof0
    (0.01331, 1.0), // vprof1
    (0.02745, 1.0), // vprof2
    (0.03046, 1.0), // vprof3
    (0.01933, 1.0), // vprof4
    (0.01737, 1.0), // vprof5
    (0.03360, 1.0), // vprof6
    (0.03195, 1.0), // vprof7
    (0.03271, 1.0), // vprof8
    (0.02951, 1.0), // vprof9
    (0.01751, 1.0), // hrun25
    (0.02124, 1.0), // hrun50
    (0.04503, 1.0), // hrun75
    (0.06844, 1.0), // hrun90
    (0.01895, 1.0), // vrun25
    (0.02405, 1.0), // vrun50
    (0.06199, 1.0), // vrun75
    (0.09486, 1.0), // vrun90
    (0.02906, 1.0), // colq25
    (0.18204, 1.0), // colq75
    (0.19862, 1.0), // wq25
    (0.09687, 1.0), // wq75
];

/// Derived face width class.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WidthClass {
    Compressed,
    Condensed,
    Normal,
    Wide,
}

/// Derived face weight class.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeightClass {
    Light,
    Regular,
    Medium,
    Bold,
    Black,
}

/// Configurable parameters for [`fingerprint_glyph_image`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontFingerprintConfig {
    /// Minimum cap height in pixels before bilinear upscaling runs (default 24.0).
    pub min_cap: f64,
    /// Minimum segmented big glyphs required to emit a fingerprint (default 3).
    pub min_glyphs: usize,
    /// Whether to isolate the dominant line cluster when multiple lines exist.
    pub isolate: bool,
    /// Maximum upscale multiplier for small-cap lettering (default 4).
    pub max_upscale: u32,
    /// Raster dimension and pixel caps.
    pub limits: ImageLimits,
}

impl Default for FontFingerprintConfig {
    fn default() -> Self {
        Self {
            min_cap: 24.0,
            min_glyphs: 3,
            isolate: true,
            max_upscale: 4,
            limits: ImageLimits::default(),
        }
    }
}

impl FontFingerprintConfig {
    /// Set the minimum segmented glyph count required for a valid fingerprint.
    #[must_use]
    pub const fn with_min_glyphs(mut self, min_glyphs: usize) -> Self {
        self.min_glyphs = min_glyphs;
        self
    }

    /// Enable or disable dominant line-cluster isolation.
    #[must_use]
    pub const fn with_isolate(mut self, isolate: bool) -> Self {
        self.isolate = isolate;
        self
    }

    /// Set the raster dimension and pixel limits.
    #[must_use]
    pub const fn with_limits(mut self, limits: ImageLimits) -> Self {
        self.limits = limits;
        self
    }
}

/// Measured perceptual fingerprint of a lettering crop or rendered specimen.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontFingerprint {
    /// Number of kept text lines in the final measurement.
    pub lines: usize,
    /// Number of segmented big glyphs.
    pub glyphs: usize,
    /// Mean line cap height in original comp pixels, rounded to 1 decimal.
    #[serde(rename = "capHeightPx")]
    pub cap_height_px: f64,
    /// `true` when ink is darker than the ground.
    #[serde(rename = "inkIsDark")]
    pub ink_is_dark: bool,
    /// `true` when bilinear upscaling ran and succeeded.
    pub upsampled: bool,
    /// `true` when a majority of measured lines lack an x-height.
    #[serde(rename = "allCaps")]
    pub all_caps: bool,
    /// Largest dropped line count during dominant-cluster isolation.
    #[serde(rename = "isolatedFrom")]
    pub isolated_from: usize,
    /// Median ink density (`densTall`, else `densX`), or `None` when both are absent.
    pub weight: Option<f64>,
    /// Derived width class from width measures.
    #[serde(rename = "widthClass")]
    pub width_class: WidthClass,
    /// Derived weight class from ink density or stem width.
    #[serde(rename = "weightClass")]
    pub weight_class: WeightClass,
    /// Ordered 36-element feature vector matching [`FEATURE_NAMES`].
    pub features: Vec<Option<f64>>,
}

impl FontFingerprint {
    /// Look up one feature by name from [`FEATURE_NAMES`].
    #[must_use]
    pub fn feature(&self, name: &str) -> Option<f64> {
        let idx = FEATURE_NAMES.iter().position(|&n| n == name)?;
        self.features.get(idx).copied().flatten()
    }

    /// Estimate CSS font size in pixels as `round(cap_height_px / 0.70)`.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Cap height is positive and bounded"
    )]
    #[must_use]
    pub fn estimated_font_size_px(&self) -> u32 {
        1.0_f64.max(js_round(self.cap_height_px / 0.70)) as u32
    }
}

/// One candidate typeface entry inside a [`FontIndex`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontIndexEntry {
    /// Typeface family name.
    pub family: String,
    /// Numeric font weight (for example 400 or 700).
    pub weight: u16,
    /// Font category such as `"sans"`, `"serif"`, or `"mono"`.
    pub category: String,
    /// Whether the face is a variable font.
    pub variable: bool,
    /// Map from bucket key (`"48"`, `"14"`, `"48c"`) to its 36-feature vector.
    pub buckets: BTreeMap<String, Vec<Option<f64>>>,
}

/// Catalog of indexed font fingerprints grouped by size bucket.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontIndex {
    /// Catalog schema version (default 2).
    pub schema: u32,
    /// Available size bucket keys (default `["48", "14", "48c"]`).
    pub sizes: Vec<String>,
    /// Indexed typeface entries in deterministic tie-break order.
    pub entries: Vec<FontIndexEntry>,
}

impl Default for FontIndex {
    fn default() -> Self {
        Self {
            schema: 2,
            sizes: vec!["48".into(), "14".into(), "48c".into()],
            entries: Vec::new(),
        }
    }
}

impl FontIndex {
    /// Select the single size bucket key for `fp` according to routing rules.
    ///
    /// Routes to `"48c"` when `all_caps` and `cap_height_px >= route_cap` and the
    /// index contains an all-caps bucket; to the smallest numeric bucket when
    /// `cap_height_px < route_cap`; otherwise to the largest numeric bucket.
    #[must_use]
    pub fn route_bucket(&self, fp: &FontFingerprint, route_cap: f64) -> Option<String> {
        let mut numeric: Vec<(u32, &str)> = Vec::new();
        let mut caps_key: Option<&str> = None;

        for key in &self.sizes {
            if let Ok(num) = key.parse::<u32>() {
                numeric.push((num, key.as_str()));
            } else if caps_key.is_none() {
                caps_key = Some(key.as_str());
            }
        }
        numeric.sort_by_key(|&(num, _)| num);

        if fp.all_caps && fp.cap_height_px >= route_cap {
            if let Some(ck) = caps_key {
                return Some(ck.to_string());
            }
        }
        if numeric.is_empty() {
            return caps_key.map(ToString::to_string);
        }
        if fp.cap_height_px < route_cap {
            Some(numeric[0].1.to_string())
        } else {
            Some(numeric[numeric.len() - 1].1.to_string())
        }
    }
}

/// Configurable filters and ranking bounds for [`rank_font_candidates`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontRankConfig {
    /// Maximum number of ranked candidates returned (default 25).
    pub limit: usize,
    /// Maximum number of weight entries kept per family (default 2).
    pub per_family: usize,
    /// Minimum cap height in pixels required to rank candidates (default 10.0).
    pub min_rank_cap: f64,
    /// Cap height routing boundary between small and large buckets (default 22.0).
    pub route_cap: f64,
    /// Maximum clipped z-score per feature (default 3.0).
    pub z_clip: f64,
    /// Optional allowed category list (when `Some`, excludes other categories).
    pub categories: Option<Vec<String>>,
    /// Whether to include barcode, dingbat, and decorative effect families.
    pub include_non_text: bool,
}

impl Default for FontRankConfig {
    fn default() -> Self {
        Self {
            limit: 25,
            per_family: 2,
            min_rank_cap: 10.0,
            route_cap: 22.0,
            z_clip: 3.0,
            categories: None,
            include_non_text: false,
        }
    }
}

/// One ranked candidate returned by [`rank_font_candidates`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FontMatchRank {
    /// Candidate typeface family name.
    pub family: String,
    /// Candidate numeric weight.
    pub weight: u16,
    /// Candidate category name.
    pub category: String,
    /// Whether the candidate is a variable font.
    pub variable: bool,
    /// Routed size bucket key used for scoring.
    pub bucket: String,
    /// Computed shape distance (lower is closer).
    pub distance: f64,
}

/// Pack a 36-feature vector into 108 base-36 characters (`___` for missing features).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Quantized value is clamped to 0..=46655 before base-36 encoding"
)]
#[must_use]
pub fn pack_vector(features: &[Option<f64>]) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = String::with_capacity(36 * 3);
    for i in 0..36 {
        match features.get(i).copied().flatten() {
            Some(v) if v.is_finite() => {
                let q = js_round(v * 1000.0).clamp(0.0, 46_655.0) as u32;
                let d0 = (q / (36 * 36)) as usize;
                let d1 = ((q / 36) % 36) as usize;
                let d2 = (q % 36) as usize;
                out.push(char::from(DIGITS[d0]));
                out.push(char::from(DIGITS[d1]));
                out.push(char::from(DIGITS[d2]));
            }
            _ => out.push_str("___"),
        }
    }
    out
}

/// Unpack a base-36 packed feature string into 36 optional feature values.
#[must_use]
pub fn unpack_vector(packed: &str) -> Vec<Option<f64>> {
    let mut features = vec![None; 36];
    let bytes = packed.as_bytes();
    for (i, slot) in features.iter_mut().enumerate() {
        let start = i * 3;
        if start + 3 > bytes.len() {
            break;
        }
        let token = &packed[start..start + 3];
        if token == "___" {
            continue;
        }
        if let Ok(val) = u32::from_str_radix(token, 36) {
            *slot = Some(f64::from(val) / 1000.0);
        }
    }
    features
}

/// Compute shape distance between a measured [`FontFingerprint`] and a candidate vector.
///
/// Combines the gross width and weight log-ratio gaps with the weighted z-score
/// sum over fitted features. Returns `f64::INFINITY` when no comparable features exist.
#[must_use]
pub fn fingerprint_distance(comp: &FontFingerprint, candidate: &[Option<f64>], z_clip: f64) -> f64 {
    let mut d = 0.0_f64;
    let mut wsum = 0.0_f64;
    let get = |slice: &[Option<f64>], idx: usize| slice.get(idx).copied().flatten();

    // Width gross gap: first present key in comp among advX (2), advTall (1), advance (0).
    let width_keys = [2usize, 1, 0];
    if let Some(idx) = width_keys
        .into_iter()
        .find(|&k| get(&comp.features, k).is_some())
    {
        if let (Some(a), Some(b)) = (get(&comp.features, idx), get(candidate, idx)) {
            if a > 0.0 && b > 0.0 {
                let gap = (b / a).ln().abs();
                let z = (gap / 0.12).min(z_clip);
                d += 1.5 * z;
                wsum += 1.5;
            }
        }
    }

    // Weight gross gap: first present key in comp among densTall (11), densX (12), stemW (7).
    let weight_keys = [11usize, 12, 7];
    if let Some(idx) = weight_keys
        .into_iter()
        .find(|&k| get(&comp.features, k).is_some())
    {
        if let (Some(a), Some(b)) = (get(&comp.features, idx), get(candidate, idx)) {
            if a > 0.0 && b > 0.0 {
                let gap = (b / a).ln().abs();
                let z = (gap / 0.12).min(z_clip);
                d += 1.5 * z;
                wsum += 1.5;
            }
        }
    }

    for (idx, &(std_dev, weight)) in FITTED_STATS.iter().enumerate() {
        if weight <= 0.0 {
            continue;
        }
        if let (Some(a), Some(b)) = (get(&comp.features, idx), get(candidate, idx)) {
            let z = ((a - b).abs() / std_dev).min(z_clip);
            d += weight * z;
            wsum += weight;
        }
    }

    if wsum == 0.0 {
        f64::INFINITY
    } else {
        d / wsum
    }
}

/// Rank font candidates from `index` by distance to `fp`.
///
/// Returns an empty list when `fp.cap_height_px < config.min_rank_cap` or no
/// routed bucket exists. Preserves index order on exact distance ties.
#[must_use]
pub fn rank_font_candidates(
    fp: &FontFingerprint,
    index: &FontIndex,
    config: &FontRankConfig,
) -> Vec<FontMatchRank> {
    if fp.cap_height_px < config.min_rank_cap || config.limit == 0 || config.per_family == 0 {
        return Vec::new();
    }
    let Some(bucket) = index.route_bucket(fp, config.route_cap) else {
        return Vec::new();
    };

    let mut scored: Vec<(usize, &FontIndexEntry, f64)> = Vec::new();
    for (ord, entry) in index.entries.iter().enumerate() {
        if let Some(ref allowed) = config.categories {
            if !allowed
                .iter()
                .any(|c| c.eq_ignore_ascii_case(&entry.category))
            {
                continue;
            }
        }
        if !config.include_non_text && is_non_text_family(&entry.family) {
            continue;
        }
        let Some(candidate_vec) = entry.buckets.get(&bucket) else {
            continue;
        };
        let dist = fingerprint_distance(fp, candidate_vec, config.z_clip);
        if dist.is_finite() {
            scored.push((ord, entry, dist));
        }
    }

    // Stable sort by distance alone; ties keep original index order.
    scored.sort_by(|a, b| a.2.total_cmp(&b.2).then_with(|| a.0.cmp(&b.0)));

    let mut family_counts: HashMap<&str, usize> = HashMap::new();
    let mut ranked = Vec::new();
    for (_, entry, dist) in scored {
        let count = family_counts.entry(entry.family.as_str()).or_insert(0);
        if *count >= config.per_family {
            continue;
        }
        *count += 1;
        ranked.push(FontMatchRank {
            family: entry.family.clone(),
            weight: entry.weight,
            category: entry.category.clone(),
            variable: entry.variable,
            bucket: bucket.clone(),
            distance: round_fixed(dist, 4),
        });
        if ranked.len() >= config.limit {
            break;
        }
    }
    ranked
}

/// Filter out barcode, redacted, dingbat, and decorative effect families.
#[must_use]
pub fn is_non_text_family(family: &str) -> bool {
    let lower = family.to_ascii_lowercase();
    let blocked_substrings = [
        "barcode",
        "redacted",
        "libre barcode",
        "flow circular",
        "flow block",
        "flow rounded",
        "dingbat",
        "dings",
        "symbols",
        "noto emoji",
        "noto color emoji",
        "bungee shade",
        "bungee outline",
        "bungee hairline",
        "bungee inline",
        "rubik glitch",
        "rubik pixels",
        "rubik puddles",
        "rubik vinyl",
        "rubik wet paint",
        "rubik bubbles",
        "rubik burned",
        "rubik beastly",
        "rubik moonrocks",
        "rubik marker hatch",
        "rubik maze",
        "rubik gem",
        "rubik iso",
        "rubik doodle",
        "rubik lines",
        "rubik broken fax",
        "material icons",
        "material symbols",
        "yarndings",
    ];
    blocked_substrings.iter().any(|pat| lower.contains(pat))
}

/// Extract a perceptual [`FontFingerprint`] from a text or glyph RGBA image.
///
/// Returns `Ok(None)` when the image holds no separable lettering meeting
/// `config.min_glyphs`.
///
/// # Errors
/// Returns [`ImageError`] when `img` fails validation or upscaling exceeds `config.limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Upscale factor is bounded by config.max_upscale"
)]
pub fn fingerprint_glyph_image(
    img: &RgbaImage,
    config: &FontFingerprintConfig,
) -> Result<Option<FontFingerprint>, ImageError> {
    img.validate(&config.limits)?;
    let Some((first_fp, first_raw_cap, first_dropped)) = measure_once(img, config) else {
        return Ok(None);
    };

    if first_raw_cap >= 4.0 && first_raw_cap < config.min_cap && config.max_upscale > 1 {
        let scale = (config.min_cap / first_raw_cap)
            .ceil()
            .clamp(2.0, f64::from(config.max_upscale)) as u32;
        let up_w = img.width.saturating_mul(scale);
        let up_h = img.height.saturating_mul(scale);
        if let Ok(upscaled) = resize_bilinear(img, up_w, up_h, &config.limits) {
            if let Some((mut second_fp, second_raw_cap, second_dropped)) =
                measure_once(&upscaled, config)
            {
                second_fp.cap_height_px = round_fixed(second_raw_cap / f64::from(scale), 1);
                second_fp.upsampled = true;
                second_fp.isolated_from = first_dropped.max(second_dropped);
                return Ok(Some(second_fp));
            }
        }
    }

    Ok(Some(first_fp))
}

// ---------------------------------------------------------------------------
// Internal binarization, line detection, segmentation, and 36-feature extraction
// ---------------------------------------------------------------------------

struct BinaryImage {
    width: usize,
    height: usize,
    ink_is_dark: bool,
    ink: Vec<u8>,
    cov: Vec<f32>,
}

#[derive(Clone)]
struct LineSpan {
    y0: usize,
    y1: usize,
    x_l: usize,
    x_r: usize,
    mass: usize,
}

#[derive(Clone)]
struct LineMetrics {
    line: LineSpan,
    base: usize,
    base_f: f64,
    cap: f64,
    tol: f64,
    xh: Option<f64>,
    desc_ratio: Option<f64>,
    col_heights: Vec<f64>,
}

struct GlyphRun {
    x0: usize,
    x1: usize,
    top: usize,
    bot: usize,
    area: f64,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Otsu 256-bin histogram operates on clamped 0..=255 luma values"
)]
fn binarize(img: &RgbaImage) -> BinaryImage {
    let gray = to_gray(img);
    let w = gray.width as usize;
    let h = gray.height as usize;
    let total = w * h;
    let mut hist = [0_u64; 256];
    for &v in &gray.data {
        let bin = js_round(f64::from(v)).clamp(0.0, 255.0) as usize;
        hist[bin] += 1;
    }

    let total_f = total as f64;
    let sum_all: f64 = hist
        .iter()
        .enumerate()
        .map(|(i, &c)| i as f64 * c as f64)
        .sum();

    let mut sum_b = 0.0_f64;
    let mut w_b = 0.0_f64;
    let mut best_var = -1.0_f64;
    let mut threshold = 128_usize;

    for (t, &count) in hist.iter().enumerate() {
        w_b += count as f64;
        if w_b == 0.0 {
            continue;
        }
        let w_f = total_f - w_b;
        if w_f == 0.0 {
            break;
        }
        sum_b += t as f64 * count as f64;
        let mean_b = sum_b / w_b;
        let mean_f = (sum_all - sum_b) / w_f;
        let between = w_b * w_f * (mean_b - mean_f).powi(2);
        if between > best_var {
            best_var = between;
            threshold = t;
        }
    }

    let mut thr_f = threshold as f64;
    let mut dark_count = gray.data.iter().filter(|&&v| f64::from(v) < thr_f).count();
    if dark_count == 0 {
        thr_f += 1.0;
        dark_count = gray.data.iter().filter(|&&v| f64::from(v) < thr_f).count();
    }
    let ink_is_dark = dark_count <= total / 2;

    let mut ink = vec![0_u8; total];
    let mut ink_sum = 0.0_f64;
    let mut ink_n = 0.0_f64;
    let mut bg_sum = 0.0_f64;
    let mut bg_n = 0.0_f64;

    for (i, &v_f32) in gray.data.iter().enumerate() {
        let v = f64::from(v_f32);
        let is_ink = if ink_is_dark { v < thr_f } else { v >= thr_f };
        if is_ink {
            ink[i] = 1;
            ink_sum += v;
            ink_n += 1.0;
        } else {
            bg_sum += v;
            bg_n += 1.0;
        }
    }

    let ink_level = if ink_n > 0.0 {
        ink_sum / ink_n
    } else if ink_is_dark {
        0.0
    } else {
        255.0
    };
    let ground_level = if bg_n > 0.0 {
        bg_sum / bg_n
    } else if ink_is_dark {
        255.0
    } else {
        0.0
    };
    let denom = if (ground_level - ink_level).abs() < 1e-9 {
        1.0
    } else {
        ground_level - ink_level
    };

    let cov = gray
        .data
        .iter()
        .map(|&v| ((ground_level - f64::from(v)) / denom).clamp(0.0, 1.0) as f32)
        .collect();

    BinaryImage {
        width: w,
        height: h,
        ink_is_dark,
        ink,
        cov,
    }
}

#[allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "Row and column ink counts follow specification line-splitting rules"
)]
fn find_lines(bin: &BinaryImage) -> Vec<LineSpan> {
    let w = bin.width;
    let h = bin.height;
    if w == 0 || h < 4 {
        return Vec::new();
    }

    let mut usable = vec![false; w];
    let mut any_usable = false;
    let col_cap = 0.85 * h as f64;
    for x in 0..w {
        let mut count = 0usize;
        for y in 0..h {
            count += usize::from(bin.ink[y * w + x]);
        }
        if (count as f64) < col_cap {
            usable[x] = true;
            any_usable = true;
        }
    }
    if !any_usable {
        return Vec::new();
    }

    let mut row_ink = vec![0usize; h];
    for (y, slot) in row_ink.iter_mut().enumerate() {
        let row = y * w;
        let mut sum = 0usize;
        for (x, &is_usable) in usable.iter().enumerate() {
            if is_usable {
                sum += usize::from(bin.ink[row + x]);
            }
        }
        *slot = sum;
    }

    let row_floor = 1.0_f64.max(w as f64 * 0.004);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut y = 0;
    while y < h {
        if row_ink[y] as f64 > row_floor {
            let start = y;
            while y < h
                && (row_ink[y] as f64 > row_floor
                    || (y + 1 < h && row_ink[y + 1] as f64 > row_floor))
            {
                y += 1;
            }
            if y - start >= 4 {
                runs.push((start, y));
            }
        } else {
            y += 1;
        }
    }

    let mut pieces: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (run_idx, &(ry0, ry1)) in runs.iter().enumerate() {
        let peak = row_ink[ry0..ry1].iter().copied().max().unwrap_or(0) as f64;
        let valley_thr = peak * 0.15;
        let mut cur_start = ry0;
        let mut row = ry0;
        while row < ry1 {
            if (row_ink[row] as f64) < valley_thr {
                let v_start = row;
                while row < ry1 && (row_ink[row] as f64) < valley_thr {
                    row += 1;
                }
                if row - v_start >= 3 && v_start - cur_start >= 4 {
                    let mass: usize = row_ink[cur_start..v_start].iter().sum();
                    pieces.push((cur_start, v_start, mass, run_idx));
                    cur_start = row;
                }
            } else {
                row += 1;
            }
        }
        if ry1 - cur_start >= 4 {
            let mass: usize = row_ink[cur_start..ry1].iter().sum();
            pieces.push((cur_start, ry1, mass, run_idx));
        }
    }

    let mass_max = pieces.iter().map(|p| p.2).max().unwrap_or(0) as f64;
    if mass_max == 0.0 {
        return Vec::new();
    }
    let mut real: Vec<(usize, usize, usize, usize)> = pieces
        .into_iter()
        .filter(|p| p.2 as f64 >= mass_max * 0.05)
        .collect();

    if real.len() >= 3 {
        let mut heights: Vec<usize> = real.iter().map(|p| p.1 - p.0).collect();
        heights.sort_unstable();
        let med_h = heights[heights.len() / 2];
        real.retain(|p| p.1 - p.0 <= med_h * 3);
    }

    let max_mass = real.iter().map(|p| p.2).max().unwrap_or(0) as f64;
    let mut kept: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut idx = 0;
    while idx < real.len() {
        let cur = real[idx];
        if cur.2 as f64 >= max_mass * 0.3 {
            kept.push(cur);
            idx += 1;
        } else if idx + 1 < real.len()
            && real[idx + 1].3 == cur.3
            && real[idx + 1].2 as f64 >= max_mass * 0.3
            && (cur.1 - cur.0) as f64 <= 0.5 * (real[idx + 1].1 - real[idx + 1].0) as f64
        {
            let next = real[idx + 1];
            kept.push((cur.0, next.1, cur.2 + next.2, next.3));
            idx += 2;
        } else {
            idx += 1;
        }
    }

    kept.into_iter()
        .filter_map(|(y0, y1, mass, _)| {
            let (mut x_l, mut x_r) = (w, 0usize);
            for x in 0..w {
                if !usable[x] {
                    continue;
                }
                if (y0..y1).any(|r| bin.ink[r * w + x] != 0) {
                    x_l = x_l.min(x);
                    x_r = x_r.max(x + 1);
                }
            }
            (x_r > x_l).then_some(LineSpan {
                y0,
                y1,
                x_l,
                x_r,
                mass,
            })
        })
        .collect()
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Percentile indices are clamped to valid slice indices"
)]
fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let idx = ((p * sorted.len() as f64).floor() as usize).min(sorted.len() - 1);
    Some(sorted[idx])
}

fn median(vals: &[f64]) -> Option<f64> {
    if vals.is_empty() {
        return None;
    }
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    let mid = s.len() / 2;
    if s.len() % 2 == 1 {
        Some(s[mid])
    } else {
        Some(f64::midpoint(s[mid - 1], s[mid]))
    }
}

fn mode_of(vals: &[f64], tol: f64) -> Option<(f64, usize)> {
    if vals.is_empty() {
        return None;
    }
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    let mut j = 0usize;
    let mut best_c = 0usize;
    let mut best_v = 0.0_f64;
    for i in 0..s.len() {
        while s[i] - s[j] > tol {
            j += 1;
        }
        let c = i - j + 1;
        if c > best_c {
            best_c = c;
            best_v = f64::midpoint(s[i], s[j]);
        }
    }
    Some((best_v, best_c))
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Column geometry and quantiles operate on bounded pixel rows"
)]
fn line_metrics(bin: &BinaryImage, line: &LineSpan) -> Option<LineMetrics> {
    let w = bin.width;
    let mut cols: Vec<(f64, f64)> = Vec::new();

    for x in line.x_l..line.x_r {
        let mut first: Option<usize> = None;
        let mut last: Option<usize> = None;
        for y in line.y0..line.y1 {
            if bin.ink[y * w + x] != 0 {
                if first.is_none() {
                    first = Some(y);
                }
                last = Some(y);
            }
        }
        if let (Some(t), Some(b)) = (first, last) {
            let top = if t > 0 {
                t as f64 - f64::from(bin.cov[(t - 1) * w + x])
            } else {
                t as f64
            };
            let bot = if b + 1 < bin.height {
                (b + 1) as f64 + f64::from(bin.cov[(b + 1) * w + x])
            } else {
                (b + 1) as f64
            };
            cols.push((top, bot));
        }
    }

    if cols.len() < 8 {
        return None;
    }

    let mut rough_hs: Vec<f64> = cols.iter().map(|&(t, b)| b - t).collect();
    rough_hs.sort_by(f64::total_cmp);
    let rough_h = percentile(&rough_hs, 0.90)?;
    let tol = 1.0_f64.max(js_round(rough_h * 0.04));

    let bots: Vec<f64> = cols.iter().map(|&(_, b)| b).collect();
    let (base_f, _) = mode_of(&bots, tol)?;
    let base = (js_round(base_f) as usize).clamp(line.y0 + 1, bin.height);

    let mut heights: Vec<f64> = cols
        .iter()
        .filter_map(|&(t, b)| {
            let h = base_f - t;
            (b <= base_f + tol * 1.5 && h > 0.0).then_some(h)
        })
        .collect();
    if heights.len() < 8 {
        return None;
    }
    heights.sort_by(f64::total_cmp);
    let h_max = percentile(&heights, 0.995)?;
    let top_cluster: Vec<f64> = heights
        .iter()
        .copied()
        .filter(|&h| h >= 0.94 * h_max)
        .collect();
    let cap = median(&top_cluster)?;
    if cap < 4.0 {
        return None;
    }

    let low_heights: Vec<f64> = heights
        .iter()
        .copied()
        .filter(|&h| h >= 0.3 * cap && h <= 0.86 * cap)
        .collect();
    let min_low = (6.0_f64).max(heights.len() as f64 * 0.12) as usize;
    let xh = if low_heights.len() >= min_low {
        mode_of(&low_heights, tol).and_then(|(v, n)| {
            let min_mode = (4.0_f64).max(low_heights.len() as f64 * 0.25) as usize;
            (n >= min_mode).then_some(v)
        })
    } else {
        None
    };

    let mut desc_cols: Vec<f64> = cols
        .iter()
        .filter_map(|&(t, b)| {
            (b > base_f + tol * 1.5 && t < base_f - 0.3 * cap).then_some((b - base_f) / cap)
        })
        .collect();
    let desc_ratio = if desc_cols.len() >= 4 {
        desc_cols.sort_by(f64::total_cmp);
        percentile(&desc_cols, 0.90)
    } else {
        None
    };

    Some(LineMetrics {
        line: line.clone(),
        base,
        base_f,
        cap,
        tol,
        xh,
        desc_ratio,
        col_heights: heights,
    })
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Band coordinates are clamped to valid row indices"
)]
fn segment_line(bin: &BinaryImage, lm: &LineMetrics) -> Vec<GlyphRun> {
    let w = bin.width;
    let band_h = lm.xh.unwrap_or(0.6 * lm.cap);
    let band_top = (js_round(lm.base as f64 - band_h) as usize)
        .max(lm.line.y0)
        .min(lm.base);
    let mut runs = Vec::new();

    let mut x = lm.line.x_l;
    while x < lm.line.x_r {
        let has_ink = (band_top..lm.base).any(|y| bin.ink[y * w + x] != 0);
        if !has_ink {
            x += 1;
            continue;
        }
        let x0 = x;
        while x < lm.line.x_r && (band_top..lm.base).any(|y| bin.ink[y * w + x] != 0) {
            x += 1;
        }
        let x1 = x;
        let mut top = lm.line.y1;
        let mut bot = lm.line.y0;
        let mut area = 0.0_f64;
        for y in lm.line.y0..lm.line.y1 {
            let row = y * w;
            for cx in x0..x1 {
                area += f64::from(bin.cov[row + cx]);
                if bin.ink[row + cx] != 0 {
                    top = top.min(y);
                    bot = bot.max(y + 1);
                }
            }
        }
        if bot > top {
            runs.push(GlyphRun {
                x0,
                x1,
                top,
                bot,
                area,
            });
        }
    }
    runs
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "Isolation x-range bounds are clamped to image width"
)]
fn isolate_dominant(
    bin: &BinaryImage,
    lines: &[LineSpan],
) -> Option<(BinaryImage, Vec<LineSpan>, usize)> {
    struct Cluster {
        cap: f64,
        mass: usize,
        indices: Vec<usize>,
    }

    let mut measured: Vec<LineMetrics> =
        lines.iter().filter_map(|l| line_metrics(bin, l)).collect();
    if measured.len() <= 1 {
        return None;
    }
    measured.sort_by(|a, b| b.cap.total_cmp(&a.cap));

    let mut clusters: Vec<Cluster> = Vec::new();
    for (idx, lm) in measured.iter().enumerate() {
        if let Some(c) = clusters
            .iter_mut()
            .find(|c| (lm.cap - c.cap).abs() <= c.cap * 0.28)
        {
            c.mass += lm.line.mass;
            c.indices.push(idx);
        } else {
            clusters.push(Cluster {
                cap: lm.cap,
                mass: lm.line.mass,
                indices: vec![idx],
            });
        }
    }

    clusters.sort_by(|a, b| {
        (b.indices.len() >= 3)
            .cmp(&(a.indices.len() >= 3))
            .then_with(|| b.mass.cmp(&a.mass))
            .then_with(|| b.cap.total_cmp(&a.cap))
    });

    let best = clusters.first()?;
    let keep_lms: Vec<&LineMetrics> = best.indices.iter().map(|&i| &measured[i]).collect();
    let dropped = measured.len().saturating_sub(keep_lms.len());

    let w = bin.width;
    let mut x0 = w;
    let mut x1 = 0usize;
    let mut cap_max = 0.0_f64;

    for lm in &keep_lms {
        cap_max = cap_max.max(lm.cap);
        let band_top = (js_round(lm.base as f64 - 0.75 * lm.cap) as usize)
            .max(lm.line.y0)
            .min(lm.base);
        for x in lm.line.x_l..lm.line.x_r {
            let in_band = (band_top..lm.base).any(|y| bin.ink[y * w + x] != 0);
            if !in_band {
                continue;
            }
            let mut best_run = 0usize;
            let mut cur_run = 0usize;
            for y in lm.line.y0..lm.line.y1 {
                if bin.ink[y * w + x] != 0 {
                    cur_run += 1;
                    best_run = best_run.max(cur_run);
                } else {
                    cur_run = 0;
                }
            }
            if best_run as f64 >= 0.5 * lm.cap {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
            }
        }
    }

    if x1 <= x0 {
        return None;
    }

    let pad = js_round(0.5 * cap_max) as usize;
    x0 = x0.saturating_sub(pad);
    x1 = (x1 + pad).min(w);

    if dropped == 0 && (x1 - x0) as f64 >= w as f64 * 0.9 {
        return None;
    }

    let mut masked_ink = vec![0_u8; bin.ink.len()];
    let mut masked_cov = vec![0.0_f32; bin.cov.len()];
    let mut kept_lines = Vec::with_capacity(keep_lms.len());

    for lm in keep_lms {
        let mut line = lm.line.clone();
        line.x_l = line.x_l.max(x0);
        line.x_r = line.x_r.min(x1);
        for y in line.y0..line.y1 {
            let row = y * w;
            masked_ink[row + x0..row + x1].copy_from_slice(&bin.ink[row + x0..row + x1]);
            masked_cov[row + x0..row + x1].copy_from_slice(&bin.cov[row + x0..row + x1]);
        }
        kept_lines.push(line);
    }

    Some((
        BinaryImage {
            width: bin.width,
            height: bin.height,
            ink_is_dark: bin.ink_is_dark,
            ink: masked_ink,
            cov: masked_cov,
        },
        kept_lines,
        dropped,
    ))
}

#[allow(
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "36-feature fingerprint extraction closely mirrors specification formulas"
)]
fn measure_once(
    img: &RgbaImage,
    config: &FontFingerprintConfig,
) -> Option<(FontFingerprint, f64, usize)> {
    let mut bin = binarize(img);
    let mut lines = find_lines(&bin);
    if lines.is_empty() {
        return None;
    }

    let mut dropped = 0usize;
    if config.isolate && lines.len() > 1 {
        if let Some((iso_bin, iso_lines, drop_count)) = isolate_dominant(&bin, &lines) {
            bin = iso_bin;
            lines = iso_lines;
            dropped = drop_count;
        }
    }

    let mut lms: Vec<LineMetrics> = lines.iter().filter_map(|l| line_metrics(&bin, l)).collect();
    if lms.is_empty() {
        return None;
    }

    let xh_count = lms.iter().filter(|lm| lm.xh.is_some()).count();
    if lms.len() >= 2 && xh_count * 2 <= lms.len() {
        for lm in &mut lms {
            lm.xh = None;
        }
    }

    let cap_n = lms.len();
    let mean_cap = lms.iter().map(|lm| lm.cap).sum::<f64>() / cap_n as f64;
    let all_caps_lines = lms.iter().filter(|lm| lm.xh.is_none()).count();
    let all_caps = all_caps_lines * 2 > cap_n;

    let mut glyph_count = 0usize;
    let mut adv_base = Vec::new();
    let mut adv_tall = Vec::new();
    let mut adv_x = Vec::new();
    let mut gaps = Vec::new();
    let mut x_ratios = Vec::new();
    let mut desc_ratios = Vec::new();
    let mut stem_ws = Vec::new();
    let mut thin_ws = Vec::new();
    let mut serifs = Vec::new();
    let mut round_flags = Vec::new();
    let mut dens_tall = Vec::new();
    let mut dens_x = Vec::new();
    let mut run_densities = Vec::new();
    let mut vprof = [0.0_f64; 10];
    let mut hruns = Vec::new();
    let mut vruns = Vec::new();
    let mut col_qs = Vec::new();
    let mut w_qs = Vec::new();

    let w = bin.width;
    let h_len = |y: usize, x0: usize, x1: usize| -> f64 {
        let mut len = (x1 - x0) as f64;
        if x0 > 0 {
            len += f64::from(bin.cov[y * w + (x0 - 1)]);
        }
        if x1 < w {
            len += f64::from(bin.cov[y * w + x1]);
        }
        len
    };
    let v_len = |x: usize, y0: usize, y1: usize| -> f64 {
        let mut len = (y1 - y0) as f64;
        if y0 > 0 {
            len += f64::from(bin.cov[(y0 - 1) * w + x]);
        }
        if y1 < bin.height {
            len += f64::from(bin.cov[y1 * w + x]);
        }
        len
    };

    for lm in &lms {
        let cap = lm.cap;
        if let Some(xh) = lm.xh {
            x_ratios.push(xh / cap);
        }
        if let Some(dr) = lm.desc_ratio {
            desc_ratios.push(dr);
        }
        for &ch in &lm.col_heights {
            col_qs.push(ch / cap);
        }

        let runs = segment_line(&bin, lm);
        let big: Vec<&GlyphRun> = runs
            .iter()
            .filter(|g| {
                let gw = (g.x1 - g.x0) as f64;
                let gh = lm.base as f64 - g.top as f64;
                gw >= 0.12 * cap && gh >= 0.3 * cap
            })
            .collect();
        glyph_count += big.len();

        for pair in big.windows(2) {
            let g_gap = pair[1].x0 as f64 - pair[0].x1 as f64;
            if g_gap >= 0.0 && g_gap < 0.6 * cap {
                gaps.push(g_gap / cap);
            }
        }

        for g in &big {
            let gw = (g.x1 - g.x0) as f64;
            let gh = (g.bot - g.top) as f64;
            let on_base = (g.bot as f64 - lm.base_f).abs() <= 1.5 * lm.tol;
            let above_base = lm.base as f64 - g.top as f64;
            let is_cap = above_base >= 0.88 * cap;
            let is_x = lm
                .xh
                .is_some_and(|xh| (above_base - xh).abs() <= (1.5 * lm.tol).max(0.05 * cap));

            if on_base {
                adv_base.push(gw / cap);
                w_qs.push(gw / cap);
                let round_flag = if above_base > 0.0 && gw / above_base > 0.9 {
                    1.0
                } else {
                    0.0
                };
                round_flags.push(round_flag);
            }
            if is_cap {
                adv_tall.push(gw / cap);
                if gw * gh > 0.0 {
                    dens_tall.push(g.area / (gw * gh));
                }
            }
            if is_x {
                adv_x.push(gw / cap);
                if gw * gh > 0.0 {
                    dens_x.push(g.area / (gw * gh));
                }
            }
        }

        let x_top = lm
            .xh
            .map_or(lm.base as f64 - 0.55 * cap, |xh| lm.base as f64 - xh);
        let band_top = (js_round(x_top + 0.2 * (lm.base as f64 - x_top)) as usize)
            .max(lm.line.y0)
            .min(lm.base);
        let band_bot = (js_round(lm.base as f64 - 0.2 * (lm.base as f64 - x_top)) as usize)
            .max(band_top)
            .min(lm.base);

        let mut run_count = 0usize;
        let mut run_rows = 0usize;
        for y in band_top..band_bot {
            run_rows += 1;
            let mut x = lm.line.x_l;
            while x < lm.line.x_r {
                if bin.ink[y * w + x] != 0 {
                    let s = x;
                    while x < lm.line.x_r && bin.ink[y * w + x] != 0 {
                        x += 1;
                    }
                    run_count += 1;
                    let len = h_len(y, s, x);
                    if len < 0.5 * cap {
                        stem_ws.push(len / cap);
                    }
                } else {
                    x += 1;
                }
            }
        }
        let span_w = (lm.line.x_r - lm.line.x_l) as f64;
        if run_rows > 0 && span_w > 0.0 {
            run_densities.push((run_count as f64 / run_rows as f64) / (span_w / cap));
        }

        // Horizontal runs over cap band.
        let cap_top = (js_round(lm.base as f64 - cap) as usize)
            .max(lm.line.y0)
            .min(lm.base);
        for y in cap_top..lm.base {
            let mut x = lm.line.x_l;
            while x < lm.line.x_r {
                if bin.ink[y * w + x] != 0 {
                    let s = x;
                    while x < lm.line.x_r && bin.ink[y * w + x] != 0 {
                        x += 1;
                    }
                    hruns.push(h_len(y, s, x) / cap);
                } else {
                    x += 1;
                }
            }
        }

        // Vertical runs over full line height.
        for x in lm.line.x_l..lm.line.x_r {
            let mut y = lm.line.y0;
            while y < lm.line.y1 {
                if bin.ink[y * w + x] != 0 {
                    let s = y;
                    while y < lm.line.y1 && bin.ink[y * w + x] != 0 {
                        y += 1;
                    }
                    let len = v_len(x, s, y);
                    vruns.push(len / cap);
                    if len < 0.35 * cap {
                        thin_ws.push(len / cap);
                    }
                } else {
                    y += 1;
                }
            }
        }

        // Vertical ink profile (10 bins).
        for y in lm.line.y0..lm.line.y1 {
            let u = (lm.base as f64 - y as f64 - 0.5) / cap;
            let bin_f = ((u + 0.35) / 1.4 * 10.0).floor();
            if (0.0..10.0).contains(&bin_f) {
                let b_idx = bin_f as usize;
                let row_sum: usize = (lm.line.x_l..lm.line.x_r)
                    .map(|x| usize::from(bin.ink[y * w + x]))
                    .sum();
                vprof[b_idx] += row_sum as f64;
            }
        }

        // Serif foot-to-mid stem width sampling.
        let y_mid = (js_round(lm.base as f64 - 0.4 * cap) as usize)
            .max(lm.line.y0)
            .min(lm.base.saturating_sub(1));
        let y_hi = (js_round(lm.base as f64 - 0.18 * cap) as usize)
            .max(lm.line.y0)
            .min(lm.base.saturating_sub(1));
        let foot_off = (js_round(0.04 * cap) as usize).max(1);
        let y_foot = lm.base.saturating_sub(foot_off).max(lm.line.y0);
        let base_row = lm.base.saturating_sub(1);

        let h_width_at = |row_y: usize, cx: usize| -> f64 {
            if bin.ink[row_y * w + cx] == 0 {
                return 0.0;
            }
            let mut l = cx;
            while l > lm.line.x_l && bin.ink[row_y * w + (l - 1)] != 0 {
                l -= 1;
            }
            let mut r = cx + 1;
            while r < lm.line.x_r && bin.ink[row_y * w + r] != 0 {
                r += 1;
            }
            h_len(row_y, l, r)
        };

        let mut sx = lm.line.x_l;
        while sx < lm.line.x_r {
            if bin.ink[base_row * w + sx] == 0 {
                sx += 1;
                continue;
            }
            let mut yy = base_row;
            while yy > lm.line.y0 && bin.ink[(yy - 1) * w + sx] != 0 {
                yy -= 1;
            }
            if yy > y_mid {
                sx += 1;
                continue;
            }
            let x0 = sx;
            while sx < lm.line.x_r
                && bin.ink[base_row * w + sx] != 0
                && bin.ink[y_mid * w + sx] != 0
            {
                sx += 1;
            }
            let xc = (js_round((x0 + sx.saturating_sub(1)) as f64 / 2.0) as usize)
                .min(lm.line.x_r.saturating_sub(1));
            let w_mid = h_width_at(y_mid, xc);
            let w_hi = h_width_at(y_hi, xc);
            let w_foot = h_width_at(y_foot, xc);
            if w_mid > 0.0 && w_mid < 0.5 * cap {
                let hi_ratio = w_hi / w_mid;
                if (0.7..=1.3).contains(&hi_ratio) {
                    serifs.push(w_foot / w_mid);
                }
            }
        }
    }

    if glyph_count < config.min_glyphs {
        return None;
    }

    let advance = median(&adv_base);
    let adv_tall_m = median(&adv_tall);
    let adv_x_m = median(&adv_x);
    let adv_cv = if adv_base.len() > 3 {
        advance.and_then(|med| {
            if med == 0.0 {
                return None;
            }
            let var =
                adv_base.iter().map(|&v| (v - med).powi(2)).sum::<f64>() / adv_base.len() as f64;
            Some(var.sqrt() / med)
        })
    } else {
        None
    };
    let gap = Some(median(&gaps).unwrap_or(0.0));
    let x_ratio = median(&x_ratios);
    let desc_ratio = median(&desc_ratios);
    let stem_w = median(&stem_ws);
    let thin_w = median(&thin_ws);
    let contrast = match (stem_w, thin_w) {
        (Some(s), Some(t)) if t > 0.0 => Some(s / t),
        _ => None,
    };
    let serif = if serifs.len() >= 3 {
        median(&serifs)
    } else {
        None
    };
    let round_frac = if round_flags.is_empty() {
        None
    } else {
        Some(round_flags.iter().sum::<f64>() / round_flags.len() as f64)
    };
    let dens_tall_m = median(&dens_tall);
    let dens_x_m = median(&dens_x);
    let run_density = median(&run_densities);

    let vprof_sum: f64 = vprof.iter().sum();
    let vprof_denom = if vprof_sum == 0.0 { 1.0 } else { vprof_sum };

    hruns.sort_by(f64::total_cmp);
    vruns.sort_by(f64::total_cmp);
    col_qs.sort_by(f64::total_cmp);
    w_qs.sort_by(f64::total_cmp);

    let r4 = |v: Option<f64>| v.map(|x| round_fixed(x, 4));
    let features: [Option<f64>; 36] = [
        r4(advance),
        r4(adv_tall_m),
        r4(adv_x_m),
        r4(adv_cv),
        r4(gap),
        r4(x_ratio),
        r4(desc_ratio),
        r4(stem_w),
        r4(contrast),
        r4(serif),
        r4(round_frac),
        r4(dens_tall_m),
        r4(dens_x_m),
        r4(run_density),
        Some(round_fixed(vprof[0] / vprof_denom, 4)),
        Some(round_fixed(vprof[1] / vprof_denom, 4)),
        Some(round_fixed(vprof[2] / vprof_denom, 4)),
        Some(round_fixed(vprof[3] / vprof_denom, 4)),
        Some(round_fixed(vprof[4] / vprof_denom, 4)),
        Some(round_fixed(vprof[5] / vprof_denom, 4)),
        Some(round_fixed(vprof[6] / vprof_denom, 4)),
        Some(round_fixed(vprof[7] / vprof_denom, 4)),
        Some(round_fixed(vprof[8] / vprof_denom, 4)),
        Some(round_fixed(vprof[9] / vprof_denom, 4)),
        r4(percentile(&hruns, 0.25)),
        r4(percentile(&hruns, 0.50)),
        r4(percentile(&hruns, 0.75)),
        r4(percentile(&hruns, 0.90)),
        r4(percentile(&vruns, 0.25)),
        r4(percentile(&vruns, 0.50)),
        r4(percentile(&vruns, 0.75)),
        r4(percentile(&vruns, 0.90)),
        r4(percentile(&col_qs, 0.25)),
        r4(percentile(&col_qs, 0.75)),
        r4(percentile(&w_qs, 0.25)),
        r4(percentile(&w_qs, 0.75)),
    ];

    let weight = r4(dens_tall_m.or(dens_x_m));
    let width_class = classify_width(&features);
    let weight_class = classify_weight(&features, weight);

    Some((
        FontFingerprint {
            lines: lines.len(),
            glyphs: glyph_count,
            cap_height_px: round_fixed(mean_cap, 1),
            ink_is_dark: bin.ink_is_dark,
            upsampled: false,
            all_caps,
            isolated_from: dropped,
            weight,
            width_class,
            weight_class,
            features: features.to_vec(),
        },
        mean_cap,
        dropped,
    ))
}

fn classify_width(features: &[Option<f64>; 36]) -> WidthClass {
    // Order: advX (2), advTall (1), advance (0).
    let (is_tall, value) = if let Some(v) = features[2] {
        (false, v)
    } else if let Some(v) = features[1] {
        (true, v)
    } else if let Some(v) = features[0] {
        (false, v)
    } else {
        return WidthClass::Normal;
    };

    if is_tall {
        if value < 0.45 {
            WidthClass::Compressed
        } else if value < 0.61 {
            WidthClass::Condensed
        } else if value < 0.78 {
            WidthClass::Normal
        } else {
            WidthClass::Wide
        }
    } else if value < 0.42 {
        WidthClass::Compressed
    } else if value < 0.585 {
        WidthClass::Condensed
    } else if value < 0.72 {
        WidthClass::Normal
    } else {
        WidthClass::Wide
    }
}

fn classify_weight(features: &[Option<f64>; 36], weight: Option<f64>) -> WeightClass {
    // Order: densTall (11), densX (12), stemW (7), weight.
    let (is_stem, value) = if let Some(v) = features[11] {
        (false, v)
    } else if let Some(v) = features[12] {
        (false, v)
    } else if let Some(v) = features[7] {
        (true, v)
    } else if let Some(v) = weight {
        (false, v)
    } else {
        return WeightClass::Regular;
    };

    if is_stem {
        if value < 0.105 {
            WeightClass::Light
        } else if value < 0.165 {
            WeightClass::Regular
        } else if value < 0.195 {
            WeightClass::Medium
        } else if value < 0.24 {
            WeightClass::Bold
        } else {
            WeightClass::Black
        }
    } else if value < 0.34 {
        WeightClass::Light
    } else if value < 0.48 {
        WeightClass::Regular
    } else if value < 0.56 {
        WeightClass::Medium
    } else if value < 0.66 {
        WeightClass::Bold
    } else {
        WeightClass::Black
    }
}
