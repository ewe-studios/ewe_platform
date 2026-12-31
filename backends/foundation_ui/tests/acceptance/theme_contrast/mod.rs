#![cfg(feature = "stories")]
//! Verify Web Content Accessibility Guidelines (WCAG) 2.1 contrast and three-tier surface separation.

use std::collections::BTreeMap;

const NATIVE_THEME_JSON: &str = include_str!("../../../src/stories/explorer/native-theme.json");

type ThemeManifest = BTreeMap<String, BTreeMap<String, [String; 2]>>;

#[derive(Clone, Copy, Debug)]
struct Rgba {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

fn load_manifest() -> ThemeManifest {
    serde_json::from_str(NATIVE_THEME_JSON).expect("Parse native-theme.json")
}

fn parse_hex_color(raw: &str) -> Result<Rgba, String> {
    let hex = raw
        .strip_prefix('#')
        .ok_or_else(|| format!("Color '{raw}' does not start with '#'"))?;
    let byte = |range: std::ops::Range<usize>| -> Result<f64, String> {
        u8::from_str_radix(&hex[range], 16)
            .map(|value| f64::from(value) / 255.0)
            .map_err(|error| format!("Invalid hex color '{raw}': {error}"))
    };
    match hex.len() {
        6 => Ok(Rgba {
            r: byte(0..2)?,
            g: byte(2..4)?,
            b: byte(4..6)?,
            a: 1.0,
        }),
        8 => Ok(Rgba {
            r: byte(0..2)?,
            g: byte(2..4)?,
            b: byte(4..6)?,
            a: byte(6..8)?,
        }),
        _ => Err(format!("Unsupported hex color length in '{raw}'")),
    }
}

fn composite_over(fg: Rgba, bg: Rgba) -> Rgba {
    let a = fg.a;
    Rgba {
        r: a * fg.r + (1.0 - a) * bg.r,
        g: a * fg.g + (1.0 - a) * bg.g,
        b: a * fg.b + (1.0 - a) * bg.b,
        a: 1.0,
    }
}

fn linearize_channel(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(color: Rgba) -> f64 {
    0.2126 * linearize_channel(color.r)
        + 0.7152 * linearize_channel(color.g)
        + 0.0722 * linearize_channel(color.b)
}

fn contrast_ratio(a: Rgba, b: Rgba) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

fn token_hex<'a>(
    manifest: &'a ThemeManifest,
    class_name: &str,
    prop: &str,
    mode: usize,
) -> Result<&'a str, String> {
    let props = manifest
        .get(class_name)
        .ok_or_else(|| format!("Missing class '{class_name}'"))?;
    let pair = props
        .get(prop)
        .ok_or_else(|| format!("Class '{class_name}' is missing '{prop}'"))?;
    Ok(pair[mode].as_str())
}

fn token_rgba(
    manifest: &ThemeManifest,
    class_name: &str,
    prop: &str,
    mode: usize,
) -> Result<Rgba, String> {
    parse_hex_color(token_hex(manifest, class_name, prop, mode)?)
}

fn mode_name(mode: usize) -> &'static str {
    if mode == 0 {
        "Light"
    } else {
        "Dark"
    }
}

fn check_surface_pair(
    manifest: &ThemeManifest,
    mode: usize,
    lower_name: &str,
    upper_name: &str,
    min_ratio: f64,
    min_delta_l: Option<f64>,
    failures: &mut Vec<String>,
) {
    let lower = match token_rgba(manifest, lower_name, "background", mode) {
        Ok(color) => color,
        Err(error) => {
            failures.push(format!("[{}] {error}", mode_name(mode)));
            return;
        }
    };
    let upper_raw = match token_rgba(manifest, upper_name, "background", mode) {
        Ok(color) => color,
        Err(error) => {
            failures.push(format!("[{}] {error}", mode_name(mode)));
            return;
        }
    };
    let upper = composite_over(upper_raw, lower);
    let ratio = contrast_ratio(lower, upper);
    let delta_l = (relative_luminance(lower) - relative_luminance(upper)).abs();
    let ok = match min_delta_l {
        Some(threshold) => ratio >= min_ratio || delta_l >= threshold,
        None => ratio >= min_ratio,
    };
    if !ok {
        let lower_hex = token_hex(manifest, lower_name, "background", mode).unwrap_or("?");
        let upper_hex = token_hex(manifest, upper_name, "background", mode).unwrap_or("?");
        failures.push(format!(
            "[{}] {lower_name} ({lower_hex}) vs {upper_name} ({upper_hex}): contrast {ratio:.2}:1 (|dL|={delta_l:.3}), need >= {min_ratio:.2}:1",
            mode_name(mode)
        ));
    }
}

