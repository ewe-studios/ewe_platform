//! Custom YAML frontmatter subset parser, sidecar allowlist builder, and token normalizers.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};

use crate::shared::paint::{parse_css_color, RgbaColor};
use crate::shared::{collapse_whitespace_trimmed, javascript_space};

/// The 17 generic Cascading Style Sheets (CSS) font families excluded from font allowlists.
pub const GENERIC_FONTS: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "inherit",
    "initial",
    "unset",
    "revert",
    "system-ui",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
];

/// One allowed font-size ramp step resolved to pixels (px) at a 16 px root.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AllowedFontSize {
    /// Original normalized literal string (for example `"1rem"` or `"16px"`).
    pub value: String,
    /// Pixel size resolved at a 16 px root.
    pub px: f64,
    /// True when this step came from a fluid `clamp()` endpoint.
    pub fluid: bool,
}

/// One allowed palette or tonal-ramp color with its source token labels.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AllowedColor {
    /// Rounded `"r,g,b"` deduplication key.
    pub key: String,
    /// Parsed 8-bit standard Red Green Blue (sRGB) color and alpha.
    pub color: RgbaColor,
    /// Source token paths (for example `"colors.primary"` or `"sidecar.signal.tonalRamp[0]"`).
    pub labels: Vec<String>,
}

/// One allowed border radius step resolved to px at a 16 px root.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AllowedRadius {
    /// Source token name (for example `"sm"` or `"sidecar.card.canonical"`).
    pub name: String,
    /// Original trimmed length string.
    pub value: String,
    /// Resolved pixel length.
    pub px: f64,
}

/// Normalized design system allowlists built from `DESIGN.md` frontmatter and optional sidecar.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent presence and staleness flags on the serialized design record"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct DesignSystemRecord {
    /// Absolute path to the discovered `DESIGN.md`, when loaded from disk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_md_path: Option<String>,
    /// Absolute path to the resolved `design.json` sidecar, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidecar_path: Option<String>,
    /// True when `DESIGN.md` modification time exceeds the sidecar by more than 1000 ms.
    pub md_newer_than_json: bool,
    /// Normalized lowercase primary fonts declared in `typography.*.fontFamily`.
    pub allowed_fonts: Vec<String>,
    /// True when at least one non-generic font family is declared.
    pub has_fonts: bool,
    /// Resolved font-size ramp steps from `typography.scale` and `typography.*.fontSize`.
    pub allowed_font_sizes: Vec<AllowedFontSize>,
    /// True when at least one non-fluid font-size step exists.
    pub has_font_sizes: bool,
    /// Deduplicated palette and tonal-ramp colors from `colors.*` and `colorMeta`.
    pub allowed_colors: Vec<AllowedColor>,
    /// Shadow colors extracted from sidecar `extensions.shadows`.
    pub allowed_shadow_colors: Vec<RgbaColor>,
    /// True when at least one palette or tonal-ramp color exists.
    pub has_colors: bool,
    /// Allowed border radii from `rounded.*` and sidecar `roundedMeta`.
    pub allowed_radii: Vec<AllowedRadius>,
    /// True when `rounded` or `roundedMeta` declares a pill radius.
    pub has_pill_radius: bool,
    /// True when at least one radius token exists.
    pub has_radii: bool,
}

/// Parse the leading `---` delimited YAML frontmatter block from a `DESIGN.md` document.
#[must_use]
pub fn parse_frontmatter(md: &str) -> Option<Map<String, Value>> {
    let lines: Vec<&str> = md
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    if lines.first().copied().unwrap_or("").trim() != "---" {
        return None;
    }
    let end = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(idx, _)| idx)?;
    Some(parse_yaml_subset(&lines[1..end].join("\n")))
}

