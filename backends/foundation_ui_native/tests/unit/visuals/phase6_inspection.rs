use foundation_ui_native::inspect::{
    compare_png_match_stats, compare_png_with_reference, compute_image_match_stats, fnv1a_64,
    ImageMatchStats, OcclusionIndex, OcclusionNodeInput, OcclusionRect, ScrollProgress,
    ScrollProgressConfig, ScrollProgressStatus,
};
use image::{Rgba, RgbaImage};
use tempfile::tempdir;

#[test]
fn occlusion_index_detects_later_overlay_and_ignores_ancestors_and_children() {
    // Paint order:
    // 0: root (0..400 x 0..400, opaque)
    //   1: button (20..120 x 20..60, opaque)
    //     2: button_label (30..100 x 30..50, opaque) -- descendant of button
    //   3: earlier_sibling (20..120 x 80..120, opaque)
    //   4: modal_overlay (80..200 x 10..100, opaque) -- covers right half of button
    //   5: transparent_glass (0..400 x 0..400, opaque = false) -- must NOT occlude
    let root = OcclusionNodeInput::leaf("root", OcclusionRect::new(0.0, 0.0, 400.0, 400.0), true)
        .with_children(vec![
            OcclusionNodeInput::leaf("button", OcclusionRect::new(20.0, 20.0, 100.0, 40.0), true)
                .with_children(vec![OcclusionNodeInput::leaf(
                    "button_label",
                    OcclusionRect::new(30.0, 30.0, 70.0, 20.0),
                    true,
                )]),
            OcclusionNodeInput::leaf(
                "earlier_sibling",
                OcclusionRect::new(20.0, 80.0, 100.0, 40.0),
                true,
            ),
            OcclusionNodeInput::leaf(
                "modal_overlay",
                OcclusionRect::new(80.0, 10.0, 120.0, 90.0),
                true,
            ),
            OcclusionNodeInput::leaf(
                "transparent_glass",
                OcclusionRect::new(0.0, 0.0, 400.0, 400.0),
                false,
            ),
        ]);

    let index = OcclusionIndex::from_roots(&[root]);
    assert_eq!(index.occluder_count(), 5);
    assert_eq!(index.node_interval("button"), Some((1, 2)));
    assert_eq!(index.node_interval("modal_overlay"), Some((4, 4)));

    // Left side of button (x=40, y=40) is covered only by its own child `button_label`
    // and the transparent overlay, so it is unobstructed.
    assert!(!index.is_occluded("button", 40.0, 40.0));
    assert!(index.occluder_at("button", 40.0, 40.0).is_none());

    // Right side of button (x=95, y=40) is covered by `modal_overlay` painted later.
    let hit = index
        .occluder_at("button", 95.0, 40.0)
        .expect("Expected modal_overlay to occlude button");
    assert_eq!(hit.occluder_id, "modal_overlay");
    assert_eq!(hit.paint_order, 4);

    // `modal_overlay` itself is painted last (only transparent_glass follows), so it is clear.
    assert!(!index.is_occluded("modal_overlay", 95.0, 40.0));
}

#[test]
fn occlusion_index_returns_topmost_when_multiple_overlays_overlap() {
    let roots = vec![
        OcclusionNodeInput::leaf("target", OcclusionRect::new(0.0, 0.0, 100.0, 100.0), true),
        OcclusionNodeInput::leaf("backdrop", OcclusionRect::new(0.0, 0.0, 100.0, 100.0), true),
        OcclusionNodeInput::leaf("dialog", OcclusionRect::new(10.0, 10.0, 80.0, 80.0), true),
    ];
    let index = OcclusionIndex::from_roots(&roots);

    // Inside dialog: dialog is topmost over backdrop.
    let inner = index
        .occluder_at("target", 50.0, 50.0)
        .expect("Expected dialog");
    assert_eq!(inner.occluder_id, "dialog");

    // Outside dialog but inside backdrop: backdrop is topmost.
    let outer = index
        .occluder_at("target", 5.0, 5.0)
        .expect("Expected backdrop");
    assert_eq!(outer.occluder_id, "backdrop");
}

