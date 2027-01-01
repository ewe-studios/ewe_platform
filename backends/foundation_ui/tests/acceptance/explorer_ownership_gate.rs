//! Enforce architecture ownership boundaries between `foundation_ui` and `ComponentExplorer`.
//!
//! These deterministic source checks keep reusable components, component Cascading Style Sheets
//! (CSS), theme tokens, and platform rendering inside `backends/foundation_ui/src/components/`
//! and `backends/foundation_ui/src/theme/`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SHELL_CSS_MAX_LINES: usize = 1200;
const PANEL_GLOBAL_MAX_LINES: usize = 2200;

const BANNED_SHELL_CSS_SELECTORS: &[&str] = &[
    ".kit-progress-",
    ".color-sheet-",
    ".diff-",
    ".carousel-arrow-",
    ".dock-panel-",
    ".tag-danger",
    ".popover-surface",
];

/// Existing `&mut Html` Explorer wiring helpers.
///
/// Do not add new entries. Remove entries as remaining helpers move into `src/components/`.
const ALLOWED_MUT_HTML_FUNCTIONS: &[(&str, &str)] = &[
    ("messages.rs", "set_command"),
    ("mod.rs", "bind_signed_state"),
    ("mod.rs", "namespace_preview"),
    ("mod.rs", "prefix_preview"),
    ("navigation_samples/sidebar.rs", "style_sidebar_routes"),
    ("sample_actions.rs", "add_classes"),
    ("settings_samples/toolbar.rs", "rename_id"),
    ("visual_information/chart_card.rs", "take_plot"),
    ("visual_information/chart_replay.rs", "animate"),
];

/// Existing `Platform::` and `MountSurface::` branching files in `stories/explorer/panels/`.
///
/// Each entry sets the maximum allowed occurrence count in that file.
/// Do not add new files or increase counts; move platform behavior into `src/components/` or
/// `RenderPlatform::mobile`.
const ALLOWED_PLATFORM_BRANCH_FILES: &[(&str, usize)] = &[
    ("checkbox.rs", 3),
    ("navigation_samples/accordion.rs", 1),
    ("navigation_samples/sidebar.rs", 2),
    ("settings_samples.rs", 4),
    ("switch.rs", 1),
    ("visual_information.rs", 1),
];

/// Strict line caps for extracted Explorer panels so monolithic components never return.
const EXTRACTED_PANEL_LINE_CAPS: &[(&str, usize)] = &[
    ("messages/editor_diff/mod.rs", 200),
    ("forms_samples/color_gallery.rs", 250),
    ("forms_samples/color_gallery/view.rs", 280),
    ("navigation_samples/dock.rs", 500),
    ("navigation_samples/sidebar.rs", 1500),
];

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn panels_root() -> PathBuf {
    crate_root().join("src/stories/explorer/panels")
}

fn visuals_root() -> PathBuf {
    crate_root().join("examples/component_explorer/tests/visuals")
}

fn collect_rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_rs_files_inner(dir, &mut files);
    files.sort();
    files
}