/// Parse the closed `DESIGN.md` YAML subset (nested mappings, scalars, and comments).
#[must_use]
pub fn parse_yaml_subset(yaml: &str) -> Map<String, Value> {
    let mut root = Map::new();
    let mut stack: Vec<(i64, Vec<String>)> = vec![(-1, Vec::new())];
    for raw in yaml
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
    {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent_bytes = raw
            .bytes()
            .take_while(|byte| matches!(byte, b' ' | b'\t'))
            .count();
        #[allow(
            clippy::cast_possible_wrap,
            reason = "Indentation width is far smaller than i64::MAX"
        )]
        let indent = raw[..indent_bytes]
            .chars()
            .map(char::len_utf16)
            .sum::<usize>() as i64;
        let content = &raw[indent_bytes..];
        let Some(colon_idx) = find_top_level_colon(content) else {
            continue;
        };
        while stack.len() > 1 && stack.last().is_some_and(|top| top.0 >= indent) {
            stack.pop();
        }
        let key = unquote_yaml_key(content[..colon_idx].trim()).to_string();
        let rest = strip_inline_yaml_comment(content[colon_idx + 1..].trim());
        let parent_path = stack.last().map_or_else(Vec::new, |top| top.1.clone());
        let parent = get_path_mut(&mut root, &parent_path);
        if rest.is_empty() {
            parent.insert(key.clone(), Value::Object(Map::new()));
            let mut next_path = parent_path;
            next_path.push(key);
            stack.push((indent, next_path));
        } else {
            parent.insert(key, parse_yaml_scalar(&rest));
        }
    }
    root
}

fn find_top_level_colon(line: &str) -> Option<usize> {
    let mut quote = None;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quote == Some('"') && ch == '\\' {
            escaped = true;
            continue;
        }
        if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() && (ch == '"' || ch == '\'') {
            quote = Some(ch);
        } else if quote.is_none() && ch == ':' {
            return Some(idx);
        }
    }
    None
}

fn unquote_yaml_key(raw: &str) -> &str {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        &raw[1..raw.len() - 1]
    } else {
        raw
    }
}

fn strip_inline_yaml_comment(value: &str) -> String {
    let mut quote = None;
    let mut escaped = false;
    let mut prev_ws = false;
    for (idx, ch) in value.char_indices() {
        if escaped {
            escaped = false;
            prev_ws = false;
            continue;
        }
        if quote == Some('"') && ch == '\\' {
            escaped = true;
            prev_ws = false;
            continue;
        }
        if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() && (ch == '"' || ch == '\'') {
            quote = Some(ch);
        } else if quote.is_none() && ch == '#' && prev_ws {
            return value[..idx].trim_end().to_string();
        }
        prev_ws = javascript_space(ch);
    }
    value.trim_end().to_string()
}

fn get_path_mut<'a>(
    root: &'a mut Map<String, Value>,
    path: &[String],
) -> &'a mut Map<String, Value> {
    let mut cur = root;
    for key in path {
        let entry = cur
            .entry(key.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        cur = entry
            .as_object_mut()
            .expect("entry was ensured to be an object");
    }
    cur
}

fn parse_yaml_scalar(raw: &str) -> Value {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        return Value::String(unescape_yaml_double_quoted(&s[1..s.len() - 1]));
    }
    if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        return Value::String(s[1..s.len() - 1].replace("''", "'"));
    }
    match s {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        "null" | "~" => return Value::Null,
        _ => {}
    }
    if is_yaml_int(s) {
        if let Ok(int_val) = s.parse::<i64>() {
            return Value::Number(Number::from(int_val));
        }
    }
    if is_yaml_float(s) {
        if let Ok(float_val) = s.parse::<f64>() {
            if let Some(num) = Number::from_f64(float_val) {
                return Value::Number(num);
            }
        }
    }
    Value::String(s.to_string())
}

fn is_yaml_int(s: &str) -> bool {
    let rest = s.strip_prefix('-').unwrap_or(s);
    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())
}

fn is_yaml_float(s: &str) -> bool {
    let rest = s.strip_prefix('-').unwrap_or(s);
    let Some((before, after)) = rest.split_once('.') else {
        return false;
    };
    !after.is_empty()
        && before.bytes().all(|b| b.is_ascii_digit())
        && after.bytes().all(|b| b.is_ascii_digit())
}

fn unescape_yaml_double_quoted(body: &str) -> String {
    let chars: Vec<char> = body.chars().collect();
    let mut out = String::new();
    let mut idx = 0usize;
    while idx < chars.len() {
        let ch = chars[idx];
        if ch != '\\' || idx + 1 == chars.len() {
            out.push(ch);
            idx += 1;
            continue;
        }
        let next = chars[idx + 1];
        if let Some(simple) = yaml_simple_escape(next) {
            out.push(simple);
            idx += 2;
            continue;
        }
        let hex_len = match next {
            'x' => Some(2usize),
            'u' => Some(4usize),
            'U' => Some(8usize),
            _ => None,
        };
        if let Some(len) = hex_len {
            if idx + 2 + len <= chars.len() {
                let slice: String = chars[idx + 2..idx + 2 + len].iter().collect();
                if slice.bytes().all(|b| b.is_ascii_hexdigit()) {
                    if let Ok(code) = u32::from_str_radix(&slice, 16) {
                        if code <= 0x0010_FFFF {
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                            idx += 2 + len;
                            continue;
                        }
                    }
                }
            }
        }
        out.push('\\');
        idx += 1;
    }
    out
}

