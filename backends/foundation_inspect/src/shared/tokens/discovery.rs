//! Upward `DESIGN.md` discovery, boundary enforcement, monorepo ownership, and sidecar loading.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::shared::tokens::parser::{
    build_design_system_record, parse_frontmatter, DesignSystemRecord,
};

const DESIGN_NAMES: &[&str] = &["DESIGN.md", "Design.md", "design.md"];
const SIDECAR_NAMES: &[&str] = &["DESIGN.json", "Design.json", "design.json"];
const FALLBACK_DIRS: &[&str] = &[".agents/context", "docs"];
const PROJECT_ROOT_MARKERS: &[&str] = &[".git", "package.json", ".impeccable"];
const MONOREPO_MARKERS: &[&str] = &["pnpm-workspace.yaml", "turbo.json", "nx.json", "lerna.json"];
const SIDECAR_STALE_MS: u64 = 1000;

/// Resolved `DESIGN.md` path and its containing context directory.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DesignMdLocation {
    /// Absolute path to the discovered `DESIGN.md`, `Design.md`, or `design.md` file.
    pub path: PathBuf,
    /// Directory containing the discovered file (root, `.agents/context`, or `docs`).
    pub context_dir: PathBuf,
}

/// Result of an upward design-root discovery walk.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DesignRootLocation {
    /// Directory returned by the walk or project boundary.
    pub dir: PathBuf,
    /// True when `dir` supplies a governing `DESIGN.md` record.
    pub has_design: bool,
    /// True when discovery crossed a project boundary through an owning monorepo root.
    pub monorepo_owned: bool,
}

/// Resolve the starting directory for upward `DESIGN.md` discovery.
#[must_use]
pub fn design_system_start_dir(target_path: &Path, cwd: &Path) -> PathBuf {
    let abs = normalize_path(&resolve_against(cwd, target_path));
    match fs::metadata(&abs) {
        Ok(meta) => {
            if meta.is_dir() {
                abs
            } else {
                abs.parent().map_or(abs.clone(), Path::to_path_buf)
            }
        }
        Err(_) => {
            if abs.extension().is_some() {
                abs.parent().map_or(abs.clone(), Path::to_path_buf)
            } else {
                abs
            }
        }
    }
}

/// Check `dir` root, `.agents/context`, and `docs` for `DESIGN.md`, `Design.md`, or `design.md`.
#[must_use]
pub fn resolve_design_md_path(dir: &Path) -> Option<DesignMdLocation> {
    if let Some(found) = first_existing_file(dir, DESIGN_NAMES) {
        return Some(DesignMdLocation {
            path: found,
            context_dir: dir.to_path_buf(),
        });
    }
    for rel in FALLBACK_DIRS {
        let sub = dir.join(rel);
        if let Some(found) = first_existing_file(&sub, DESIGN_NAMES) {
            return Some(DesignMdLocation {
                path: found,
                context_dir: sub,
            });
        }
    }
    None
}

