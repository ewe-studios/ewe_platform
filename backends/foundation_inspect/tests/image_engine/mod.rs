//! Integration tests for Story 10 image engine: raster transforms, visual
//! metrics, comp-diff, hero/source-pixel checks, and font fingerprinting.
#![allow(
    clippy::assert_is_empty,
    clippy::cast_possible_wrap,
    clippy::too_many_lines,
    clippy::float_cmp,
    reason = "Integration tests construct synthetic RGBA rasters and assert exact score invariants"
)]

use std::collections::BTreeMap;

use foundation_inspect::images::{
    blit, chrome_strip_check, compare_images, compute_band_similarity, compute_color_similarity,
    compute_detail_energy, compute_ssim_structure, crop, detect_reused_comp_crop, draw_bitmap_text,
    evaluate_comp_diff, evaluate_hero_checks, extract_palette, fill_rect, fingerprint_glyph_image,
    ink_box, ink_color, invented_ink, pack_vector, plate_clip_check, rank_font_candidates,
    render_diff_heatmap, render_side_by_side, resize_area_average, resize_auto, resize_bilinear,
    stroke_rect, unpack_vector, AlignMode, ClippedSide, CompDiffConfig, CompVerdict, Dimensions,
    FontFingerprintConfig, FontIndex, FontIndexEntry, FontRankConfig, HeroCheckConfig, ImageError,
    ImageLimits, PhaseGate, ResizeMethod, RgbaImage, SourcePixelCheckConfig,
};
use foundation_inspect::shared::{Severity, Status};

fn limits() -> ImageLimits {
    ImageLimits::default()
}

/// Build a textured colorful pattern with high variance and clear horizontal bands.
fn make_textured_scene(width: u32, height: u32) -> RgbaImage {
    let mut img = RgbaImage::solid(width, height, [242, 238, 230, 255], &limits()).unwrap();
    // Top navy masthead band.
    fill_rect(&mut img, 0, 0, width, height / 5, [15, 34, 66, 255]);
    // Mid-section terracotta card with inner grid stripes.
    let card_x = (width / 8) as i32;
    let card_y = (height / 3) as i32;
    let card_w = width / 2;
    let card_h = height / 3;
    fill_rect(&mut img, card_x, card_y, card_w, card_h, [184, 66, 46, 255]);
    for step in (0..card_w).step_by(8) {
        fill_rect(
            &mut img,
            card_x + step as i32,
            card_y + 4,
            3,
            card_h.saturating_sub(8),
            [248, 240, 224, 255],
        );
    }
    // Bottom charcoal footer band.
    fill_rect(
        &mut img,
        0,
        (height * 4 / 5) as i32,
        width,
        height - (height * 4 / 5),
        [28, 32, 38, 255],
    );
    img
}

// ---------------------------------------------------------------------------
// 1. Raster engine tests
// ---------------------------------------------------------------------------

#[test]
fn raster_preserves_alpha_and_validates_errors() {
    let lim = ImageLimits::default().with_max_pixels(10_000);

    // Zero dimensions rejected.
    assert!(matches!(
        RgbaImage::new(0, 10, &lim),
        Err(ImageError::InvalidDimensions {
            width: 0,
            height: 10
        })
    ));

    // Pixel buffer mismatch rejected.
    assert!(matches!(
        RgbaImage::from_rgba(4, 4, vec![0; 12], &lim),
        Err(ImageError::PixelBufferMismatch {
            expected: 64,
            actual: 12
        })
    ));

    // Exceeding configured limits rejected.
    assert!(matches!(
        RgbaImage::new(200, 200, &lim),
        Err(ImageError::ExceedsLimits { .. })
    ));

    // Alpha channel is preserved on solid creation and exact crop.
    let mut img = RgbaImage::solid(16, 16, [40, 120, 200, 128], &lim).unwrap();
    img.set_pixel(5, 5, [255, 0, 10, 64]);
    let sub = crop(&img, 4, 4, 4, 4, &lim).unwrap();
    assert_eq!(
        sub.dimensions(),
        Dimensions {
            width: 4,
            height: 4
        }
    );
    assert_eq!(sub.pixel(1, 1), Some([255, 0, 10, 64]));
    assert_eq!(sub.pixel(0, 0), Some([40, 120, 200, 128]));

    // Out-of-bounds crop fails explicitly.
    assert!(matches!(
        crop(&img, 14, 14, 4, 4, &lim),
        Err(ImageError::OutOfBoundsCrop { .. })
    ));
}