const fn yaml_simple_escape(ch: char) -> Option<char> {
    Some(match ch {
        '0' => '\0',
        'a' => '\x07',
        'b' => '\x08',
        't' => '\t',
        'n' => '\n',
        'v' => '\x0B',
        'f' => '\x0C',
        'r' => '\r',
        'e' => '\x1b',
        ' ' => ' ',
        '"' => '"',
        '/' => '/',
        '\\' => '\\',
        'N' => '\u{85}',
        '_' => '\u{a0}',
        'L' => '\u{2028}',
        'P' => '\u{2029}',
        _ => return None,
    })
}

/// Build all four normalized allowlists from `DESIGN.md` frontmatter and optional `design.json` sidecar.
#[must_use]
pub fn build_design_system_record(
    frontmatter: &Map<String, Value>,
    sidecar: Option<&Value>,
) -> DesignSystemRecord {
    let mut record = DesignSystemRecord::default();
    add_typography_fonts(&mut record, frontmatter.get("typography"));
    add_typography_sizes(&mut record, frontmatter.get("typography"));
    add_color_object(&mut record, frontmatter.get("colors"), "colors");
    add_sidecar_colors(&mut record, sidecar);
    add_sidecar_shadows(&mut record, sidecar);
    add_rounded_scale(&mut record, frontmatter.get("rounded"));
    add_sidecar_radii(&mut record, sidecar);

    record.has_fonts = !record.allowed_fonts.is_empty();
    record.has_font_sizes = record.allowed_font_sizes.iter().any(|step| !step.fluid);
    record.has_colors = !record.allowed_colors.is_empty();
    record.has_radii = !record.allowed_radii.is_empty();
    record
}

/// Normalize one CSS font family name for exact comparison.
#[must_use]
pub fn normalize_font_name(value: &str) -> String {
    let trimmed = strip_important_tail(value.trim()).trim();
    let unquoted = trimmed
        .strip_prefix(['"', '\''])
        .unwrap_or(trimmed)
        .strip_suffix(['"', '\''])
        .unwrap_or(trimmed);
    let plus_spaced = unquoted.replace('+', " ");
    collapse_whitespace_trimmed(&plus_spaced).to_ascii_lowercase()
}

/// Split a CSS font stack on top-level commas and normalize each family name.
#[must_use]
pub fn split_font_stack(stack: &str) -> Vec<String> {
    let cleaned = strip_important_tail(stack);
    split_top_level(cleaned, |ch| ch == ',')
        .into_iter()
        .map(|part| normalize_font_name(&part))
        .filter(|name| !name.is_empty())
        .collect()
}

/// Return the normalized primary non-generic font family from `stack`, or empty when unjudgeable.
#[must_use]
pub fn primary_font(stack: &str) -> String {
    if stack.is_empty() || contains_var_ci(stack) || !is_literal_font_stack(stack) {
        return String::new();
    }
    split_font_stack(stack)
        .into_iter()
        .find(|font| !GENERIC_FONTS.contains(&font.as_str()))
        .unwrap_or_default()
}

fn is_literal_font_stack(stack: &str) -> bool {
    if stack.contains(['$', '`', '{', '}']) || stack.contains("||") {
        return false;
    }
    let bytes = stack.as_bytes();
    for idx in 1..bytes.len().saturating_sub(1) {
        if bytes[idx] == b'+'
            && bytes[idx - 1].is_ascii_whitespace()
            && bytes[idx + 1].is_ascii_whitespace()
        {
            return false;
        }
    }
    true
}

fn split_declared_font_stack(stack: &str) -> Vec<String> {
    let cleaned = strip_important_tail(stack);
    let mut fonts = Vec::new();
    for part in split_top_level(cleaned, |ch| ch == ',') {
        let trimmed = part.trim();
        let is_var = trimmed
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("var("));
        if is_var && trimmed.ends_with(')') {
            let args = split_top_level(&trimmed[4..trimmed.len() - 1], |ch| ch == ',');
            if args.len() > 1 {
                fonts.extend(split_declared_font_stack(&args[1..].join(",")));
            }
            continue;
        }
        let font = normalize_font_name(trimmed);
        if !font.is_empty() {
            fonts.push(font);
        }
    }
    fonts
}

