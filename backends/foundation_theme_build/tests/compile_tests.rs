//! Integration tests for `foundation_theme_build`.

use foundation_theme_build::compile_native_theme;
use std::fs;
use tempfile::tempdir;

#[test]
fn compiles_json_manifest_into_sorted_static_phf_source() {
    let dir = tempdir().expect("create temp dir");
    let json_path = dir.path().join("theme.json");
    let out_path = dir.path().join("compiled_theme.rs");

    fs::write(
        &json_path,
        r##"{
            "card": {
                "padding-top": ["4", "4"],
                "padding": ["16", "16"],
                "padding-horizontal": ["8", "8"],
                "background": ["#ffffff", "#171717"],
                "width": ["calc(100% - 16px)", "calc(100% - 16px)"],
                "overflow": ["hidden", "hidden"],
                "custom-prop": ["hello", "world"]
            }
        }"##,
    )
    .expect("write sample json");

    compile_native_theme(&json_path, &out_path, "SAMPLE_THEME").expect("compile native theme");
    let generated = fs::read_to_string(&out_path).expect("read generated rust source");

    assert!(generated.contains("static SAMPLE_THEME_MAP:"));
    assert!(generated.contains("pub const SAMPLE_THEME:"));
    assert!(generated.contains("::foundation_theme::phf::Map"));
    assert!(generated.contains("Rgba8::new(255, 255, 255, 255)"));
    assert!(generated.contains("Rgba8::new(23, 23, 23, 255)"));
    assert!(generated.contains("CalcOp::PushPercent(100.0_f32)"));
    assert!(generated.contains("CalcOp::PushPoints(16.0_f32)"));
    assert!(generated.contains("CalcOp::Sub"));
    assert!(generated.contains("StyleKeyword::Hidden"));
    assert!(generated.contains("PropKey::Custom("));

    // Verify specificity ordering: padding (0) before padding-horizontal (2) before padding-top (3).
    let idx_padding = generated
        .find("KnownProp::Padding)")
        .expect("padding entry");
    let idx_padding_h = generated
        .find("KnownProp::PaddingHorizontal)")
        .expect("padding-horizontal entry");
    let idx_padding_top = generated
        .find("KnownProp::PaddingTop)")
        .expect("padding-top entry");
    assert!(idx_padding < idx_padding_h);
    assert!(idx_padding_h < idx_padding_top);
}