#[test]
fn raster_resize_area_average_shrink_and_bilinear_grow() {
    let lim = limits();
    let mut img = RgbaImage::new(4, 4, &lim).unwrap();
    // Left half red (alpha 200), right half blue (alpha 100).
    fill_rect(&mut img, 0, 0, 2, 4, [200, 0, 0, 255]);
    fill_rect(&mut img, 2, 0, 2, 4, [0, 0, 200, 255]);
    // Set explicit alpha on right half to verify alpha averaging.
    for y in 0..4 {
        for x in 2..4 {
            img.set_pixel(x, y, [0, 0, 200, 100]);
        }
    }

    // Shrink 4x4 -> 2x2 via area average.
    let (shrunk, method) = resize_auto(&img, 2, 2, &lim).unwrap();
    assert_eq!(method, ResizeMethod::AreaAverage);
    assert_eq!(shrunk.pixel(0, 0), Some([200, 0, 0, 255]));
    assert_eq!(shrunk.pixel(1, 0), Some([0, 0, 200, 100]));

    // Direct area-average 4x4 -> 1x1 averages all 4 channels.
    let one = resize_area_average(&img, 1, 1, &lim).unwrap();
    assert_eq!(one.pixel(0, 0), Some([100, 0, 100, 177]));

    // Grow 4x4 -> 8x8 selects bilinear.
    let (grown, grow_method) = resize_auto(&img, 8, 8, &lim).unwrap();
    assert_eq!(grow_method, ResizeMethod::Bilinear);
    assert_eq!(
        grown.dimensions(),
        Dimensions {
            width: 8,
            height: 8
        }
    );
    let direct_bilinear = resize_bilinear(&img, 8, 8, &lim).unwrap();
    assert_eq!(grown, direct_bilinear);

    // Same size clones.
    let (cloned, clone_method) = resize_auto(&img, 4, 4, &lim).unwrap();
    assert_eq!(clone_method, ResizeMethod::Clone);
    assert_eq!(cloned, img);
}