fn add_typography_fonts(record: &mut DesignSystemRecord, typography: Option<&Value>) {
    let Some(Value::Object(typography)) = typography else {
        return;
    };
    for role in typography.values() {
        let Some(role_obj) = role.as_object() else {
            continue;
        };
        let Some(Value::String(ff)) = role_obj.get("fontFamily") else {
            continue;
        };
        for font in split_declared_font_stack(ff) {
            if !GENERIC_FONTS.contains(&font.as_str()) && !record.allowed_fonts.contains(&font) {
                record.allowed_fonts.push(font);
            }
        }
    }
}

/// Resolve a CSS length string (`px`, `rem`, `em`, `%`, or unitless) to pixels against `font_size_px`.
#[must_use]
pub fn resolve_length_px(value: &str, font_size_px: f64) -> Option<f64> {
    let text = value.trim().to_ascii_lowercase();
    if text.is_empty() || matches!(text.as_str(), "normal" | "auto" | "inherit") {
        return None;
    }
    if let Some(num_str) = text.strip_suffix("px") {
        let num = num_str.trim().parse::<f64>().ok()?;
        return num.is_finite().then_some(num);
    }
    if let Some(num_str) = text.strip_suffix("rem") {
        let num = num_str.trim().parse::<f64>().ok()?;
        return num.is_finite().then_some(num * 16.0);
    }
    if let Some(num_str) = text.strip_suffix("em") {
        let num = num_str.trim().parse::<f64>().ok()?;
        return num.is_finite().then_some(num * font_size_px);
    }
    if let Some(num_str) = text.strip_suffix('%') {
        let num = num_str.trim().parse::<f64>().ok()?;
        return num.is_finite().then_some((num / 100.0) * font_size_px);
    }
    let num = text.parse::<f64>().ok()?;
    num.is_finite().then_some(num * font_size_px)
}

pub(super) fn is_font_size_literal(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    let Some(num) = lower
        .strip_suffix("px")
        .or_else(|| lower.strip_suffix("rem"))
    else {
        return false;
    };
    let digits = num.strip_prefix('-').unwrap_or(num);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

pub(super) fn parse_clamp_args(raw: &str) -> Option<Vec<String>> {
    let trimmed = raw.trim();
    if trimmed.len() < 7 || !trimmed[..6].eq_ignore_ascii_case("clamp(") || !trimmed.ends_with(')')
    {
        return None;
    }
    let args = split_top_level(&trimmed[6..trimmed.len() - 1], |ch| ch == ',');
    (args.len() == 3).then_some(args)
}

fn add_font_size_step(record: &mut DesignSystemRecord, raw: &str, fluid: bool) {
    let text = raw.trim().to_ascii_lowercase();
    if !is_font_size_literal(&text) {
        return;
    }
    let Some(px) = resolve_length_px(&text, 16.0) else {
        return;
    };
    if !px.is_finite() || px <= 0.0 {
        return;
    }
    record.allowed_font_sizes.push(AllowedFontSize {
        value: text,
        px,
        fluid,
    });
}

fn add_typography_sizes(record: &mut DesignSystemRecord, typography: Option<&Value>) {
    let Some(Value::Object(typography)) = typography else {
        return;
    };
    if let Some(Value::Object(scale)) = typography.get("scale") {
        for value in scale.values() {
            if let Some(text) = value_as_scalar_string(value) {
                add_font_size_step(record, &text, false);
            }
        }
    }
    for (name, role) in typography {
        if name == "scale" {
            continue;
        }
        let Some(role_obj) = role.as_object() else {
            continue;
        };
        let Some(raw) = role_obj.get("fontSize").and_then(value_as_scalar_string) else {
            continue;
        };
        if let Some(args) = parse_clamp_args(&raw) {
            add_font_size_step(record, &args[0], true);
            add_font_size_step(record, &args[2], true);
        } else {
            add_font_size_step(record, &raw, false);
        }
    }
}

/// Parse a CSS color string into 8-bit sRGB channels and alpha (`#hex`, `rgb`, `hsl`, `oklch`, `oklab`, `lch`, `lab`, `hwb`, `color()`, `color-mix()`, named).
#[must_use]
pub fn parse_design_color(value: &str) -> Option<RgbaColor> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "transparent" | "currentcolor" | "inherit" | "initial"
    ) {
        return None;
    }
    if let Some(parsed) = parse_css_color(&lower) {
        return Some(parsed);
    }
    if let Some(inner) = lower
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch_fn(inner);
    }
    if let Some(inner) = lower
        .strip_prefix("oklab(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklab_fn(inner);
    }
    if let Some(inner) = lower
        .strip_prefix("color(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_color_space_fn(inner);
    }
    if let Some(inner) = lower
        .strip_prefix("color-mix(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_color_mix_fn(inner);
    }
    None
}

