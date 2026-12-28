//! Integration tests for Story 09 design record discovery, sidecar parsing, token rules,
//! and 62/62 catalog rule completeness.
#![allow(
    clippy::assert_is_empty,
    clippy::too_many_lines,
    reason = "Integration test cases construct multi-scenario fixture workspaces inline"
)]

use std::fs;
use std::path::Path;

use foundation_inspect::shared::{
    build_design_system_record, evaluate, find_design_root, load_design_system, parse_design_color,
    parse_frontmatter, ColorTokenSample, DesignSystemObservation, DesignSystemRecord,
    FontSizeTokenSample, FontTokenSample, RadiusTokenSample, RuleSettings, Severity, Snapshot,
    Status, SNAPSHOT_VERSION,
};
use serde_json::json;
use tempfile::TempDir;

const SAMPLE_DESIGN_MD: &str = r##"---
name: "Harbor Ledger"
description: "Calm operations console"
colors:
  primary: "#b8422e"
  neutral-bg: "#faf7f2"
typography:
  display:
    fontFamily: "Cormorant Garamond, Georgia, serif"
    fontSize: "clamp(2rem, 4vw, 4.5rem)"
  body:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "1rem"
  scale:
    sm: "14px"
    md: "16px"
    lg: "32px"
rounded:
  sm: "4px"
  md: "8px"
  full: "999px"
---

# Overview
Harbor Ledger visual record.
"##;

fn sample_sidecar_json() -> serde_json::Value {
    json!({
        "schemaVersion": 2,
        "extensions": {
            "colorMeta": {
                "signal": {
                    "canonical": "oklch(52% 0.16 36)",
                    "tonalRamp": ["#2a0d08", "#4a1710"]
                }
            },
            "roundedMeta": {
                "card": {
                    "canonical": "12px",
                    "values": ["0.75rem"]
                },
                "pill": {
                    "canonical": "999px",
                    "role": "pill"
                }
            },
            "shadows": [
                {
                    "name": "ambient-low",
                    "value": "0 4px 24px rgba(20, 33, 43, 0.12)",
                    "purpose": "Resting elevation"
                }
            ]
        }
    })
}

fn sample_record() -> DesignSystemRecord {
    let fm = parse_frontmatter(SAMPLE_DESIGN_MD).expect("parse frontmatter");
    let sidecar = sample_sidecar_json();
    build_design_system_record(&fm, Some(&sidecar))
}

fn token_snapshot(surface: &str, obs: Option<DesignSystemObservation>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "src/theme.css".into(),
        document: Some("doc-tokens-1".into()),
        design_system: obs.map(Box::new),
        ..Snapshot::default()
    }
}

// ---------------------------------------------------------------------------
// 1. Upward discovery, fallback directories, boundaries, monorepo, and sidecar
// ---------------------------------------------------------------------------

#[test]
fn discovery_finds_design_md_upward_checks_fallbacks_and_loads_sidecar() {
    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path();
    let docs_dir = root.join("docs");
    let src_dir = root.join("src").join("components");
    fs::create_dir_all(&docs_dir).expect("create docs");
    fs::create_dir_all(&src_dir).expect("create src");

    // Place lowercase design.md in docs/ fallback and DESIGN.json at root.
    fs::write(docs_dir.join("design.md"), SAMPLE_DESIGN_MD).expect("write design.md");
    fs::write(
        root.join("DESIGN.json"),
        serde_json::to_string_pretty(&sample_sidecar_json()).expect("serialize sidecar"),
    )
    .expect("write sidecar");

    let target_file = src_dir.join("Button.tsx");
    fs::write(&target_file, "export const x = 1;").expect("write target");

    let record = load_design_system(&target_file, root, None, None)
        .expect("discover design.md in docs fallback");
    assert!(record.has_fonts);
    assert!(record.has_font_sizes);
    assert!(record.has_colors);
    assert!(record.has_radii);
    assert!(record.has_pill_radius);
    assert!(record.allowed_fonts.contains(&"public sans".to_string()));
    assert!(record
        .allowed_fonts
        .contains(&"cormorant garamond".to_string()));
    assert!(!record.allowed_shadow_colors.is_empty());
    assert!(record
        .sidecar_path
        .as_deref()
        .is_some_and(|p| p.ends_with("DESIGN.json")));

    // .agents/context/ takes precedence over docs/.
    let ctx_dir = root.join(".agents").join("context");
    fs::create_dir_all(&ctx_dir).expect("create .agents/context");
    fs::write(ctx_dir.join("Design.md"), SAMPLE_DESIGN_MD).expect("write Design.md");
    let preferred = load_design_system(&target_file, root, None, None).expect("discover context");
    assert!(preferred
        .design_md_path
        .as_deref()
        .is_some_and(|p| p.contains(".agents")));
}