#[test]
fn three_tier_surface_separation() {
    let manifest = load_manifest();
    let mut failures = Vec::new();

    let level_0 = ["gallery-shell", "explorer-shell", "explorer-detail-body"];
    let level_1 = [
        "gallery-card",
        "explorer-card",
        "gallery-control-sample",
        "explorer-detail-sample",
    ];
    let level_2 = [
        "gallery-preview",
        "example-frame",
        "kit-alert-frame",
        "ms-chat-card",
        "ms-preview-box",
        "explorer-chart-case",
        "att-file",
        "att-frame",
    ];

    for mode in [0usize, 1usize] {
        let min_ratio = if mode == 0 { 1.08 } else { 1.10 };
        let min_dl = if mode == 0 { Some(0.05) } else { None };

        for l0 in level_0 {
            let l0_color = match token_rgba(&manifest, l0, "background", mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            if mode == 0 {
                let lum = relative_luminance(l0_color);
                if lum > 0.80 {
                    let hex = token_hex(&manifest, l0, "background", mode).unwrap_or("?");
                    failures.push(format!(
                        "[Light] Level 0 canvas {l0} ({hex}) luminance {lum:.3} > 0.80 (must stay deeper than near-white)"
                    ));
                }
            }
            for l1 in level_1 {
                check_surface_pair(&manifest, mode, l0, l1, min_ratio, min_dl, &mut failures);
            }
        }

        if mode == 0 {
            for l1 in level_1 {
                match token_rgba(&manifest, l1, "background", mode) {
                    Ok(color) => {
                        let lum = relative_luminance(color);
                        if lum >= 0.96 {
                            let hex = token_hex(&manifest, l1, "background", mode).unwrap_or("?");
                            failures.push(format!(
                                "[Light] Level 1 card {l1} ({hex}) luminance {lum:.3} >= 0.96 (must avoid harsh pure white)"
                            ));
                        }
                    }
                    Err(error) => failures.push(format!("[Light] {error}")),
                }
            }
        }

        for l1 in ["gallery-control-sample", "explorer-detail-sample"] {
            for l2 in level_2 {
                check_surface_pair(&manifest, mode, l1, l2, min_ratio, None, &mut failures);
            }
        }

        // Verify elevated message surfaces against Level 1 and Level 2 parents.
        for elevated in ["bubble-muted", "msg-custom-surface"] {
            for parent in [
                "gallery-control-sample",
                "explorer-detail-sample",
                "example-frame",
                "ms-chat-card",
                "att-frame",
            ] {
                check_surface_pair(
                    &manifest,
                    mode,
                    parent,
                    elevated,
                    min_ratio,
                    None,
                    &mut failures,
                );
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Three-tier surface separation failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn container_and_control_borders() {
    let manifest = load_manifest();
    let mut failures = Vec::new();

    let container_classes = [
        "gallery-card",
        "explorer-card",
        "explorer-detail-sample",
        "example-frame",
        "kit-alert-frame",
        "explorer-chart-case",
        "att-frame",
        "att-file",
        "ms-chat-card",
        "ms-preview-box",
        "bubble-muted",
        "msg-custom-surface",
    ];
    let control_classes = ["text-input", "explorer-detail-field", "button-demo-default"];

    for mode in [0usize, 1usize] {
        let card_fill = match token_rgba(&manifest, "gallery-card", "background", mode) {
            Ok(color) => color,
            Err(error) => {
                failures.push(format!("[{}] {error}", mode_name(mode)));
                continue;
            }
        };

        for class_name in container_classes {
            match token_rgba(&manifest, class_name, "border-color", mode) {
                Ok(border) => {
                    let ratio = contrast_ratio(border, card_fill);
                    if ratio < 1.40 {
                        let hex =
                            token_hex(&manifest, class_name, "border-color", mode).unwrap_or("?");
                        failures.push(format!(
                            "[{}] Container border {class_name} ({hex}) vs card fill: {ratio:.2}:1 < 1.40:1",
                            mode_name(mode)
                        ));
                    }
                }
                Err(error) => failures.push(format!("[{}] {error}", mode_name(mode))),
            }
        }

        for class_name in control_classes {
            let bg = match token_rgba(&manifest, class_name, "background", mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            match token_rgba(&manifest, class_name, "border-color", mode) {
                Ok(border) => {
                    let ratio_self = contrast_ratio(border, bg);
                    let ratio_card = contrast_ratio(border, card_fill);
                    let ratio = ratio_self.min(ratio_card);
                    if ratio < 3.0 {
                        let hex =
                            token_hex(&manifest, class_name, "border-color", mode).unwrap_or("?");
                        failures.push(format!(
                            "[{}] Control border {class_name} ({hex}) contrast {ratio:.2}:1 < 3.00:1 (WCAG 1.4.11)",
                            mode_name(mode)
                        ));
                    }
                }
                Err(error) => failures.push(format!("[{}] {error}", mode_name(mode))),
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Container and control border failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn check_text_contrast(
    manifest: &ThemeManifest,
    mode: usize,
    fg_class: &str,
    bg_class: &str,
    min_ratio: f64,
    failures: &mut Vec<String>,
) {
    let fg = match token_rgba(manifest, fg_class, "color", mode) {
        Ok(color) => color,
        Err(error) => {
            failures.push(format!("[{}] {error}", mode_name(mode)));
            return;
        }
    };
    let bg = match token_rgba(manifest, bg_class, "background", mode) {
        Ok(color) => color,
        Err(error) => {
            failures.push(format!("[{}] {error}", mode_name(mode)));
            return;
        }
    };
    let composited_fg = composite_over(fg, bg);
    let ratio = contrast_ratio(composited_fg, bg);
    if ratio < min_ratio {
        let fg_hex = token_hex(manifest, fg_class, "color", mode).unwrap_or("?");
        let bg_hex = token_hex(manifest, bg_class, "background", mode).unwrap_or("?");
        failures.push(format!(
            "[{}] {fg_class}.color ({fg_hex}) on {bg_class}.background ({bg_hex}): {ratio:.2}:1 < {min_ratio:.2}:1",
            mode_name(mode)
        ));
    }
}

#[test]
fn text_and_semantic_contrast() {
    let manifest = load_manifest();
    let mut failures = Vec::new();

    for mode in [0usize, 1usize] {
        // 1. Body text on Level 0, Level 1, and Level 2 surfaces.
        for (fg_class, bg_class) in [
            ("gallery-shell", "gallery-shell"),
            ("explorer-shell", "explorer-shell"),
            ("explorer-detail-body", "explorer-detail-body"),
            ("gallery-control-sample", "gallery-control-sample"),
            ("explorer-detail-sample", "explorer-detail-sample"),
            ("gallery-shell", "gallery-card"),
            ("explorer-shell", "explorer-card"),
            ("gallery-control-sample", "gallery-preview"),
            ("gallery-control-sample", "example-frame"),
            ("gallery-control-sample", "kit-alert-frame"),
            ("gallery-control-sample", "ms-chat-card"),
            ("gallery-control-sample", "ms-preview-box"),
            ("gallery-control-sample", "explorer-chart-case"),
            ("gallery-control-sample", "att-file"),
            ("gallery-control-sample", "att-frame"),
        ] {
            check_text_contrast(&manifest, mode, fg_class, bg_class, 4.5, &mut failures);
        }

        // 2. Muted, metadata, weekday, and header text on Level 1 and Level 2.
        let muted_classes = [
            "gallery-card-description",
            "explorer-card-description",
            "bubble-metadata",
            "kit-calendar-weekday",
            "kit-dt-header",
            "kit-dt-header-text",
            "att-muted",
            "hc-card-body",
            "q-description",
            "msg-meta-strong",
        ];
        for fg_class in muted_classes {
            for bg_class in [
                "gallery-card",
                "explorer-detail-sample",
                "example-frame",
                "ms-chat-card",
            ] {
                check_text_contrast(&manifest, mode, fg_class, bg_class, 4.5, &mut failures);
            }
        }
        check_text_contrast(
            &manifest,
            mode,
            "kit-dt-header",
            "kit-dt-header",
            4.5,
            &mut failures,
        );
        check_text_contrast(
            &manifest,
            mode,
            "kit-dt-header-text",
            "kit-dt-header",
            4.5,
            &mut failures,
        );
        check_text_contrast(
            &manifest,
            mode,
            "msg-custom-body",
            "msg-custom-surface",
            4.5,
            &mut failures,
        );
        check_text_contrast(
            &manifest,
            mode,
            "msg-meta-strong",
            "msg-custom-surface",
            4.5,
            &mut failures,
        );

        // 3. Rating outlines and avatar fallback.
        for fg_class in ["rating-outline", "rating-outline-disabled"] {
            for bg_class in ["gallery-card", "example-frame"] {
                check_text_contrast(&manifest, mode, fg_class, bg_class, 4.5, &mut failures);
            }
        }
        check_text_contrast(
            &manifest,
            mode,
            "msg-avatar-fallback",
            "msg-avatar-fallback",
            4.5,
            &mut failures,
        );
        for parent in ["gallery-card", "example-frame", "ms-chat-card"] {
            check_surface_pair(
                &manifest,
                mode,
                parent,
                "msg-avatar-fallback",
                if mode == 0 { 1.08 } else { 1.10 },
                None,
                &mut failures,
            );
        }

        // 4. Semantic fills, bubbles, alerts, and tags.
        for class_name in [
            "bubble-imessage-out",
            "bubble-error",
            "bubble-success",
            "bubble-muted",
            "button-demo-warning",
            "button-demo-success",
            "button-demo-info",
            "button-demo-danger",
            "example-filled-warning",
            "example-filled-success",
            "example-filled-info",
            "example-filled-danger",
        ] {
            check_text_contrast(&manifest, mode, class_name, class_name, 4.5, &mut failures);
        }

        for (fg_class, bg_class) in [
            ("kit-alert-warning", "gallery-card"),
            ("kit-alert-warning", "kit-alert-frame"),
            ("kit-alert-warning", "example-notice-recovery"),
            ("kit-alert-success", "kit-alert-frame"),
            ("kit-alert-info", "kit-alert-frame"),
            ("kit-alert-error", "kit-alert-frame"),
            ("accordion-tag", "gallery-card"),
            ("accordion-tag", "example-frame"),
        ] {
            check_text_contrast(&manifest, mode, fg_class, bg_class, 4.5, &mut failures);
        }
    }

    assert!(
        failures.is_empty(),
        "Text and semantic contrast failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn separator_contrast_and_definition() {
    let manifest = load_manifest();
    let mut failures = Vec::new();

    let primary_separator_classes = [
        ("kit-separator-rule", "border-color"),
        ("kit-separator-vertical", "border-color"),
        ("kit-separator-context-h", "border-color"),
        ("kit-separator-context-v", "border-color"),
    ];
    let structural_separator_classes = [
        ("menu-separator", "background"),
        ("toolbar-separator", "background"),
        ("explorer-sidebar-separator", "background"),
        ("kit-confirm-separator", "border-color"),
        ("select-region-separator", "background"),
        ("command-rule", "background"),
    ];
    let separator_text_classes = [
        "kit-separator-label",
        "kit-separator-caption",
        "kit-separator-context-body",
    ];
    let surfaces = ["gallery-shell", "gallery-card", "kit-alert-frame"];

    for mode in [0usize, 1usize] {
        for (class_name, prop) in primary_separator_classes {
            let line = match token_rgba(&manifest, class_name, prop, mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            let hex = token_hex(&manifest, class_name, prop, mode).unwrap_or("?");
            for surface in surfaces {
                let bg = match token_rgba(&manifest, surface, "background", mode) {
                    Ok(color) => color,
                    Err(error) => {
                        failures.push(format!("[{}] {error}", mode_name(mode)));
                        continue;
                    }
                };
                let ratio = contrast_ratio(composite_over(line, bg), bg);
                if ratio < 2.0 {
                    let bg_hex = token_hex(&manifest, surface, "background", mode).unwrap_or("?");
                    failures.push(format!(
                        "[{}] Separator {class_name}.{prop} ({hex}) on {surface} ({bg_hex}): {ratio:.2}:1 < 2.00:1",
                        mode_name(mode)
                    ));
                }
            }
        }

        for (class_name, prop) in structural_separator_classes {
            let line = match token_rgba(&manifest, class_name, prop, mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            let hex = token_hex(&manifest, class_name, prop, mode).unwrap_or("?");
            for surface in ["gallery-card", "kit-alert-frame"] {
                let bg = match token_rgba(&manifest, surface, "background", mode) {
                    Ok(color) => color,
                    Err(error) => {
                        failures.push(format!("[{}] {error}", mode_name(mode)));
                        continue;
                    }
                };
                let ratio = contrast_ratio(composite_over(line, bg), bg);
                if ratio < 1.8 {
                    let bg_hex = token_hex(&manifest, surface, "background", mode).unwrap_or("?");
                    failures.push(format!(
                        "[{}] Divider {class_name}.{prop} ({hex}) on {surface} ({bg_hex}): {ratio:.2}:1 < 1.80:1",
                        mode_name(mode)
                    ));
                }
            }
        }

        for text_class in separator_text_classes {
            for surface in surfaces {
                check_text_contrast(&manifest, mode, text_class, surface, 4.5, &mut failures);
            }
        }
    }

    // Verify Web CSS defines visible line rules for horizontal, vertical, and dashed separators.
    let shell_css = include_str!("../../../examples/component_explorer/web/shell.css");
    for selector in [
        ".separator-horizontal",
        ".separator-vertical",
        ".separator-dashed",
    ] {
        if !shell_css.contains(selector) {
            failures.push(format!(
                "Web shell.css is missing '{selector}' rule for Separator line rendering"
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "Separator contrast and definition failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn srgb_luma_255(color: Rgba) -> f64 {
    255.0 * (0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b)
}

#[test]
fn chart_radar_and_plot_grid_contrast() {
    let manifest = load_manifest();
    let mut failures = Vec::new();

    let radar_grid_tokens = [("spoke-guide", "drawing-grid-color")];
    let plot_grid_tokens = [
        ("revenue-bars", "plot-grid-color"),
        ("signup-bars", "plot-grid-color"),
        ("bar-grid", "plot-grid-color"),
        ("bar-grid", "plot-grid-axis-color"),
        ("session-grid", "plot-grid-color"),
        ("month-line-grid", "plot-grid-color"),
        ("visitor-grid", "plot-grid-color"),
        ("cash-axis-grid", "plot-grid-axis-color"),
    ];

    for mode in [0usize, 1usize] {
        let surface = match token_rgba(&manifest, "explorer-chart-case", "background", mode) {
            Ok(color) => color,
            Err(error) => {
                failures.push(format!("[{}] {error}", mode_name(mode)));
                continue;
            }
        };
        let surface_hex =
            token_hex(&manifest, "explorer-chart-case", "background", mode).unwrap_or("?");
        let surface_luma = srgb_luma_255(surface);

        for (class_name, prop) in radar_grid_tokens {
            let color = match token_rgba(&manifest, class_name, prop, mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            let hex = token_hex(&manifest, class_name, prop, mode).unwrap_or("?");
            let blended = composite_over(color, surface);
            let ratio = contrast_ratio(blended, surface);
            let blended_luma = srgb_luma_255(blended);
            let signed_delta = if mode == 1 {
                blended_luma - surface_luma
            } else {
                surface_luma - blended_luma
            };
            if ratio < 1.65 || signed_delta < 38.0 {
                failures.push(format!(
                    "[{}] Radar grid {class_name}.{prop} ({hex}) on explorer-chart-case ({surface_hex}): contrast {ratio:.2}:1 (signed dLuma={signed_delta:.1}), need >= 1.65:1 and dLuma >= 38.0",
                    mode_name(mode)
                ));
            }
        }

        for (class_name, prop) in plot_grid_tokens {
            let color = match token_rgba(&manifest, class_name, prop, mode) {
                Ok(color) => color,
                Err(error) => {
                    failures.push(format!("[{}] {error}", mode_name(mode)));
                    continue;
                }
            };
            let hex = token_hex(&manifest, class_name, prop, mode).unwrap_or("?");
            let blended = composite_over(color, surface);
            let ratio = contrast_ratio(blended, surface);
            let blended_luma = srgb_luma_255(blended);
            let signed_delta = if mode == 1 {
                blended_luma - surface_luma
            } else {
                surface_luma - blended_luma
            };
            if ratio < 1.25 || signed_delta < 22.0 {
                failures.push(format!(
                    "[{}] Plot grid {class_name}.{prop} ({hex}) on explorer-chart-case ({surface_hex}): contrast {ratio:.2}:1 (signed dLuma={signed_delta:.1}), need >= 1.25:1 and dLuma >= 22.0",
                    mode_name(mode)
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Chart radar and plot grid contrast failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
