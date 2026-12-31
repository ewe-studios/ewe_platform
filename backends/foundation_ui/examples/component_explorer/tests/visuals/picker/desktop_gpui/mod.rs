//! Desktop Graphical Processing Unit Interface (GPUI) visual tests for `Picker`.
//!
//! Verifies Desktop GPUI `StillVisualSpec` coverage across render modes and all
//! nine Picker cards, and exercises the real `NativePlatform::Desktop` Explorer
//! mount for the `Picker` panel without fabricating an unapproved golden PNG.

use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::fields::CalendarDate;
use foundation_ui_native::{
    desktop::DesktopView,
    inspect::visual::{
        StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
    },
    NativeCore, NativePlatform,
};

use crate::harness::visuals_root;

/// Full Picker cards tracked across Desktop GPUI render modes.
const DESKTOP_MODE_CARDS: [(&str, VisualCrop); 9] = [
    ("open-file-light", VisualCrop::new(271, 200, 840, 150)),
    ("open-files-light", VisualCrop::new(271, 366, 840, 150)),
    ("open-folder-light", VisualCrop::new(271, 532, 840, 150)),
    ("save-file-light", VisualCrop::new(271, 698, 840, 150)),
    ("open-image-light", VisualCrop::new(271, 864, 840, 150)),
    ("color-light", VisualCrop::new(271, 1030, 840, 150)),
    ("font-light", VisualCrop::new(271, 1196, 840, 150)),
    ("dropdown-light", VisualCrop::new(271, 1196, 840, 150)),
    ("notifications-light", VisualCrop::new(271, 1196, 840, 150)),
];

fn build_desktop_gpui_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for mode in VisualRenderMode::ALL {
        for (section, crop) in DESKTOP_MODE_CARDS {
            let mut spec =
                StillVisualSpec::new(&root, "picker", section, VisualPlatform::DesktopGpui)
                    .with_theme_variant(VisualThemeVariant::GpuiKit)
                    .with_render_mode(mode)
                    .with_actual_crop(crop);
            spec.platform_dir = root.join("picker").join("desktop_gpui");
            specs.push((spec, crop));
        }
    }
    specs
}

#[test]
fn picker_desktop_gpui_visual_specs_cover_modes_and_sections() {
    let specs = build_desktop_gpui_specs();
    assert_eq!(
        specs.len(),
        VisualRenderMode::ALL.len() * DESKTOP_MODE_CARDS.len()
    );

    for (spec, crop) in &specs {
        assert!(crop.width > 0 && crop.height > 0);
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("picker/desktop_gpui"));
        let name = spec.artifact_name();
        assert!(
            name.starts_with("gpuikit-on-device-") || name.starts_with("gpuikit-server-"),
            "Unexpected Desktop GPUI artifact name: {name}"
        );
    }
}

#[test]
fn picker_desktop_gpui_native_core_mounts_explorer_catalog() {
    let ctx = foundation_core::env::try_host().expect("Build host context");
    component_explorer::install(&ctx);
    if let Some(today) = CalendarDate::new(2026, 12, 15) {
        ctx.store(component_explorer::CalendarToday(today));
    }
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>().expect("Build Explorer registry"),
    )
    .build();
    let _view = block_on_future_scoped(DesktopView::from_action(
        &core,
        "host:component_catalog".into(),
    ))
    .expect("Build DesktopView for Component Explorer");
}