#[test]
fn discovery_stops_at_project_boundaries_and_honors_monorepo_workspaces_and_negation() {
    let tmp = TempDir::new().expect("tempdir");
    let outer = tmp.path();
    fs::write(outer.join("DESIGN.md"), SAMPLE_DESIGN_MD).expect("write outer DESIGN.md");

    // Separate git repo inside outer must NOT inherit outer DESIGN.md.
    let separate = outer.join("separate_repo");
    fs::create_dir_all(separate.join(".git")).expect("create .git");
    fs::create_dir_all(separate.join("src")).expect("create src");
    let sep_root = find_design_root(&separate.join("src"), outer, None).expect("boundary");
    assert!(!sep_root.has_design);
    assert!(load_design_system(&separate.join("src"), outer, None, None).is_none());

    // Monorepo with pnpm-workspace.yaml + negation.
    let mono = tmp.path().join("mono");
    let app_web = mono.join("apps").join("web");
    let app_excluded = mono.join("apps").join("legacy");
    fs::create_dir_all(&app_web).expect("create apps/web");
    fs::create_dir_all(&app_excluded).expect("create apps/legacy");
    fs::write(mono.join("DESIGN.md"), SAMPLE_DESIGN_MD).expect("write mono DESIGN.md");
    fs::write(
        mono.join("pnpm-workspace.yaml"),
        "packages:\n  - 'apps/*'\n  - '!apps/legacy'\n",
    )
    .expect("write pnpm-workspace.yaml");
    fs::write(app_web.join("package.json"), "{}").expect("write web package.json");
    fs::write(app_excluded.join("package.json"), "{}").expect("write legacy package.json");

    let web_root = find_design_root(&app_web, &mono, None).expect("web root");
    assert!(web_root.has_design);
    assert!(web_root.monorepo_owned);

    let legacy_root = find_design_root(&app_excluded, &mono, None).expect("legacy root");
    assert!(!legacy_root.has_design);
    assert!(!legacy_root.monorepo_owned);

    // Home directory never leaks DESIGN.md upward.
    let home = tmp.path().join("home");
    let project = home.join("proj");
    fs::create_dir_all(&project).expect("create proj");
    fs::write(home.join("DESIGN.md"), SAMPLE_DESIGN_MD).expect("write home DESIGN.md");
    fs::write(project.join("package.json"), "{}").expect("write proj package.json");
    let home_root = find_design_root(&project, Path::new("/"), Some(&home)).expect("proj boundary");
    assert!(!home_root.has_design);
}

// ---------------------------------------------------------------------------
// 2. All 4 token rules: absent DESIGN.md -> NotApplicable
// ---------------------------------------------------------------------------

#[test]
fn all_four_token_rules_return_not_applicable_when_design_record_absent() {
    let absent = token_snapshot("server", Some(DesignSystemObservation::default()));
    for rule in [
        "design-system-font",
        "design-system-font-size",
        "design-system-color",
        "design-system-radius",
    ] {
        let res = evaluate(rule, &absent, &RuleSettings::default());
        assert_eq!(res.status, Status::NotApplicable, "rule {rule}");
        assert!(res.notes.iter().any(|n| n.contains("DESIGN.md")));
    }
}

// ---------------------------------------------------------------------------
// 3. design-system-font
// ---------------------------------------------------------------------------