#[test]
fn scroll_progress_detects_end_of_list_and_edge_bounce() {
    let mut progress = ScrollProgress::with_default_config();
    assert_eq!(progress.config().history_window, 4);
    assert_eq!(progress.config().stable_repeat_count, 3);
    assert_eq!(progress.config().bounce_cycle_len, 4);

    // Normal advancing frames.
    assert_eq!(
        progress.record_snapshot(b"frame-1"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"frame-2"),
        ScrollProgressStatus::Advancing
    );
    assert!(!progress.should_stop());

    // Three identical captures signal end-of-list.
    let end_hash = fnv1a_64(b"frame-end");
    assert_eq!(
        progress.record_snapshot(b"frame-end"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"frame-end"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"frame-end"),
        ScrollProgressStatus::EndOfList {
            repeated_hash: end_hash,
            repeats: 3,
        }
    );
    assert!(progress.should_stop());

    // Reset and verify A, B, A, B edge bounce detection.
    progress.reset();
    let hash_a = fnv1a_64(b"edge-a");
    let hash_b = fnv1a_64(b"edge-b");
    assert_ne!(hash_a, hash_b);
    assert_eq!(
        progress.record_snapshot(b"edge-a"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"edge-b"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"edge-a"),
        ScrollProgressStatus::Advancing
    );
    assert_eq!(
        progress.record_snapshot(b"edge-b"),
        ScrollProgressStatus::EdgeBounce { hash_a, hash_b }
    );
    assert!(progress.should_stop());
    assert_eq!(progress.recent_hashes().len(), 4);
}

#[test]
fn scroll_progress_honors_custom_configurable_limits() {
    let config = ScrollProgressConfig::new()
        .with_history_window(5)
        .with_stable_repeat_count(2)
        .with_bounce_cycle_len(4);
    let mut progress = ScrollProgress::new(config);
    assert_eq!(progress.record_hash(10), ScrollProgressStatus::Advancing);
    assert_eq!(
        progress.record_hash(10),
        ScrollProgressStatus::EndOfList {
            repeated_hash: 10,
            repeats: 2,
        }
    );

    // Direct struct literal with zero/one values clamps safely without panicking.
    let mut clamped = ScrollProgress::new(ScrollProgressConfig {
        history_window: 0,
        stable_repeat_count: 0,
        bounce_cycle_len: 1,
    });
    assert_eq!(clamped.config().stable_repeat_count, 2);
    assert_eq!(clamped.config().bounce_cycle_len, 4);
    assert_eq!(clamped.config().history_window, 4);
    assert_eq!(clamped.record_hash(7), ScrollProgressStatus::Advancing);
    assert_eq!(
        clamped.record_hash(7),
        ScrollProgressStatus::EndOfList {
            repeated_hash: 7,
            repeats: 2,
        }
    );
}

#[test]
fn image_match_stats_reports_single_differing_pixel_on_large_canvas() {
    let width = 512_u32;
    let height = 512_u32;
    let reference = RgbaImage::from_pixel(width, height, Rgba([24, 24, 27, 255]));
    let mut actual = reference.clone();
    // Mutate exactly 1 pixel by 1 LSB in red channel.
    actual.put_pixel(256, 256, Rgba([25, 24, 27, 255]));

    let stats = compute_image_match_stats(&reference, &actual, 0);
    assert_eq!(stats.total_pixels, u64::from(width) * u64::from(height));
    assert_eq!(stats.differing_pixels, 1);
    assert!(!stats.is_exact_match());
    assert!(stats.match_ratio < 1.0);

    // With tolerance 1, the 1-LSB change is absorbed.
    let tolerant = compute_image_match_stats(&reference, &actual, 1);
    assert_eq!(tolerant.differing_pixels, 0);
    assert!(tolerant.is_exact_match());
    assert!((tolerant.match_ratio - 1.0).abs() < f64::EPSILON);

    // Verify file-based helpers and VisualComparison.match_stats agree.
    let dir = tempdir().expect("Create temp directory");
    let ref_path = dir.path().join("ref.png");
    let act_path = dir.path().join("act.png");
    reference.save(&ref_path).expect("Save ref PNG");
    actual.save(&act_path).expect("Save actual PNG");

    let file_stats = compare_png_match_stats(&ref_path, &act_path, 0).expect("Compare PNG stats");
    assert_eq!(file_stats, stats);

    let full = compare_png_with_reference(&ref_path, &act_path).expect("Full visual compare");
    assert_eq!(full.match_stats.differing_pixels, 1);
    assert_eq!(
        full.match_stats.total_pixels,
        u64::from(width) * u64::from(height)
    );
    assert!(full.match_stats.match_ratio < 1.0);

    // Even with a huge theoretical pixel count, from_counts never rounds 1 diff up to 1.0.
    let extreme = ImageMatchStats::from_counts(1, 1_u64 << 60);
    assert_eq!(extreme.differing_pixels, 1);
    assert!(extreme.match_ratio < 1.0);
}