fn encode_srgb_channel(linear: f64) -> f64 {
    let clamped = if linear.is_finite() {
        linear.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let encoded = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0 + 0.5).floor()
}

fn oklab_to_rgba(lightness: f64, axis_a: f64, axis_b: f64, alpha: f64) -> RgbaColor {
    let l_cone = lightness + 0.396_337_777_4 * axis_a + 0.215_803_757_3 * axis_b;
    let m_cone = lightness - 0.105_561_345_8 * axis_a - 0.063_854_172_8 * axis_b;
    let s_cone = lightness - 0.089_484_177_5 * axis_a - 1.291_485_548_0 * axis_b;
    let l3 = l_cone * l_cone * l_cone;
    let m3 = m_cone * m_cone * m_cone;
    let s3 = s_cone * s_cone * s_cone;
    let red = 4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3;
    let green = -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3;
    let blue = -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3;
    RgbaColor::rgba(
        encode_srgb_channel(red),
        encode_srgb_channel(green),
        encode_srgb_channel(blue),
        alpha,
    )
}

fn parse_alpha_part(raw: Option<&str>) -> Option<f64> {
    let Some(token) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Some(1.0);
    };
    if token.eq_ignore_ascii_case("none") {
        return Some(1.0);
    }
    if let Some(pct) = token.strip_suffix('%') {
        let val = pct.parse::<f64>().ok()?;
        return val.is_finite().then_some((val / 100.0).clamp(0.0, 1.0));
    }
    let val = token.parse::<f64>().ok()?;
    val.is_finite().then_some(val.clamp(0.0, 1.0))
}

fn parse_oklch_fn(inner: &str) -> Option<RgbaColor> {
    let (body, alpha_part) = match inner.split_once('/') {
        Some((left, right)) => (left, Some(right)),
        None => (inner, None),
    };
    let parts: Vec<&str> = body
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() != 3 {
        return None;
    }
    let l = if let Some(pct) = parts[0].strip_suffix('%') {
        pct.parse::<f64>().ok()? / 100.0
    } else {
        parts[0].parse::<f64>().ok()?
    };
    if parts[1].ends_with('%') {
        return None;
    }
    let c = parts[1].parse::<f64>().ok()?;
    let h = parts[2]
        .strip_suffix("deg")
        .unwrap_or(parts[2])
        .parse::<f64>()
        .ok()?;
    let alpha = parse_alpha_part(alpha_part)?;
    let rad = h.to_radians();
    Some(oklab_to_rgba(l, c * rad.cos(), c * rad.sin(), alpha))
}

fn parse_oklab_fn(inner: &str) -> Option<RgbaColor> {
    let (body, alpha_part) = match inner.split_once('/') {
        Some((left, right)) => (left, Some(right)),
        None => (inner, None),
    };
    let parts: Vec<&str> = body
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() != 3 {
        return None;
    }
    let l = if let Some(pct) = parts[0].strip_suffix('%') {
        pct.parse::<f64>().ok()? / 100.0
    } else {
        parts[0].parse::<f64>().ok()?
    };
    let parse_ab = |tok: &str| -> Option<f64> {
        if let Some(pct) = tok.strip_suffix('%') {
            Some(pct.parse::<f64>().ok()? * 0.004)
        } else {
            tok.parse::<f64>().ok()
        }
    };
    let a = parse_ab(parts[1])?;
    let b = parse_ab(parts[2])?;
    let alpha = parse_alpha_part(alpha_part)?;
    Some(oklab_to_rgba(l, a, b, alpha))
}