fn collect_rs_files_inner(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|err| panic!("Read directory {}: {err}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|err| panic!("Read directory entry in {}: {err}", dir.display()))
            .path();
        if path.is_dir() {
            collect_rs_files_inner(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn relative_unix_path(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or_else(|err| {
            panic!(
                "Strip prefix {} from {}: {err}",
                root.display(),
                file.display()
            )
        })
        .to_string_lossy()
        .replace('\\', "/")
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|err| panic!("Read file {}: {err}", path.display()))
}

fn extract_fn_name(line: &str) -> Option<String> {
    let after_fn = line.split("fn ").nth(1)?;
    let name: String = after_fn
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn find_mut_html_functions(source: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut findings = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        let compact: String = trimmed.chars().filter(|ch| !ch.is_whitespace()).collect();
        if !compact.contains("&mutHtml") {
            continue;
        }

        // Locate the enclosing `fn <name>` declaration on this line or up to 8 lines above.
        let search_start = index.saturating_sub(8);
        let fn_name = (search_start..=index)
            .rev()
            .find_map(|idx| extract_fn_name(lines[idx]))
            .unwrap_or_else(|| "<unknown>".to_string());
        findings.push((index + 1, fn_name));
    }

    findings
}

#[test]
fn single_theme_and_component_css_source_of_truth() {
    let root = crate_root();

    let forbidden_paths = [
        root.join("src/stories/explorer/native-theme.json"),
        root.join("examples/component_explorer/web/theme_css.rs"),
    ];
    for path in &forbidden_paths {
        assert!(
            !path.exists(),
            "Forbidden duplicate theme file exists: {}. Keep theme data in `src/theme/` only.",
            path.display()
        );
    }

    let required_paths = [
        root.join("src/theme/native-theme.json"),
        root.join("src/theme/css.rs"),
        root.join("src/theme/components.css"),
    ];
    for path in &required_paths {
        assert!(
            path.is_file(),
            "Required theme source-of-truth file is missing: {}.",
            path.display()
        );
    }

    let shell_css_path = root.join("examples/component_explorer/web/shell.css");
    assert!(
        shell_css_path.is_file(),
        "Explorer shell stylesheet is missing: {}.",
        shell_css_path.display()
    );
    let shell_css = read_text(&shell_css_path);
    let line_count = shell_css.lines().count();
    assert!(
        line_count <= SHELL_CSS_MAX_LINES,
        "Explorer `shell.css` has {line_count} lines (max {SHELL_CSS_MAX_LINES}). Move reusable component CSS to `src/theme/components.css`."
    );

    let mut selector_violations = Vec::new();
    for (idx, line) in shell_css.lines().enumerate() {
        for selector in BANNED_SHELL_CSS_SELECTORS {
            if line.contains(selector) {
                selector_violations.push(format!("line {}: `{selector}`", idx + 1));
            }
        }
    }
    assert!(
        selector_violations.is_empty(),
        "Component-specific CSS leaked into `examples/component_explorer/web/shell.css`: {}. Move component rules to `src/theme/components.css`.",
        selector_violations.join(", ")
    );
}

#[test]
fn no_new_mut_html_post_processing_walkers_in_explorer_panels() {
    let root = panels_root();
    let files = collect_rs_files(&root);
    let mut violations = Vec::new();

    for file in files {
        let rel = relative_unix_path(&root, &file);
        let source = read_text(&file);
        for (line_no, fn_name) in find_mut_html_functions(&source) {
            let allowed = ALLOWED_MUT_HTML_FUNCTIONS
                .iter()
                .any(|(path, name)| *path == rel && *name == fn_name);
            if !allowed {
                violations.push(format!("{rel}:{line_no} fn `{fn_name}`"));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Unallowlisted `&mut Html` post-processing walker found in `stories/explorer/panels/`: {}.\n\
         Emit required classes, attributes, and structure directly from `src/components/` instead.",
        violations.join(", ")
    );
}

#[test]
fn no_hand_rolled_floating_dropdowns_in_explorer_panels() {
    let root = panels_root();
    let files = collect_rs_files(&root);
    let mut violations = Vec::new();
    let mut mod_rs_popup_anchor_hits = 0usize;

    for file in files {
        let rel = relative_unix_path(&root, &file);
        let source = read_text(&file);
        for (idx, line) in source.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if line.contains("menu-entries") {
                violations.push(format!("{rel}:{} contains `menu-entries`", idx + 1));
            }
            if line.contains("popup-anchor-") {
                if rel == "mod.rs" {
                    mod_rs_popup_anchor_hits += 1;
                } else {
                    violations.push(format!("{rel}:{} contains `popup-anchor-`", idx + 1));
                }
            }
        }
    }

    assert!(
        mod_rs_popup_anchor_hits <= 3,
        "`panels/mod.rs` contains {mod_rs_popup_anchor_hits} `popup-anchor-` references (max 3 in `prefix_preview`). Use `DropdownButton` or `Popover` from `src/components/`."
    );
    assert!(
        violations.is_empty(),
        "Hand-rolled floating dropdown markers found in `stories/explorer/panels/`: {}.\n\
         Use reusable menu and popup components from `src/components/` instead.",
        violations.join(", ")
    );
}

#[test]
fn platform_and_mount_surface_branching_in_explorer_panels_is_allowlisted() {
    let root = panels_root();
    let files = collect_rs_files(&root);
    let allowlist: BTreeMap<&str, usize> = ALLOWED_PLATFORM_BRANCH_FILES.iter().copied().collect();
    let mut violations = Vec::new();

    for file in files {
        let rel = relative_unix_path(&root, &file);
        let source = read_text(&file);
        let mut count = 0usize;

        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            count += line.matches("Platform::").count();
            count += line.matches("MountSurface::").count();
        }

        if count == 0 {
            continue;
        }

        match allowlist.get(rel.as_str()) {
            Some(&max_allowed) if count <= max_allowed => {}
            Some(&max_allowed) => violations.push(format!(
                "{rel} has {count} `Platform::`/`MountSurface::` references (max {max_allowed})"
            )),
            None => violations.push(format!(
                "{rel} adds {count} unallowlisted `Platform::`/`MountSurface::` references"
            )),
        }
    }

    assert!(
        violations.is_empty(),
        "Unallowlisted platform branching in `stories/explorer/panels/`: {}.\n\
         Implement platform behavior in `src/components/` or `RenderPlatform::mobile` instead.",
        violations.join("; ")
    );
}

#[test]
fn extracted_explorer_panels_stay_within_line_caps() {
    let root = panels_root();
    let mut violations = Vec::new();

    for &(rel, max_lines) in EXTRACTED_PANEL_LINE_CAPS {
        let path = root.join(rel);
        assert!(
            path.is_file(),
            "Tracked Explorer panel is missing: {}. Update `EXTRACTED_PANEL_LINE_CAPS` if intentionally removed.",
            path.display()
        );
        let lines = read_text(&path).lines().count();
        if lines > max_lines {
            violations.push(format!("{rel}: {lines} lines (max {max_lines})"));
        }
    }

    for file in collect_rs_files(&root) {
        let rel = relative_unix_path(&root, &file);
        let lines = read_text(&file).lines().count();
        if lines > PANEL_GLOBAL_MAX_LINES {
            violations.push(format!(
                "{rel}: {lines} lines (global panel max {PANEL_GLOBAL_MAX_LINES})"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "Oversized Explorer panel files detected: {}.\n\
         Move reusable component code and state machines into `src/components/`.",
        violations.join("; ")
    );
}

#[test]
fn no_banned_assert_non_uniform_crop_in_web_visual_suites() {
    let root = visuals_root();
    let files = collect_rs_files(&root);
    let mut violations = Vec::new();

    for file in files {
        let rel = relative_unix_path(&root, &file);
        let source = read_text(&file);
        let count: usize = source
            .lines()
            .filter(|line| !line.trim().starts_with("//"))
            .map(|line| line.matches("assert_non_uniform_crop").count())
            .sum();

        if count > 0 {
            violations.push(format!(
                "{rel} uses banned `assert_non_uniform_crop` ({count} times)"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "Banned `assert_non_uniform_crop` shortcut found in Web visual suites: {}.\n\
         Compare live captures against audited Desktop Graphical Processing Unit Interface (GPUI) golden references instead.",
        violations.join("; ")
    );
}