/// Resolve the first existing sidecar file in precedence order.
///
/// Order:
/// 1. `<design_root>/.workbenches/<workbench>/design/core/design.json` (when `workbench` is set)
/// 2. `<design_root>/DESIGN.json`, `Design.json`, or `design.json`
/// 3. `<context_dir>/DESIGN.json`, `Design.json`, or `design.json`
#[must_use]
pub fn resolve_design_sidecar_path(
    design_root: &Path,
    context_dir: &Path,
    workbench: Option<&str>,
) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(wb) = workbench.filter(|name| !name.trim().is_empty()) {
        candidates.push(
            design_root
                .join(".workbenches")
                .join(wb.trim())
                .join("design")
                .join("core")
                .join("design.json"),
        );
    } else if let Ok(entries) = fs::read_dir(design_root.join(".workbenches")) {
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        names.sort();
        for wb in names {
            candidates.push(
                design_root
                    .join(".workbenches")
                    .join(wb)
                    .join("design")
                    .join("core")
                    .join("design.json"),
            );
        }
    }
    for name in SIDECAR_NAMES {
        candidates.push(design_root.join(name));
    }
    for name in SIDECAR_NAMES {
        let ctx_candidate = context_dir.join(name);
        if !candidates.contains(&ctx_candidate) {
            candidates.push(ctx_candidate);
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Walk upward from `start_dir` to find the governing design root without crossing unrelated boundaries.
#[must_use]
pub fn find_design_root(
    start_dir: &Path,
    cwd: &Path,
    home: Option<&Path>,
) -> Option<DesignRootLocation> {
    let mut dir = normalize_path(&resolve_against(cwd, start_dir));
    let home_dirs = home.map_or_else(Vec::new, |path| home_dir_forms(cwd, path));
    let mut boundary: Option<DesignRootLocation> = None;

    loop {
        if boundary.is_none() && resolve_design_md_path(&dir).is_some() {
            return Some(DesignRootLocation {
                dir,
                has_design: true,
                monorepo_owned: false,
            });
        }
        if let Some(bound) = &boundary {
            if !path_in_list(&dir, &home_dirs) && is_monorepo_root(&dir) {
                if monorepo_owns_path(&dir, &bound.dir) {
                    let has_design = resolve_design_md_path(&dir).is_some();
                    return Some(DesignRootLocation {
                        dir,
                        has_design,
                        monorepo_owned: true,
                    });
                }
                return boundary;
            }
            if dir.join(".git").exists() {
                return boundary;
            }
        } else if PROJECT_ROOT_MARKERS
            .iter()
            .any(|marker| dir.join(marker).exists())
        {
            boundary = Some(DesignRootLocation {
                dir: dir.clone(),
                has_design: false,
                monorepo_owned: false,
            });
            if is_monorepo_root(&dir) || dir.join(".git").exists() {
                return boundary;
            }
        }
        if path_in_list(&dir, &home_dirs) {
            return boundary;
        }
        let Some(parent) = dir.parent() else {
            return boundary;
        };
        if parent == dir {
            return boundary;
        }
        dir = parent.to_path_buf();
    }
}

/// Discover `DESIGN.md` and optional `design.json` sidecar from `target_path` and build the record.
///
/// Returns `None` when no `DESIGN.md` exists inside the project boundary or owning monorepo root.
#[must_use]
pub fn load_design_system(
    target_path: &Path,
    cwd: &Path,
    home: Option<&Path>,
    workbench: Option<&str>,
) -> Option<DesignSystemRecord> {
    let start = design_system_start_dir(target_path, cwd);
    let root = find_design_root(&start, cwd, home)?;
    if !root.has_design {
        return None;
    }
    let md_loc = resolve_design_md_path(&root.dir)?;
    let md_text = fs::read_to_string(&md_loc.path).ok()?;
    let frontmatter = parse_frontmatter(&md_text)?;

    let sidecar_path = resolve_design_sidecar_path(&root.dir, &md_loc.context_dir, workbench);
    let sidecar_json: Option<Value> = sidecar_path
        .as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok());

    let md_newer_than_json = sidecar_path
        .as_ref()
        .is_some_and(|sidecar| is_md_newer_than_sidecar(&md_loc.path, sidecar));

    let mut record = build_design_system_record(&frontmatter, sidecar_json.as_ref());
    record.design_md_path = Some(md_loc.path.to_string_lossy().into_owned());
    record.sidecar_path = sidecar_path.map(|path| path.to_string_lossy().into_owned());
    record.md_newer_than_json = md_newer_than_json;
    Some(record)
}

/// Return true when `dir` declares a positive workspace pattern or a monorepo marker with `apps`/`packages`.
#[must_use]
pub fn is_monorepo_root(dir: &Path) -> bool {
    let (impeccable, pkg_mgr) = read_workspace_pattern_groups(dir);
    let has_positive = impeccable
        .iter()
        .chain(pkg_mgr.iter())
        .any(|pat| !pat.trim().starts_with('!'));
    if has_positive {
        return true;
    }
    let has_marker = MONOREPO_MARKERS
        .iter()
        .any(|marker| dir.join(marker).exists());
    has_marker && (dir.join("apps").is_dir() || dir.join("packages").is_dir())
}

/// Return true when monorepo root `root_dir` owns bounded directory `target_dir`.
#[must_use]
pub fn monorepo_owns_path(root_dir: &Path, target_dir: &Path) -> bool {
    let Ok(rel) = target_dir.strip_prefix(root_dir) else {
        return false;
    };
    let segments: Vec<String> = rel
        .components()
        .filter_map(|comp| match comp {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if segments.is_empty() {
        return false;
    }

    let (impeccable, pkg_mgr) = read_workspace_pattern_groups(root_dir);
    if let Some(verdict) = eval_pattern_group(&impeccable, &segments) {
        return verdict;
    }
    if let Some(verdict) = eval_pattern_group(&pkg_mgr, &segments) {
        return verdict;
    }
    let any_non_negated = impeccable
        .iter()
        .chain(pkg_mgr.iter())
        .any(|raw| !normalize_pattern(raw).is_some_and(|(neg, _)| neg));
    if any_non_negated {
        return false;
    }
    segments.len() >= 2 && matches!(segments[0].as_str(), "apps" | "packages")
}

fn eval_pattern_group(patterns: &[String], segments: &[String]) -> Option<bool> {
    let mut matched_positive = false;
    let mut matched_negative = false;
    for raw in patterns {
        let Some((negated, pat)) = normalize_pattern(raw) else {
            continue;
        };
        if glob_matches_segments(&pat, segments) {
            if negated {
                matched_negative = true;
            } else {
                matched_positive = true;
            }
        }
    }
    if matched_negative {
        Some(false)
    } else if matched_positive {
        Some(true)
    } else {
        None
    }
}

fn normalize_pattern(raw: &str) -> Option<(bool, String)> {
    let mut text = raw.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text = &text[1..text.len() - 1];
    }
    let (negated, rest) = match text.strip_prefix('!') {
        Some(stripped) => (true, stripped.trim()),
        None => (false, text),
    };
    let stripped = rest
        .strip_prefix("./")
        .unwrap_or(rest)
        .trim_end_matches('/');
    if stripped.is_empty() {
        return None;
    }
    Some((negated, stripped.to_string()))
}

fn glob_matches_segments(pattern: &str, segments: &[String]) -> bool {
    let pat_segs: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    glob_match_slice(&pat_segs, segments)
}

fn glob_match_slice(pat: &[&str], segs: &[String]) -> bool {
    match (pat.first(), segs.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            glob_match_slice(&pat[1..], segs)
                || (!segs.is_empty() && glob_match_slice(pat, &segs[1..]))
        }
        (Some(p), Some(s)) => segment_matches(p, s) && glob_match_slice(&pat[1..], &segs[1..]),
        _ => false,
    }
}

fn segment_matches(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if !pattern.contains('*') {
        return pattern == text;
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    let mut pos = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if idx == 0 {
            if !text.starts_with(part) {
                return false;
            }
            pos = part.len();
        } else if idx == parts.len() - 1 {
            return text[pos..].ends_with(part);
        } else if let Some(found) = text[pos..].find(part) {
            pos += found + part.len();
        } else {
            return false;
        }
    }
    true
}

fn read_workspace_pattern_groups(dir: &Path) -> (Vec<String>, Vec<String>) {
    let mut impeccable = Vec::new();
    for file in ["config.json", "config.local.json"] {
        if let Ok(raw) = fs::read_to_string(dir.join(".impeccable").join(file)) {
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw) {
                if let Some(Value::Array(arr)) = map.get("projectRoots") {
                    for entry in arr {
                        if let Value::String(text) = entry {
                            let trimmed = text.trim();
                            if !trimmed.is_empty() {
                                impeccable.push(trimmed.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let mut pkg_mgr = Vec::new();
    if let Ok(raw) = fs::read_to_string(dir.join("package.json")) {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw) {
            match map.get("workspaces") {
                Some(Value::Array(arr)) => push_js_string_array(&mut pkg_mgr, arr),
                Some(Value::Object(obj)) => {
                    if let Some(Value::Array(arr)) = obj.get("packages") {
                        push_js_string_array(&mut pkg_mgr, arr);
                    }
                }
                _ => {}
            }
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("lerna.json")) {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw) {
            if let Some(Value::Array(arr)) = map.get("packages") {
                push_js_string_array(&mut pkg_mgr, arr);
            }
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("pnpm-workspace.yaml")) {
        pkg_mgr.extend(parse_pnpm_workspace_packages(&raw));
    }

    (impeccable, pkg_mgr)
}

fn push_js_string_array(out: &mut Vec<String>, arr: &[Value]) {
    for value in arr {
        match value {
            Value::String(text) => out.push(text.clone()),
            Value::Null => out.push("null".into()),
            Value::Bool(flag) => out.push(flag.to_string()),
            Value::Number(num) => out.push(num.to_string()),
            Value::Object(_) => out.push("[object Object]".into()),
            Value::Array(items) => {
                let joined: Vec<String> = items
                    .iter()
                    .map(|item| match item {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .collect();
                out.push(joined.join(","));
            }
        }
    }
}

fn parse_pnpm_workspace_packages(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_packages = false;
    for raw_line in raw.lines() {
        let stripped_cr = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let no_comment = strip_inline_hash_comment(stripped_cr);
        let line = no_comment.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("packages:") {
            let trimmed_rest = rest.trim();
            if trimmed_rest.starts_with('[') && trimmed_rest.ends_with(']') {
                let inner = &trimmed_rest[1..trimmed_rest.len() - 1];
                for part in inner.split(',') {
                    let cleaned = unquote_edge(part.trim());
                    if !cleaned.is_empty() {
                        out.push(cleaned.to_string());
                    }
                }
                break;
            }
            if trimmed_rest.is_empty() {
                in_packages = true;
            }
            continue;
        }
        if in_packages {
            if let Some(item) = line.strip_prefix('-') {
                let cleaned = unquote_edge(item.trim());
                if !cleaned.is_empty() {
                    out.push(cleaned.to_string());
                }
            } else if is_yaml_top_level_key(line) {
                break;
            }
        }
    }
    out
}

fn is_yaml_top_level_key(line: &str) -> bool {
    let Some((key, _)) = line.split_once(':') else {
        return false;
    };
    !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn strip_inline_hash_comment(line: &str) -> &str {
    let mut quote = None;
    let mut prev_ws = false;
    for (idx, ch) in line.char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '#' && prev_ws {
            return &line[..idx];
        }
        prev_ws = ch.is_whitespace();
    }
    line
}

fn unquote_edge(text: &str) -> &str {
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        &text[1..text.len() - 1]
    } else {
        text
    }
}

fn is_md_newer_than_sidecar(md_path: &Path, sidecar_path: &Path) -> bool {
    let Ok(md_time) = fs::metadata(md_path).and_then(|meta| meta.modified()) else {
        return false;
    };
    let Ok(json_time) = fs::metadata(sidecar_path).and_then(|meta| meta.modified()) else {
        return false;
    };
    md_time
        .duration_since(json_time)
        .is_ok_and(|delta| delta > Duration::from_millis(SIDECAR_STALE_MS))
}

fn first_existing_file(dir: &Path, names: &[&str]) -> Option<PathBuf> {
    names
        .iter()
        .map(|name| dir.join(name))
        .find(|p| p.is_file())
}

fn resolve_against(cwd: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn home_dir_forms(cwd: &Path, home: &Path) -> Vec<PathBuf> {
    let resolved = normalize_path(&resolve_against(cwd, home));
    let mut forms = vec![resolved.clone()];
    if let Ok(real) = fs::canonicalize(&resolved) {
        if !forms.contains(&real) {
            forms.push(real);
        }
    }
    forms
}

fn path_in_list(path: &Path, list: &[PathBuf]) -> bool {
    if list.iter().any(|entry| entry == path) {
        return true;
    }
    if let Ok(real) = fs::canonicalize(path) {
        return list.iter().any(|entry| entry == &real);
    }
    false
}