fn parse_color_space_fn(inner: &str) -> Option<RgbaColor> {
    let (body, alpha_part) = match inner.split_once('/') {
        Some((left, right)) => (left, Some(right)),
        None => (inner, None),
    };
    let parts: Vec<&str> = body.split_whitespace().collect();
    if parts.len() != 4 {
        return None;
    }
    let parse_chan = |tok: &str| -> Option<f64> {
        if tok.eq_ignore_ascii_case("none") {
            return Some(0.0);
        }
        if let Some(pct) = tok.strip_suffix('%') {
            Some(pct.parse::<f64>().ok()? / 100.0)
        } else {
            tok.parse::<f64>().ok()
        }
    };
    let c1 = parse_chan(parts[1])?;
    let c2 = parse_chan(parts[2])?;
    let c3 = parse_chan(parts[3])?;
    let alpha = parse_alpha_part(alpha_part)?;
    match parts[0] {
        "srgb" => Some(RgbaColor::rgba(
            (c1.clamp(0.0, 1.0) * 255.0 + 0.5).floor(),
            (c2.clamp(0.0, 1.0) * 255.0 + 0.5).floor(),
            (c3.clamp(0.0, 1.0) * 255.0 + 0.5).floor(),
            alpha,
        )),
        "srgb-linear" => Some(RgbaColor::rgba(
            encode_srgb_channel(c1),
            encode_srgb_channel(c2),
            encode_srgb_channel(c3),
            alpha,
        )),
        "display-p3" => {
            let decode = |v: f64| {
                let sign = if v < 0.0 { -1.0 } else { 1.0 };
                let a = v.abs();
                sign * if a <= 0.04045 {
                    a / 12.92
                } else {
                    ((a + 0.055) / 1.055).powf(2.4)
                }
            };
            let lr = decode(c1);
            let lg = decode(c2);
            let lb = decode(c3);
            let r = 1.224_940_176_3 * lr - 0.224_940_176_3 * lg;
            let g = -0.042_056_954_7 * lr + 1.042_056_954_7 * lg;
            let b = -0.019_637_554_6 * lr - 0.078_636_045_6 * lg + 1.098_273_600_2 * lb;
            Some(RgbaColor::rgba(
                encode_srgb_channel(r),
                encode_srgb_channel(g),
                encode_srgb_channel(b),
                alpha,
            ))
        }
        _ => None,
    }
}

fn parse_color_mix_fn(inner: &str) -> Option<RgbaColor> {
    let args = split_top_level(inner, |ch| ch == ',');
    if args.len() != 3 || !args[0].to_ascii_lowercase().starts_with("in ") {
        return None;
    }
    let (c1, p1_opt) = parse_mix_component(&args[1])?;
    let (c2, p2_opt) = parse_mix_component(&args[2])?;
    let (p1, p2) = match (p1_opt, p2_opt) {
        (None, None) => (50.0, 50.0),
        (Some(p1), None) => (p1, 100.0 - p1),
        (None, Some(p2)) => (100.0 - p2, p2),
        (Some(p1), Some(p2)) => (p1, p2),
    };
    let sum = p1 + p2;
    if sum <= 0.0 {
        return None;
    }
    let w1 = p1 / sum;
    let w2 = p2 / sum;
    let alpha_scale = if sum < 100.0 { sum / 100.0 } else { 1.0 };
    let a1 = c1.alpha_or_one();
    let a2 = c2.alpha_or_one();
    let denom = a1 * w1 + a2 * w2;
    let alpha = (denom * alpha_scale).min(1.0);
    if alpha <= 0.0 || denom <= 0.0 {
        return Some(RgbaColor::rgba(0.0, 0.0, 0.0, 0.0));
    }
    let mix = |x1: f64, x2: f64| ((x1 * a1 * w1 + x2 * a2 * w2) / denom + 0.5).floor();
    Some(RgbaColor::rgba(
        mix(c1.r, c2.r),
        mix(c1.g, c2.g),
        mix(c1.b, c2.b),
        alpha,
    ))
}

fn parse_mix_component(raw: &str) -> Option<(RgbaColor, Option<f64>)> {
    let trimmed = raw.trim();
    let tokens = split_top_level(trimmed, char::is_whitespace);
    if tokens.len() == 1 {
        return Some((parse_mix_color(&tokens[0])?, None));
    }
    if tokens.len() == 2 {
        if let Some(pct) = tokens[1]
            .strip_suffix('%')
            .and_then(|s| s.parse::<f64>().ok())
        {
            return Some((parse_mix_color(&tokens[0])?, Some(pct)));
        }
        if let Some(pct) = tokens[0]
            .strip_suffix('%')
            .and_then(|s| s.parse::<f64>().ok())
        {
            return Some((parse_mix_color(&tokens[1])?, Some(pct)));
        }
    }
    None
}