#[test]
fn design_system_font_flags_unlisted_primary_and_allows_declared_generic_and_var() {
    let snapshot = token_snapshot(
        "server",
        Some(DesignSystemObservation {
            record: Some(sample_record()),
            font_samples: Some(vec![
                FontTokenSample {
                    font_family: "\"Public Sans\", system-ui, sans-serif".into(),
                    context: "font-family".into(),
                    line: 1,
                    ..Default::default()
                },
                FontTokenSample {
                    font_family: "var(--font-body)".into(),
                    context: "font-family".into(),
                    line: 2,
                    ..Default::default()
                },
                FontTokenSample {
                    font_family: "sans-serif".into(),
                    context: "font-family".into(),
                    line: 3,
                    ..Default::default()
                },
                FontTokenSample {
                    font_family: "\"Inter\", sans-serif !important".into(),
                    context: "font-family".into(),
                    line: 4,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("design-system-font", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["family"], "inter");

    // Missing samples -> Unknown.
    let missing = token_snapshot(
        "server",
        Some(DesignSystemObservation {
            record: Some(sample_record()),
            font_samples: None,
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("design-system-font", &missing, &RuleSettings::default()).status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 4. design-system-font-size
// ---------------------------------------------------------------------------

#[test]
fn design_system_font_size_checks_0_5px_tolerance_clamp_endpoints_and_server_only_gate() {
    let snapshot = token_snapshot(
        "server",
        Some(DesignSystemObservation {
            record: Some(sample_record()),
            font_size_samples: Some(vec![
                // Within 0.5 px of 16 px -> Pass.
                FontSizeTokenSample {
                    font_size: "16.5px".into(),
                    context: "font-size".into(),
                    line: 1,
                    ..Default::default()
                },
                // Beyond 0.5 px of 16 px -> Advisory.
                FontSizeTokenSample {
                    font_size: "16.6px".into(),
                    context: "font-size".into(),
                    line: 2,
                    ..Default::default()
                },
                // Clamp with on-ramp endpoints (1rem = 16px, 2rem = 32px) -> Pass.
                FontSizeTokenSample {
                    font_size: "clamp(1rem, 2vw, 2rem)".into(),
                    context: "font-size".into(),
                    line: 3,
                    ..Default::default()
                },
                // Clamp with off-ramp endpoint (19px) -> Advisory.
                FontSizeTokenSample {
                    font_size: "clamp(19px, 3vw, 32px)".into(),
                    context: "font-size".into(),
                    line: 4,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "design-system-font-size",
        &snapshot,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 2);

    // Browser, HTML, and SVG surfaces -> NotApplicable.
    for surface in ["browser", "html", "svg"] {
        let non_server = token_snapshot(
            surface,
            Some(DesignSystemObservation {
                record: Some(sample_record()),
                font_size_samples: Some(Vec::new()),
                ..Default::default()
            }),
        );
        assert_eq!(
            evaluate(
                "design-system-font-size",
                &non_server,
                &RuleSettings::default()
            )
            .status,
            Status::NotApplicable
        );
    }
}

// ---------------------------------------------------------------------------
// 5. design-system-color
// ---------------------------------------------------------------------------

#[test]
fn design_system_color_enforces_6_0_rgb_channel_and_0_02_shadow_alpha_tolerances() {
    // Verify oklch parsing works cleanly and 5-digit hex is rejected.
    assert!(parse_design_color("oklch(52% 0.16 36)").is_some());
    assert!(parse_design_color("#12345").is_none());

    let snapshot = token_snapshot(
        "browser",
        Some(DesignSystemObservation {
            record: Some(sample_record()),
            color_samples: Some(vec![
                // Primary #b8422e = rgb(184, 66, 46); delta = 6.0 -> Pass.
                ColorTokenSample {
                    color: "rgb(190, 66, 46)".into(),
                    context: "color".into(),
                    ..Default::default()
                },
                // Delta = 7.0 -> Advisory.
                ColorTokenSample {
                    color: "rgb(191, 66, 46)".into(),
                    context: "color".into(),
                    ..Default::default()
                },
                // Sidecar shadow rgba(20, 33, 43, 0.12); alpha 0.14 (delta 0.02) -> Pass.
                ColorTokenSample {
                    color: "rgba(20, 33, 43, 0.14)".into(),
                    is_shadow: true,
                    context: "box-shadow".into(),
                    ..Default::default()
                },
                // Shadow alpha 0.17 (delta 0.05 > 0.02) -> Advisory.
                ColorTokenSample {
                    color: "rgba(20, 33, 43, 0.17)".into(),
                    is_shadow: true,
                    context: "box-shadow".into(),
                    ..Default::default()
                },
                // Alpha <= 0.05, var(), transparent -> Pass.
                ColorTokenSample {
                    color: "rgba(255, 0, 0, 0.05)".into(),
                    context: "background".into(),
                    ..Default::default()
                },
                ColorTokenSample {
                    color: "var(--accent)".into(),
                    context: "color".into(),
                    ..Default::default()
                },
                ColorTokenSample {
                    color: "transparent".into(),
                    context: "background".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("design-system-color", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 2);
}

// ---------------------------------------------------------------------------
// 6. design-system-radius
// ---------------------------------------------------------------------------

#[test]
fn design_system_radius_enforces_0_5px_tolerance_pill_99px_and_skips_calc_and_percentages() {
    let snapshot = token_snapshot(
        "server",
        Some(DesignSystemObservation {
            record: Some(sample_record()),
            radius_samples: Some(vec![
                // Within 0.5 px of 8 px -> Pass.
                RadiusTokenSample {
                    border_radius: "8.5px".into(),
                    context: "border-radius".into(),
                    ..Default::default()
                },
                // Sidecar roundedMeta canonical 12 px -> Pass.
                RadiusTokenSample {
                    border_radius: "0.75rem".into(),
                    context: "border-radius".into(),
                    ..Default::default()
                },
                // Pill >= 99 px when pill radius declared -> Pass.
                RadiusTokenSample {
                    border_radius: "99px".into(),
                    context: "border-radius".into(),
                    ..Default::default()
                },
                // 0, none, calc(), percentage -> Pass.
                RadiusTokenSample {
                    border_radius: "0 50% calc(4px + 2px)".into(),
                    context: "border-radius".into(),
                    ..Default::default()
                },
                // Off-scale 18 px -> Advisory.
                RadiusTokenSample {
                    border_radius: "18px".into(),
                    context: "border-radius".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("design-system-radius", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);
    assert!(res.findings[0].message.contains("18px"));
}

// ---------------------------------------------------------------------------
// 7. Catalog completeness: ALL 62 / 62 catalog rules are wired in evaluate(...)
// ---------------------------------------------------------------------------

#[test]
fn all_62_catalog_rules_are_registered_in_evaluate() {
    const ALL_62_CATALOG_RULES: [&str; 62] = [
        "ai-color-palette",
        "all-caps-body",
        "aphoristic-cadence",
        "blinking-cursor",
        "body-text-viewport-edge",
        "border-accent-on-rounded",
        "bounce-easing",
        "broken-image",
        "buried-raster",
        "clipped-overflow-container",
        "codex-grid-background",
        "content-hidden-at-rest",
        "cramped-padding",
        "cream-palette",
        "dark-glow",
        "design-system-color",
        "design-system-font",
        "design-system-font-size",
        "design-system-radius",
        "edge-flush-cards",
        "em-dash-overuse",
        "extreme-negative-tracking",
        "first-viewport-column-overflow",
        "flat-type-hierarchy",
        "gpt-thin-border-wide-shadow",
        "gradient-text",
        "gray-on-color",
        "hard-offset-shadow",
        "heading-rhythm",
        "hero-eyebrow-chip",
        "icon-tile-stack",
        "italic-serif-display",
        "justified-text",
        "kicker-above-heading",
        "line-length",
        "low-contrast",
        "marketing-buzzword",
        "marquee",
        "monotonous-spacing",
        "nested-cards",
        "numbered-section-labels",
        "organic-clip-path",
        "oversized-h1",
        "overused-font",
        "pulsing-dot",
        "radial-halo",
        "radial-spotlight-glow",
        "repeated-container-text",
        "repeating-stripes-gradient",
        "script-error",
        "shape-assembled-illustration",
        "side-tab",
        "skipped-heading",
        "straggler",
        "text-occlusion",
        "text-overflow",
        "theater-slop-phrase",
        "tight-leading",
        "tiny-text",
        "unbalanced-heading",
        "undersized-ui-text",
        "wide-tracking",
    ];

    let snapshot = Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".into(),
        target: "https://example.com/".into(),
        ..Snapshot::default()
    };
    let settings = RuleSettings::default();
    let unsupported_note = "No evaluator supports this rule and snapshot version.";

    for rule in ALL_62_CATALOG_RULES {
        let res = evaluate(rule, &snapshot, &settings);
        assert!(
            !res.notes.iter().any(|note| note == unsupported_note),
            "Catalog rule `{rule}` is not wired into evaluate(...)"
        );
    }

    // Confirm an unknown rule ID still falls through to the unsupported note.
    let bogus = evaluate("not-a-real-rule-id", &snapshot, &settings);
    assert_eq!(bogus.status, Status::Unknown);
    assert!(bogus.notes.iter().any(|note| note == unsupported_note));
}