#[test]
fn raster_blit_fill_and_stroke_blend_rules() {
    let lim = limits();
    let mut dst = RgbaImage::solid(20, 20, [0, 0, 200, 255], &lim).unwrap();
    let src = RgbaImage::solid(6, 6, [200, 0, 0, 128], &lim).unwrap();

    // Source-over blit blends semi-transparent red over opaque blue.
    blit(&mut dst, &src, 2, 2);
    let blended = dst.pixel(3, 3).unwrap();
    assert!(blended[0] > 90 && blended[0] < 110);
    assert!(blended[2] > 90 && blended[2] < 110);
    assert_eq!(blended[3], 255);

    // Stroke draws four edges without overwriting the interior.
    stroke_rect(&mut dst, 10, 10, 8, 8, [0, 255, 0, 255], 2);
    assert_eq!(dst.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(dst.pixel(17, 17), Some([0, 255, 0, 255]));
    assert_eq!(dst.pixel(14, 14), Some([0, 0, 200, 255]));
}

// ---------------------------------------------------------------------------
// 2. Visual metrics tests
// ---------------------------------------------------------------------------

#[test]
fn visual_metrics_identical_images_score_one_and_differences_drop_scores() {
    let lim = limits();
    let comp = make_textured_scene(160, 120);
    let identical = comp.clone();

    let same = compare_images(&comp, &identical, &lim).unwrap();
    assert!(
        (same.overall - 1.0).abs() < 1e-4,
        "overall={}",
        same.overall
    );
    assert!((same.structure - 1.0).abs() < 1e-4);
    assert!((same.color - 1.0).abs() < 1e-4);
    assert!((same.detail - 1.0).abs() < 1e-4);
    assert!((same.bands - 1.0).abs() < 1e-4);

    // Recolored build drops color similarity.
    let mut recolored = comp.clone();
    fill_rect(&mut recolored, 0, 0, 160, 120, [20, 190, 90, 255]);
    let color_diff = compute_color_similarity(&comp, &recolored);
    assert!(color_diff.score < 0.3, "color_diff={}", color_diff.score);

    // Structural and band changes drop structure, detail, and band scores.
    let ssim_diff = compute_ssim_structure(&comp, &recolored, &lim).unwrap();
    assert!(ssim_diff < 0.5, "ssim_diff={ssim_diff}");

    let detail_diff = compute_detail_energy(&comp, &recolored, &lim).unwrap();
    assert!(detail_diff.score < 0.2, "detail_diff={}", detail_diff.score);

    let band_diff = compute_band_similarity(&comp, &recolored, &lim).unwrap();
    assert!(band_diff < 0.6, "band_diff={band_diff}");

    // Palette extraction returns dominant colors ordered by coverage.
    let palette = extract_palette(&comp, 5, 2);
    assert!(palette.len() >= 3);
    assert!(palette[0].coverage >= palette[1].coverage);
}

// ---------------------------------------------------------------------------
// 3. Comp-diff envelope, phase gates, and evidence rendering tests
// ---------------------------------------------------------------------------

#[test]
fn comp_diff_envelope_phase_gates_and_unknown_on_invalid_image() {
    let comp = make_textured_scene(160, 120);
    let hero_cfg = CompDiffConfig::for_phase(PhaseGate::Hero).with_align(AlignMode::Top);

    // Identical build passes Hero gate with Match verdict.
    let pass_res = evaluate_comp_diff("build/hero.png", &comp, &comp, &hero_cfg);
    assert_eq!(pass_res.check, "comp-diff");
    assert_eq!(pass_res.surface, "image");
    assert_eq!(pass_res.status, Status::Pass);
    assert_eq!(pass_res.verdict, Some(CompVerdict::Match));
    assert_eq!(
        pass_res.source_dimensions,
        Some(Dimensions {
            width: 160,
            height: 120
        })
    );
    assert_eq!(
        pass_res.output_dimensions,
        Some(Dimensions {
            width: 160,
            height: 120
        })
    );
    assert!(pass_res.findings.is_empty());

    // Flat mismatched build fails Hero gate with Error severity.
    let wrong = RgbaImage::solid(160, 120, [10, 220, 120, 255], &limits()).unwrap();
    let fail_res = evaluate_comp_diff("build/hero.png", &comp, &wrong, &hero_cfg);
    assert_eq!(fail_res.status, Status::Fail);
    assert_eq!(fail_res.severity, Severity::Error);
    assert!(!fail_res.findings.is_empty());

    // Corrupt / zero-dimension image maps to Status::Unknown, never Status::Pass.
    let corrupt = RgbaImage {
        width: 0,
        height: 120,
        pixels: Vec::new(),
    };
    let unknown_res = evaluate_comp_diff("build/corrupt.png", &comp, &corrupt, &hero_cfg);
    assert_eq!(unknown_res.status, Status::Unknown);
    assert!(unknown_res.images.is_none());
    assert!(!unknown_res.notes.is_empty());
}

#[test]
fn comp_diff_renders_heatmap_and_side_by_side_evidence() {
    let lim = limits();
    let comp = make_textured_scene(160, 120);
    let mut build = comp.clone();
    // Introduce a bright cyan box difference in the lower-right corner.
    fill_rect(&mut build, 110, 70, 40, 35, [0, 255, 255, 255]);

    let heatmap = render_diff_heatmap(&comp, &build, &lim).unwrap();
    assert_eq!(heatmap.dimensions(), comp.dimensions());
    // The differing box should be highlighted strongly red (R >> G, B).
    let diff_px = heatmap.pixel(130, 85).unwrap();
    assert!(
        diff_px[0] > 180 && diff_px[0] > diff_px[1] + 80,
        "expected red diff highlight, got {diff_px:?}"
    );

    let sbs = render_side_by_side(&comp, &build, &lim).unwrap();
    // Width = 160 * 2 + gap(24) + pad(48)*2 = 440; Height = 120 + pad(48)*2 + band(24) = 240.
    assert_eq!(
        sbs.dimensions(),
        Dimensions {
            width: 440,
            height: 240
        }
    );
}

// ---------------------------------------------------------------------------
// 4. Hero checks & source-pixel reused-crop detection tests
// ---------------------------------------------------------------------------

#[test]
fn hero_checks_detect_ink_box_chrome_strip_invented_ink_and_plate_clip() {
    let lim = limits();
    let cfg = HeroCheckConfig::default();

    // Ink box & ink color on white ground with dark square.
    let mut card = RgbaImage::solid(80, 60, [250, 250, 250, 255], &lim).unwrap();
    fill_rect(&mut card, 15, 12, 30, 20, [20, 30, 60, 255]);
    let box_res = ink_box(&card, cfg.ink_luma_threshold).unwrap();
    assert_eq!(box_res.x, 15);
    assert_eq!(box_res.y, 12);
    assert_eq!(box_res.width, 30);
    assert_eq!(box_res.height, 20);
    let colors = ink_color(&card, cfg.ink_color_delta_e).unwrap();
    assert!(colors.ink.is_some());

    // Chrome strip rule shift detection.
    let mut strip_comp = RgbaImage::solid(200, 40, [245, 245, 245, 255], &lim).unwrap();
    let mut strip_build = RgbaImage::solid(200, 40, [245, 245, 245, 255], &lim).unwrap();
    fill_rect(&mut strip_comp, 0, 10, 200, 2, [20, 20, 20, 255]);
    fill_rect(&mut strip_build, 0, 25, 200, 2, [20, 20, 20, 255]);
    let chrome = chrome_strip_check(&strip_comp, &strip_build, &cfg);
    assert!(chrome.is_strip);
    assert!(!chrome.findings.is_empty());

    // Plate clipping: comp keeps 12px margin, build pushes artwork flush to left and top edges.
    let mut plate_comp = RgbaImage::solid(100, 80, [255, 255, 255, 255], &lim).unwrap();
    fill_rect(&mut plate_comp, 12, 12, 70, 50, [30, 40, 80, 255]);
    let mut plate_build = RgbaImage::solid(100, 80, [255, 255, 255, 255], &lim).unwrap();
    fill_rect(&mut plate_build, 0, 0, 82, 62, [30, 40, 80, 255]);
    let clipped = plate_clip_check(&plate_comp, &plate_build, &cfg);
    assert!(clipped.contains(&ClippedSide::Left));
    assert!(clipped.contains(&ClippedSide::Top));

    // Invented ink: calm white comp vs noisy build stripes.
    let calm_comp = RgbaImage::solid(200, 160, [245, 245, 245, 255], &lim).unwrap();
    let mut noisy_build = calm_comp.clone();
    for x in (40..160).step_by(4) {
        fill_rect(&mut noisy_build, x, 40, 2, 80, [15, 15, 15, 255]);
    }
    let invented = invented_ink(&calm_comp, &noisy_build, &cfg).unwrap();
    assert!(invented.fraction >= 0.04, "fraction={}", invented.fraction);

    let full_report = evaluate_hero_checks(&calm_comp, &noisy_build, &cfg).unwrap();
    assert_eq!(full_report.status, Status::Fail);
    assert!(!full_report.findings.is_empty());
}

#[test]
fn source_pixels_detects_reused_crop_and_rejects_distinct_or_flat_plates() {
    let lim = limits();
    let cfg = SourcePixelCheckConfig::default();
    let comp = make_textured_scene(160, 120);

    // 1. Exact resampled copy triggers detection.
    let (resampled, _) = resize_auto(&comp, 240, 180, &lim).unwrap();
    let direct = detect_reused_comp_crop(&comp, &resampled, &cfg).unwrap();
    assert!(direct.is_reused_crop, "direct={direct:?}");
    assert!(direct.correlation.unwrap_or(0.0) >= 0.995);

    // 2. Sub-crop taken from comp triggers sliding-patch detection.
    let sub_crop = crop(&comp, 20, 36, 80, 48, &lim).unwrap();
    let sub_match = detect_reused_comp_crop(&comp, &sub_crop, &cfg).unwrap();
    assert!(sub_match.is_reused_crop, "sub_match={sub_match:?}");
    assert!(sub_match.matched_region.is_some());

    // 3. Distinct independently drawn plate is NOT flagged as a reused crop.
    let mut distinct = RgbaImage::solid(80, 48, [30, 60, 120, 255], &lim).unwrap();
    for y in (4..44).step_by(6) {
        fill_rect(&mut distinct, 6, y, 68, 3, [230, 190, 40, 255]);
    }
    let distinct_res = detect_reused_comp_crop(&comp, &distinct, &cfg).unwrap();
    assert!(!distinct_res.is_reused_crop, "distinct={distinct_res:?}");

    // 4. Flat uniform fields stay below variance floor and are NOT flagged.
    let flat_a = RgbaImage::solid(64, 64, [120, 130, 140, 255], &lim).unwrap();
    let flat_b = RgbaImage::solid(64, 64, [120, 130, 140, 255], &lim).unwrap();
    let flat_res = detect_reused_comp_crop(&flat_a, &flat_b, &cfg).unwrap();
    assert!(!flat_res.is_reused_crop);
}

// ---------------------------------------------------------------------------
// 5. Font fingerprinting and candidate ranking tests
// ---------------------------------------------------------------------------

#[test]
fn font_fingerprinting_extracts_features_and_ranks_candidates() {
    let lim = limits();
    // Render crisp flat-top uppercase lettering onto a light canvas at scale 4 (cap height ~28px).
    let mut specimen = RgbaImage::solid(420, 80, [250, 250, 250, 255], &lim).unwrap();
    draw_bitmap_text(&mut specimen, "EFILTZEFILTZ", 20, 24, [18, 22, 28, 255], 4);

    let fp = fingerprint_glyph_image(&specimen, &FontFingerprintConfig::default())
        .unwrap()
        .expect("specimen should yield a valid font fingerprint");

    assert_eq!(fp.lines, 1);
    assert!(fp.glyphs >= 8, "glyphs={}", fp.glyphs);
    assert!(
        (fp.cap_height_px - 28.0).abs() <= 4.0,
        "cap_height_px={}",
        fp.cap_height_px
    );
    assert!(fp.ink_is_dark);
    assert!(fp.all_caps);
    assert!(fp.feature("advance").is_some());
    assert!(fp.feature("densTall").is_some());

    // Pack and unpack round-trip preserves present features and `___` missing markers.
    let packed = pack_vector(&fp.features);
    assert_eq!(packed.len(), 108);
    let unpacked = unpack_vector(&packed);
    for (orig, rt) in fp.features.iter().zip(unpacked.iter()) {
        match (orig, rt) {
            (Some(a), Some(b)) => assert!((a - b).abs() <= 0.002, "a={a}, b={b}"),
            (None, None) => {}
            other => panic!("pack/unpack mismatch: {other:?}"),
        }
    }

    // Build an index with exact match, perturbed competitor, and non-text barcode family.
    let mut perturbed = fp.features.clone();
    for slot in perturbed.iter_mut().flatten() {
        *slot *= 1.35;
    }

    let mut exact_buckets = BTreeMap::new();
    exact_buckets.insert("48c".to_string(), fp.features.clone());

    let mut far_buckets = BTreeMap::new();
    far_buckets.insert("48c".to_string(), perturbed);

    let mut barcode_buckets = BTreeMap::new();
    barcode_buckets.insert("48c".to_string(), fp.features.clone());

    let index = FontIndex {
        schema: 2,
        sizes: vec!["48".into(), "14".into(), "48c".into()],
        entries: vec![
            FontIndexEntry {
                family: "Libre Barcode 128".into(),
                weight: 400,
                category: "display".into(),
                variable: false,
                buckets: barcode_buckets,
            },
            FontIndexEntry {
                family: "Wide Display".into(),
                weight: 700,
                category: "sans".into(),
                variable: false,
                buckets: far_buckets,
            },
            FontIndexEntry {
                family: "Specimen Sans".into(),
                weight: 500,
                category: "sans".into(),
                variable: true,
                buckets: exact_buckets,
            },
        ],
    };

    let ranked = rank_font_candidates(&fp, &index, &FontRankConfig::default());
    assert_eq!(ranked.len(), 2, "barcode family should be filtered out");
    assert_eq!(ranked[0].family, "Specimen Sans");
    assert_eq!(ranked[0].bucket, "48c");
    assert!(
        ranked[0].distance < 0.001,
        "distance={}",
        ranked[0].distance
    );
    assert_eq!(ranked[1].family, "Wide Display");
    assert!(ranked[1].distance > ranked[0].distance);
}