fn parse_mix_color(token: &str) -> Option<RgbaColor> {
    if token.eq_ignore_ascii_case("transparent") {
        Some(RgbaColor::rgba(0.0, 0.0, 0.0, 0.0))
    } else {
        parse_design_color(token)
    }
}

fn color_key(color: RgbaColor) -> String {
    format!(
        "{:.0},{:.0},{:.0}",
        (color.r + 0.5).floor(),
        (color.g + 0.5).floor(),
        (color.b + 0.5).floor(),
    )
}

fn add_design_color(record: &mut DesignSystemRecord, value: &str, label: String) {
    let Some(parsed) = parse_design_color(value) else {
        return;
    };
    let key = color_key(parsed);
    if let Some(existing) = record
        .allowed_colors
        .iter_mut()
        .find(|entry| entry.key == key)
    {
        existing.labels.push(label);
    } else {
        record.allowed_colors.push(AllowedColor {
            key,
            color: parsed,
            labels: vec![label],
        });
    }
}

fn add_color_object(record: &mut DesignSystemRecord, colors: Option<&Value>, prefix: &str) {
    let Some(Value::Object(colors)) = colors else {
        return;
    };
    for (name, value) in colors {
        if let Value::String(text) = value {
            add_design_color(record, text, format!("{prefix}.{name}"));
        }
    }
}

fn add_sidecar_colors(record: &mut DesignSystemRecord, sidecar: Option<&Value>) {
    let Some(color_meta) = sidecar
        .and_then(|s| s.get("extensions"))
        .and_then(|e| e.get("colorMeta"))
        .and_then(Value::as_object)
    else {
        return;
    };
    for (name, meta) in color_meta {
        let Some(meta_obj) = meta.as_object() else {
            continue;
        };
        if let Some(Value::String(canonical)) = meta_obj.get("canonical") {
            add_design_color(record, canonical, format!("sidecar.{name}"));
        }
        if let Some(Value::Array(ramp)) = meta_obj.get("tonalRamp") {
            for (idx, item) in ramp.iter().enumerate() {
                if let Value::String(color_str) = item {
                    add_design_color(
                        record,
                        color_str,
                        format!("sidecar.{name}.tonalRamp[{idx}]"),
                    );
                }
            }
        }
    }
}

fn add_sidecar_shadows(record: &mut DesignSystemRecord, sidecar: Option<&Value>) {
    let Some(Value::Array(shadows)) = sidecar
        .and_then(|s| s.get("extensions"))
        .and_then(|e| e.get("shadows"))
    else {
        return;
    };
    for entry in shadows {
        let Some(Value::String(value)) = entry.get("value") else {
            continue;
        };
        for raw_color in extract_css_color_literals(value) {
            if let Some(parsed) = parse_design_color(&raw_color) {
                record.allowed_shadow_colors.push(parsed);
            }
        }
    }
}

fn extract_css_color_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        if bytes[idx] == b'#' {
            let start = idx;
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_hexdigit() {
                idx += 1;
            }
            let len = idx - start - 1;
            if (3..=8).contains(&len) {
                out.push(text[start..idx].to_string());
            }
            continue;
        }
        let rest = &text[idx..];
        let lower_prefix: String = rest
            .chars()
            .take(6)
            .collect::<String>()
            .to_ascii_lowercase();
        let is_fn = lower_prefix.starts_with("rgba(")
            || lower_prefix.starts_with("rgb(")
            || lower_prefix.starts_with("hsla(")
            || lower_prefix.starts_with("hsl(")
            || lower_prefix.starts_with("oklch(");
        if is_fn {
            if let Some(end_rel) = rest.find(')') {
                out.push(rest[..=end_rel].to_string());
                idx += end_rel + 1;
                continue;
            }
        }
        idx += 1;
    }
    out
}

fn add_rounded_scale(record: &mut DesignSystemRecord, rounded: Option<&Value>) {
    let Some(Value::Object(rounded)) = rounded else {
        return;
    };
    for (raw_name, value) in rounded {
        let name = unquote_yaml_key(raw_name).to_ascii_lowercase();
        add_rounded_token(record, &name, value, true);
    }
}

fn add_rounded_token(
    record: &mut DesignSystemRecord,
    name: &str,
    value: &Value,
    check_dotted_pill: bool,
) {
    let Some(raw) = value_as_scalar_string(value) else {
        return;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || contains_var_ci(trimmed) || trimmed.contains('%') {
        return;
    }
    let Some(px) = resolve_length_px(trimmed, 16.0) else {
        return;
    };
    if !px.is_finite() {
        return;
    }
    record.allowed_radii.push(AllowedRadius {
        name: name.to_string(),
        value: trimmed.to_string(),
        px,
    });
    if check_dotted_pill && is_pill_name(name) {
        record.has_pill_radius = true;
    }
}

fn add_sidecar_radii(record: &mut DesignSystemRecord, sidecar: Option<&Value>) {
    let Some(rounded_meta) = sidecar
        .and_then(|s| s.get("extensions"))
        .and_then(|e| e.get("roundedMeta"))
        .and_then(Value::as_object)
    else {
        return;
    };
    for (raw_name, meta) in rounded_meta {
        let name = unquote_yaml_key(raw_name).to_ascii_lowercase();
        if value_as_scalar_string(meta).is_some() {
            add_rounded_token(record, &format!("sidecar.{name}"), meta, true);
            continue;
        }
        let Some(meta_obj) = meta.as_object() else {
            continue;
        };
        for key in ["canonical", "value"] {
            if let Some(val) = meta_obj.get(key) {
                add_rounded_token(record, &format!("sidecar.{name}.{key}"), val, false);
            }
        }
        for key in ["values", "aliases"] {
            if let Some(Value::Array(list)) = meta_obj.get(key) {
                for (idx, val) in list.iter().enumerate() {
                    add_rounded_token(record, &format!("sidecar.{name}.{key}[{idx}]"), val, false);
                }
            }
        }
        let role = meta_obj
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(name.as_str(), "full" | "pill" | "round" | "rounded-full")
            || matches!(role.as_str(), "full" | "pill" | "round")
        {
            record.has_pill_radius = true;
        }
    }
}

fn is_pill_name(name: &str) -> bool {
    let tail = name.rsplit('.').next().unwrap_or(name);
    matches!(tail, "full" | "pill" | "round" | "rounded-full")
}

/// Split a `border-radius` value into judgeable tokens, unwrapping `var()` fallbacks and dropping functions.
#[must_use]
pub fn extract_radius_tokens(value: &str) -> Vec<String> {
    let cleaned = strip_important_tail(value);
    let mut tokens = Vec::new();
    for part in split_top_level(cleaned, |ch| javascript_space(ch) || ch == '/') {
        let is_var = part
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("var("));
        if is_var && part.ends_with(')') {
            if let Some((_, fallback)) = part[4..part.len() - 1].split_once(',') {
                tokens.extend(extract_radius_tokens(fallback));
            }
        } else if !part.is_empty() && !part.contains(['(', ')']) {
            tokens.push(part);
        }
    }
    tokens
}

pub(super) fn strip_important_tail(input: &str) -> &str {
    let trimmed = input.trim_end();
    if trimmed.len() >= 10 && trimmed[trimmed.len() - 10..].eq_ignore_ascii_case("!important") {
        trimmed[..trimmed.len() - 10].trim_end()
    } else {
        trimmed
    }
}

pub(super) fn contains_var_ci(input: &str) -> bool {
    input.to_ascii_lowercase().contains("var(")
}

pub(super) fn split_top_level(input: &str, is_sep: impl Fn(char) -> bool) -> Vec<String> {
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if quote.is_some() && ch == '\\' {
            current.push(ch);
            escaped = true;
            continue;
        }
        if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() && (ch == '\'' || ch == '"') {
            quote = Some(ch);
        } else if quote.is_none() && ch == '(' {
            depth += 1;
        } else if quote.is_none() && ch == ')' {
            depth -= 1;
        }
        if is_sep(ch) && depth == 0 && quote.is_none() {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                args.push(trimmed.to_string());
            }
            current.clear();
            continue;
        }
        current.push(ch);
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        args.push(trimmed.to_string());
    }
    args
}

fn value_as_scalar_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(num) => Some(num.to_string()),
        _ => None,
    }
}
