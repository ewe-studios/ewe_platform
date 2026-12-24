//! Static Hypertext Markup Language (HTML) and Scalable Vector Graphics (SVG) source observation.
//!
//! This module parses static markup into a [`Snapshot`] without a running browser.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use crate::shared::{
    collapse_whitespace_trimmed, javascript_space, BodyCopy, ContainerObservation,
    DescendantTextSpot, Heading, SeparatorLimit, Snapshot, TextContainer, SNAPSHOT_VERSION,
};

/// Supported static markup formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceSurface {
    /// Static HTML document.
    Html,
    /// Static SVG document.
    Svg,
}

impl SourceSurface {
    /// Return the wire name of this surface.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Svg => "svg",
        }
    }
}

/// Configurable bounds for static source parsing and extraction.
///
/// Defaults follow established browser and server caps:
/// - `max_body_text_utf16`: 2,000,000 UTF-16 code units.
/// - `max_separator_list_items`: 2,000 list items (matches browser collector).
/// - `max_separator_term_elements`: 64 elements per list item.
/// - `max_separator_term_depth`: 6 levels inside a list item.
/// - `max_elements`: 100,000 elements per document.
/// - `max_container_descendants`: 250 descendants per card container.
/// - `max_separator_term_utf16`: 48 UTF-16 code units for a leading list term.
/// - `max_separator_term_words`: 6 words for a leading list term.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceScanLimits {
    /// Maximum body copy length in UTF-16 code units before marking truncation.
    pub max_body_text_utf16: usize,
    /// Maximum list items scanned for qualifying list-separator dashes.
    pub max_separator_list_items: usize,
    /// Maximum elements inspected inside one list item during term search.
    pub max_separator_term_elements: usize,
    /// Maximum element nesting depth inspected inside one list item during term search.
    pub max_separator_term_depth: usize,
    /// Maximum total elements parsed before marking tree truncation.
    pub max_elements: usize,
    /// Maximum descendants scanned inside a single card-like container.
    pub max_container_descendants: usize,
    /// Maximum leading term length in UTF-16 code units for list-separator detection.
    pub max_separator_term_utf16: usize,
    /// Maximum leading term word count for list-separator detection.
    pub max_separator_term_words: usize,
}

impl Default for SourceScanLimits {
    fn default() -> Self {
        Self {
            max_body_text_utf16: 2_000_000,
            max_separator_list_items: 2_000,
            max_separator_term_elements: 64,
            max_separator_term_depth: 6,
            max_elements: 100_000,
            max_container_descendants: 250,
            max_separator_term_utf16: 48,
            max_separator_term_words: 6,
        }
    }
}

impl SourceScanLimits {
    /// Set the body text UTF-16 code unit limit.
    #[must_use]
    pub const fn with_max_body_text_utf16(mut self, limit: usize) -> Self {
        self.max_body_text_utf16 = limit;
        self
    }

    /// Set the maximum list items scanned for list separators.
    #[must_use]
    pub const fn with_max_separator_list_items(mut self, limit: usize) -> Self {
        self.max_separator_list_items = limit;
        self
    }

    /// Set the maximum elements inspected inside one list item.
    #[must_use]
    pub const fn with_max_separator_term_elements(mut self, limit: usize) -> Self {
        self.max_separator_term_elements = limit;
        self
    }

    /// Set the maximum depth inspected inside one list item.
    #[must_use]
    pub const fn with_max_separator_term_depth(mut self, limit: usize) -> Self {
        self.max_separator_term_depth = limit;
        self
    }

    /// Set the maximum elements parsed per document.
    #[must_use]
    pub const fn with_max_elements(mut self, limit: usize) -> Self {
        self.max_elements = limit;
        self
    }

    /// Set the maximum descendants scanned inside one card-like container.
    #[must_use]
    pub const fn with_max_container_descendants(mut self, limit: usize) -> Self {
        self.max_container_descendants = limit;
        self
    }

    fn validate(self) -> Result<(), SourceError> {
        if self.max_body_text_utf16 == 0 {
            return Err(SourceError::InvalidLimit("max_body_text_utf16"));
        }
        if self.max_separator_list_items == 0 {
            return Err(SourceError::InvalidLimit("max_separator_list_items"));
        }
        if self.max_separator_term_elements == 0 {
            return Err(SourceError::InvalidLimit("max_separator_term_elements"));
        }
        if self.max_separator_term_depth == 0 {
            return Err(SourceError::InvalidLimit("max_separator_term_depth"));
        }
        if self.max_elements == 0 {
            return Err(SourceError::InvalidLimit("max_elements"));
        }
        if self.max_container_descendants == 0 {
            return Err(SourceError::InvalidLimit("max_container_descendants"));
        }
        if self.max_separator_term_utf16 == 0 {
            return Err(SourceError::InvalidLimit("max_separator_term_utf16"));
        }
        if self.max_separator_term_words == 0 {
            return Err(SourceError::InvalidLimit("max_separator_term_words"));
        }
        Ok(())
    }
}

/// Failure returned when static source observation cannot proceed.
#[derive(Debug)]
pub enum SourceError {
    /// The caller passed an empty target path or label.
    EmptyTarget,
    /// A required scan limit was set to zero.
    InvalidLimit(&'static str),
    /// Reading a source file from disk failed.
    Io(io::Error),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTarget => write!(f, "target path must not be empty"),
            Self::InvalidLimit(name) => write!(f, "source scan limit '{name}' must be positive"),
            Self::Io(err) => write!(f, "failed to read source file: {err}"),
        }
    }
}

impl std::error::Error for SourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::EmptyTarget | Self::InvalidLimit(_) => None,
        }
    }
}

impl From<io::Error> for SourceError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Observe static HTML source text into a [`Snapshot`].
///
/// # Errors
/// Returns [`SourceError`] when `target` is empty or any scan limit is zero.
pub fn observe_html(
    target: &str,
    html: &str,
    limits: SourceScanLimits,
) -> Result<Snapshot, SourceError> {
    observe_source(SourceSurface::Html, target, html, limits)
}

/// Observe static SVG source text into a [`Snapshot`].
///
/// # Errors
/// Returns [`SourceError`] when `target` is empty or any scan limit is zero.
pub fn observe_svg(
    target: &str,
    svg: &str,
    limits: SourceScanLimits,
) -> Result<Snapshot, SourceError> {
    observe_source(SourceSurface::Svg, target, svg, limits)
}

/// Read a static HTML or SVG file from disk and observe it into a [`Snapshot`].
///
/// # Errors
/// Returns [`SourceError`] when the path is empty, limits are invalid, or reading fails.
pub fn observe_file(
    surface: SourceSurface,
    path: &Path,
    limits: SourceScanLimits,
) -> Result<Snapshot, SourceError> {
    let target = path.to_string_lossy();
    if target.trim().is_empty() {
        return Err(SourceError::EmptyTarget);
    }
    limits.validate()?;
    let source = fs::read_to_string(path)?;
    observe_source(surface, &target, &source, limits)
}

/// Observe static HTML or SVG source text into a [`Snapshot`] without a browser.
///
/// # Errors
/// Returns [`SourceError`] when `target` is empty or any scan limit is zero.
pub fn observe_source(
    surface: SourceSurface,
    target: &str,
    source: &str,
    limits: SourceScanLimits,
) -> Result<Snapshot, SourceError> {
    if target.trim().is_empty() {
        return Err(SourceError::EmptyTarget);
    }
    limits.validate()?;

    let doc = parse_document(source, limits.max_elements);
    let mut notes = Vec::new();
    let tree_truncated_reason = doc.truncated.then(|| {
        format!(
            "Static source parsing stopped at max_elements limit ({}).",
            limits.max_elements
        )
    });
    if let Some(reason) = &tree_truncated_reason {
        notes.push(reason.clone());
    }

    let headings = match surface {
        SourceSurface::Html => {
            if doc.truncated {
                None
            } else {
                Some(extract_headings(&doc))
            }
        }
        SourceSurface::Svg => None,
    };

    let body_copy = extract_body_copy(&doc, surface, limits, tree_truncated_reason.as_deref());

    let containers = match surface {
        SourceSurface::Html => Some(extract_containers(
            &doc,
            limits,
            tree_truncated_reason.as_deref(),
        )),
        SourceSurface::Svg => None,
    };

    Ok(Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.as_str().into(),
        target: target.into(),
        document: None,
        headings,
        body_copy: Some(body_copy),
        containers,
        typography: None,
        geometry: None,
        paint: None,
        notes,
    })
}

/// Decode common named and numeric HTML character references in `input`.
#[must_use]
pub fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        if bytes[idx] == b'&' {
            if let Some((decoded, consumed)) = decode_entity_at(&input[idx..]) {
                out.push_str(&decoded);
                idx += consumed;
                continue;
            }
        }
        let ch = input[idx..].chars().next().unwrap_or('\0');
        out.push(ch);
        idx += ch.len_utf8();
    }
    out
}

fn decode_entity_at(slice: &str) -> Option<(String, usize)> {
    let semi = slice[1..].find(';')?;
    if semi == 0 || semi > 16 {
        return None;
    }
    let entity = &slice[1..=semi];
    let consumed = semi + 2;
    if let Some(num) = entity.strip_prefix('#') {
        let code = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            num.parse::<u32>().ok()?
        };
        let ch = char::from_u32(code)?;
        return Some((ch.to_string(), consumed));
    }
    let replacement = match entity {
        "mdash" => "—",
        "ndash" => "–",
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{00a0}",
        "hellip" => "…",
        "rsquo" => "\u{2019}",
        "lsquo" => "\u{2018}",
        "rdquo" => "\u{201d}",
        "ldquo" => "\u{201c}",
        _ => return None,
    };
    Some((replacement.to_string(), consumed))
}

// ---------------------------------------------------------------------------
// Lightweight pure-Rust HTML/SVG DOM arena
// ---------------------------------------------------------------------------

struct DomDocument {
    nodes: Vec<DomNode>,
    truncated: bool,
}

struct DomNode {
    parent: Option<usize>,
    children: Vec<usize>,
    kind: NodeKind,
}

enum NodeKind {
    Root,
    Element(ElementData),
    Text(String),
}

struct ElementData {
    tag: String,
    attrs: Vec<(String, String)>,
    byte_offset: usize,
    line: u32,
}

impl ElementData {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn has_attr(&self, name: &str) -> bool {
        self.attrs
            .iter()
            .any(|(key, _)| key.eq_ignore_ascii_case(name))
    }
}

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

const RAW_TEXT_TAGS: &[&str] = &["script", "style", "noscript"];

const SKIP_CONTAINER_TAGS: &[&str] = &["table", "select", "datalist", "nav", "menu"];

const SKIP_CONTAINER_ROLES: &[&str] = &[
    "navigation",
    "menu",
    "menubar",
    "listbox",
    "grid",
    "tablist",
    "radiogroup",
];

const CARD_CONTAINER_TAGS: &[&str] = &[
    "div", "section", "article", "aside", "main", "figure", "form", "fieldset", "details", "li",
];

struct ParsedOpenTag {
    tag: String,
    attrs: Vec<(String, String)>,
    self_closing: bool,
    next_pos: usize,
}

fn push_text_node(nodes: &mut Vec<DomNode>, stack: &[usize], text: String) {
    if text.is_empty() {
        return;
    }
    let parent = *stack.last().unwrap_or(&0);
    let id = nodes.len();
    nodes.push(DomNode {
        parent: Some(parent),
        children: Vec::new(),
        kind: NodeKind::Text(text),
    });
    nodes[parent].children.push(id);
}

fn parse_document(input: &str, max_elements: usize) -> DomDocument {
    let mut nodes = vec![DomNode {
        parent: None,
        children: Vec::new(),
        kind: NodeKind::Root,
    }];
    let mut stack: Vec<usize> = vec![0];
    let mut element_count = 0usize;
    let mut truncated = false;

    let bytes = input.as_bytes();
    let mut pos = 0usize;
    let mut line = 1u32;

    while pos < bytes.len() {
        if bytes[pos] != b'<' {
            let start = pos;
            while pos < bytes.len() && bytes[pos] != b'<' {
                if bytes[pos] == b'\n' {
                    line += 1;
                }
                pos += 1;
            }
            push_text_node(&mut nodes, &stack, decode_html_entities(&input[start..pos]));
            continue;
        }

        if let Some(next_pos) = consume_non_element_markup(input, pos, &mut nodes, &mut stack) {
            line += count_newlines(&input[pos..next_pos]);
            pos = next_pos;
            continue;
        }

        // Opening tag: <tag ...>
        let tag_start = pos;
        let tag_line = line;
        let Some(open) = parse_open_tag(input, pos) else {
            push_text_node(&mut nodes, &stack, "<".into());
            pos += 1;
            continue;
        };
        line += count_newlines(&input[pos..open.next_pos]);
        pos = open.next_pos;

        // Skip raw text elements completely (<script>, <style>, <noscript>).
        if RAW_TEXT_TAGS.contains(&open.tag.as_str()) {
            if !open.self_closing {
                let close_end = skip_raw_text_until_close(input, pos, &open.tag);
                line += count_newlines(&input[pos..close_end]);
                pos = close_end;
            }
            continue;
        }

        element_count += 1;
        if element_count > max_elements {
            truncated = true;
            break;
        }

        let parent = *stack.last().unwrap_or(&0);
        let id = nodes.len();
        let is_void = open.self_closing || VOID_TAGS.contains(&open.tag.as_str());
        nodes.push(DomNode {
            parent: Some(parent),
            children: Vec::new(),
            kind: NodeKind::Element(ElementData {
                tag: open.tag,
                attrs: open.attrs,
                byte_offset: tag_start,
                line: tag_line,
            }),
        });
        nodes[parent].children.push(id);
        if !is_void {
            stack.push(id);
        }
    }

    DomDocument { nodes, truncated }
}

fn consume_non_element_markup(
    input: &str,
    pos: usize,
    nodes: &mut Vec<DomNode>,
    stack: &mut Vec<usize>,
) -> Option<usize> {
    let bytes = input.as_bytes();
    if input[pos..].starts_with("<!--") {
        return Some(
            input[pos + 4..]
                .find("-->")
                .map_or(bytes.len(), |offset| pos + 4 + offset + 3),
        );
    }
    if input[pos..].starts_with("<![CDATA[") {
        let content_start = pos + 9;
        let (content_end, next_pos) = input[content_start..]
            .find("]]>")
            .map_or((bytes.len(), bytes.len()), |offset| {
                (content_start + offset, content_start + offset + 3)
            });
        push_text_node(nodes, stack, input[content_start..content_end].to_string());
        return Some(next_pos);
    }
    if input[pos..].starts_with("<!") || input[pos..].starts_with("<?") {
        return Some(
            input[pos..]
                .find('>')
                .map_or(bytes.len(), |offset| pos + offset + 1),
        );
    }
    if input[pos..].starts_with("</") {
        let end = input[pos..]
            .find('>')
            .map_or(bytes.len(), |offset| pos + offset + 1);
        let close_name = input[pos + 2..end.saturating_sub(1)]
            .trim()
            .to_ascii_lowercase();
        if !close_name.is_empty() {
            if let Some(match_idx) = stack.iter().rposition(|&node_id| {
                matches!(&nodes[node_id].kind, NodeKind::Element(el) if el.tag == close_name)
            }) {
                if match_idx > 0 {
                    stack.truncate(match_idx);
                }
            }
        }
        return Some(end);
    }
    None
}

fn count_newlines(slice: &str) -> u32 {
    u32::try_from(slice.bytes().filter(|&b| b == b'\n').count()).unwrap_or(u32::MAX)
}

fn parse_open_tag(input: &str, start: usize) -> Option<ParsedOpenTag> {
    let bytes = input.as_bytes();
    let mut pos = start + 1;
    let name_start = pos;
    while pos < bytes.len()
        && (bytes[pos].is_ascii_alphanumeric() || matches!(bytes[pos], b'-' | b'_' | b':'))
    {
        pos += 1;
    }
    if pos == name_start {
        return None;
    }
    let tag = input[name_start..pos].to_ascii_lowercase();
    let mut attrs = Vec::new();
    let mut self_closing = false;

    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            return None;
        }
        if bytes[pos] == b'>' {
            return Some(ParsedOpenTag {
                tag,
                attrs,
                self_closing,
                next_pos: pos + 1,
            });
        }
        if bytes[pos] == b'/' {
            self_closing = true;
            pos += 1;
            continue;
        }

        let attr_start = pos;
        while pos < bytes.len()
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/')
        {
            pos += 1;
        }
        if pos == attr_start {
            pos += 1;
            continue;
        }
        let attr_name = input[attr_start..pos].to_ascii_lowercase();
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let value = if pos < bytes.len() && bytes[pos] == b'=' {
            pos += 1;
            while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos < bytes.len() && matches!(bytes[pos], b'"' | b'\'') {
                let quote = bytes[pos];
                pos += 1;
                let val_start = pos;
                while pos < bytes.len() && bytes[pos] != quote {
                    pos += 1;
                }
                let raw = &input[val_start..pos];
                if pos < bytes.len() {
                    pos += 1;
                }
                decode_html_entities(raw)
            } else {
                let val_start = pos;
                while pos < bytes.len() && !bytes[pos].is_ascii_whitespace() && bytes[pos] != b'>' {
                    pos += 1;
                }
                decode_html_entities(&input[val_start..pos])
            }
        } else {
            String::new()
        };
        attrs.push((attr_name, value));
    }

    None
}

fn skip_raw_text_until_close(input: &str, start: usize, tag: &str) -> usize {
    let bytes = input.as_bytes();
    let mut pos = start;
    while pos < bytes.len() {
        if bytes[pos] == b'<' && pos + 2 < bytes.len() && bytes[pos + 1] == b'/' {
            let name_start = pos + 2;
            let name_end = name_start + tag.len();
            if name_end <= bytes.len()
                && input[name_start..name_end].eq_ignore_ascii_case(tag)
                && bytes
                    .get(name_end)
                    .is_some_and(|b| b.is_ascii_whitespace() || *b == b'>')
            {
                if let Some(gt) = input[name_end..].find('>') {
                    return name_end + gt + 1;
                }
                return bytes.len();
            }
        }
        pos += 1;
    }
    bytes.len()
}

// ---------------------------------------------------------------------------
// Heading extraction
// ---------------------------------------------------------------------------

fn extract_headings(doc: &DomDocument) -> Vec<Heading> {
    let mut headings = Vec::new();
    walk_headings(doc, 0, None, &mut headings);
    headings
}

fn walk_headings(
    doc: &DomDocument,
    node_id: usize,
    current_footer: Option<&str>,
    out: &mut Vec<Heading>,
) {
    let node = &doc.nodes[node_id];
    let mut next_footer_owned: Option<String> = None;

    if let NodeKind::Element(el) = &node.kind {
        if is_hidden_or_inert(el) {
            return;
        }
        if let Some(footer_id) = authored_footer_identity(el) {
            next_footer_owned = Some(footer_id);
        }
        if let Some(level) = heading_level(&el.tag) {
            let text = collect_visible_text(doc, node_id);
            let identity = el.attr("id").filter(|id| !id.is_empty()).map_or_else(
                || format!("{}@{}", el.tag, el.byte_offset),
                |id| format!("{}#{}", el.tag, id),
            );
            let footer = next_footer_owned
                .as_deref()
                .or(current_footer)
                .map(ToString::to_string);
            out.push(Heading {
                identity,
                level,
                text,
                footer,
                source_offset: Some(el.byte_offset),
                line: Some(el.line),
            });
        }
    }

    let active_footer = next_footer_owned.as_deref().or(current_footer);
    for &child in &node.children {
        walk_headings(doc, child, active_footer, out);
    }
}

fn heading_level(tag: &str) -> Option<u8> {
    match tag {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

fn authored_footer_identity(el: &ElementData) -> Option<String> {
    let is_footer_tag = el.tag == "footer";
    let is_contentinfo = el
        .attr("role")
        .is_some_and(|role| role.trim().eq_ignore_ascii_case("contentinfo"));
    let is_footer_id = el
        .attr("id")
        .is_some_and(|id| id.trim().eq_ignore_ascii_case("footer"));
    if !(is_footer_tag || is_contentinfo || is_footer_id) {
        return None;
    }
    if let Some(id) = el.attr("id").filter(|id| !id.trim().is_empty()) {
        Some(format!("{}#{}", el.tag, id.trim()))
    } else {
        Some(format!("{}@{}", el.tag, el.byte_offset))
    }
}

fn is_hidden_or_inert(el: &ElementData) -> bool {
    if el.has_attr("inert") || el.has_attr("hidden") {
        return true;
    }
    if el
        .attr("aria-hidden")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
    {
        return true;
    }
    if let Some(style) = el.attr("style") {
        if style_prop(style, "display").is_some_and(|v| v.trim().eq_ignore_ascii_case("none")) {
            return true;
        }
    }
    false
}

fn collect_direct_text(doc: &DomDocument, node_id: usize) -> String {
    let mut parts = Vec::new();
    for &child in &doc.nodes[node_id].children {
        if let NodeKind::Text(text) = &doc.nodes[child].kind {
            if !text.is_empty() {
                parts.push(text.as_str());
            }
        }
    }
    collapse_whitespace_trimmed(&parts.join(" "))
}

fn collect_visible_text(doc: &DomDocument, node_id: usize) -> String {
    let mut parts = Vec::new();
    collect_visible_text_inner(doc, node_id, &mut parts);
    collapse_whitespace_trimmed(&parts.join(" "))
}

fn collect_visible_text_inner(doc: &DomDocument, node_id: usize, parts: &mut Vec<String>) {
    match &doc.nodes[node_id].kind {
        NodeKind::Root => {
            for &child in &doc.nodes[node_id].children {
                collect_visible_text_inner(doc, child, parts);
            }
        }
        NodeKind::Element(el) => {
            if is_hidden_or_inert(el) || el.tag == "template" {
                return;
            }
            for &child in &doc.nodes[node_id].children {
                collect_visible_text_inner(doc, child, parts);
            }
        }
        NodeKind::Text(text) => {
            if !text.is_empty() {
                parts.push(text.clone());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Body copy and list-separator extraction
// ---------------------------------------------------------------------------

fn extract_body_copy(
    doc: &DomDocument,
    surface: SourceSurface,
    limits: SourceScanLimits,
    tree_truncated_reason: Option<&str>,
) -> BodyCopy {
    let start_node = if surface == SourceSurface::Html {
        find_first_tag(doc, 0, "body").unwrap_or(0)
    } else {
        0
    };

    let mut text = String::new();
    let mut utf16_len = 0usize;
    let mut truncated_reason = tree_truncated_reason.map(ToString::to_string);

    collect_body_text(
        doc,
        start_node,
        limits.max_body_text_utf16,
        &mut text,
        &mut utf16_len,
        &mut truncated_reason,
    );

    let mut separator_count = 0u32;
    let mut separator_limits = Vec::new();

    if surface == SourceSurface::Html && truncated_reason.is_none() {
        let mut scanned_items = 0usize;
        scan_list_separators(
            doc,
            start_node,
            limits,
            &mut scanned_items,
            &mut separator_count,
            &mut separator_limits,
        );
    }

    BodyCopy {
        text: collapse_whitespace_trimmed(&text),
        separator_count,
        separator_limits,
        truncated_reason,
    }
}

fn find_first_tag(doc: &DomDocument, node_id: usize, target_tag: &str) -> Option<usize> {
    if let NodeKind::Element(el) = &doc.nodes[node_id].kind {
        if el.tag == target_tag {
            return Some(node_id);
        }
    }
    for &child in &doc.nodes[node_id].children {
        if let Some(found) = find_first_tag(doc, child, target_tag) {
            return Some(found);
        }
    }
    None
}

fn collect_body_text(
    doc: &DomDocument,
    node_id: usize,
    max_utf16: usize,
    out: &mut String,
    utf16_len: &mut usize,
    truncated_reason: &mut Option<String>,
) {
    if truncated_reason.is_some() {
        return;
    }
    match &doc.nodes[node_id].kind {
        NodeKind::Root => {
            for &child in &doc.nodes[node_id].children {
                collect_body_text(doc, child, max_utf16, out, utf16_len, truncated_reason);
            }
        }
        NodeKind::Element(el) => {
            if is_hidden_or_inert(el) || matches!(el.tag.as_str(), "select" | "template") {
                return;
            }
            if is_table_cell(el) {
                let cell_text = collect_visible_text(doc, node_id);
                if is_lone_dash_cell(&cell_text) {
                    return;
                }
            }
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
                *utf16_len += 1;
            }
            for &child in &doc.nodes[node_id].children {
                collect_body_text(doc, child, max_utf16, out, utf16_len, truncated_reason);
            }
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
                *utf16_len += 1;
            }
        }
        NodeKind::Text(text) => {
            let chunk_len = text.encode_utf16().count();
            if *utf16_len + chunk_len > max_utf16 {
                *truncated_reason = Some(format!(
                    "Body copy exceeded max_body_text_utf16 limit ({max_utf16})."
                ));
                return;
            }
            out.push_str(text);
            *utf16_len += chunk_len;
        }
    }
}

fn is_table_cell(el: &ElementData) -> bool {
    matches!(el.tag.as_str(), "td" | "th")
        || el.attr("role").is_some_and(|role| {
            let trimmed = role.trim();
            trimmed.eq_ignore_ascii_case("cell") || trimmed.eq_ignore_ascii_case("gridcell")
        })
}

fn is_lone_dash_cell(trimmed_text: &str) -> bool {
    matches!(trimmed_text, "—" | "–" | "-" | "--" | "---")
}

fn scan_list_separators(
    doc: &DomDocument,
    node_id: usize,
    limits: SourceScanLimits,
    scanned_items: &mut usize,
    separator_count: &mut u32,
    separator_limits: &mut Vec<SeparatorLimit>,
) {
    if let NodeKind::Element(el) = &doc.nodes[node_id].kind {
        if is_hidden_or_inert(el) || matches!(el.tag.as_str(), "select" | "template") {
            return;
        }
        if el.tag == "li" {
            *scanned_items += 1;
            if *scanned_items > limits.max_separator_list_items {
                push_unique_limit(separator_limits, SeparatorLimit::ListItems);
                return;
            }
            let mut inspected_elements = 0usize;
            check_list_item_limits(
                doc,
                node_id,
                0,
                limits,
                &mut inspected_elements,
                separator_limits,
            );
            if is_qualifying_list_separator(doc, node_id, limits) {
                *separator_count = separator_count.saturating_add(1);
            }
        }
    }

    for &child in &doc.nodes[node_id].children {
        if separator_limits.contains(&SeparatorLimit::ListItems) {
            return;
        }
        scan_list_separators(
            doc,
            child,
            limits,
            scanned_items,
            separator_count,
            separator_limits,
        );
    }
}

fn check_list_item_limits(
    doc: &DomDocument,
    node_id: usize,
    depth: usize,
    limits: SourceScanLimits,
    inspected_elements: &mut usize,
    separator_limits: &mut Vec<SeparatorLimit>,
) {
    for &child in &doc.nodes[node_id].children {
        if let NodeKind::Element(el) = &doc.nodes[child].kind {
            if is_hidden_or_inert(el) || el.tag == "li" {
                continue;
            }
            if depth + 1 > limits.max_separator_term_depth {
                push_unique_limit(separator_limits, SeparatorLimit::TermDepth);
                continue;
            }
            *inspected_elements += 1;
            if *inspected_elements > limits.max_separator_term_elements {
                push_unique_limit(separator_limits, SeparatorLimit::TermElements);
                return;
            }
            check_list_item_limits(
                doc,
                child,
                depth + 1,
                limits,
                inspected_elements,
                separator_limits,
            );
        }
    }
}

fn push_unique_limit(limits: &mut Vec<SeparatorLimit>, limit: SeparatorLimit) {
    if !limits.contains(&limit) {
        limits.push(limit);
    }
}

fn is_qualifying_list_separator(
    doc: &DomDocument,
    li_node_id: usize,
    limits: SourceScanLimits,
) -> bool {
    let text = collect_visible_text(doc, li_node_id);
    let Some((lead, tail)) = split_list_separator_dash(&text) else {
        return false;
    };
    let lead = lead.trim_matches(javascript_space);
    let tail = tail.trim_matches(javascript_space);
    if lead.is_empty() || tail.is_empty() {
        return false;
    }
    let lead_len = lead.encode_utf16().count();
    let lead_words = lead
        .split(javascript_space)
        .filter(|w| !w.is_empty())
        .count();
    lead_len <= limits.max_separator_term_utf16 && lead_words <= limits.max_separator_term_words
}

fn split_list_separator_dash(text: &str) -> Option<(&str, &str)> {
    if let Some((lead, tail)) = text.split_once('—') {
        return Some((lead, tail));
    }
    if let Some((lead, tail)) = text.split_once(" -- ") {
        return Some((lead, tail));
    }
    None
}

// ---------------------------------------------------------------------------
// Card-like container tree extraction
// ---------------------------------------------------------------------------

fn extract_containers(
    doc: &DomDocument,
    limits: SourceScanLimits,
    tree_truncated_reason: Option<&str>,
) -> ContainerObservation {
    if let Some(reason) = tree_truncated_reason {
        return ContainerObservation {
            containers: Vec::new(),
            truncated_reason: Some(reason.to_string()),
        };
    }

    let mut container_ids: Vec<usize> = Vec::new();
    let mut container_set: BTreeSet<usize> = BTreeSet::new();
    collect_candidate_containers(doc, 0, false, &mut container_ids, &mut container_set);

    let mut containers = Vec::with_capacity(container_ids.len());
    for &container_id in &container_ids {
        let NodeKind::Element(el) = &doc.nodes[container_id].kind else {
            continue;
        };
        let mut descendants = Vec::new();
        collect_element_descendants(doc, container_id, &mut descendants);
        let descendant_count = u32::try_from(descendants.len()).unwrap_or(u32::MAX);

        let mut spots = Vec::new();
        if descendants.len() <= limits.max_container_descendants {
            for &desc_id in &descendants {
                if is_owned_by_inner_container(doc, desc_id, container_id, &container_set) {
                    continue;
                }
                let NodeKind::Element(desc_el) = &doc.nodes[desc_id].kind else {
                    continue;
                };
                let direct_text = collect_direct_text(doc, desc_id);
                if direct_text.is_empty() {
                    continue;
                }
                let signature = build_structural_signature(doc, container_id, desc_id);
                spots.push(DescendantTextSpot {
                    text: direct_text,
                    signature,
                    visible: !is_display_none(desc_el),
                    under_skip_region: is_under_skip_region(doc, desc_id),
                    is_icon: is_icon_class(desc_el.attr("class").unwrap_or("")),
                });
            }
        }

        containers.push(TextContainer {
            tag: el.tag.clone(),
            selector: element_selector(el),
            is_card_like: true,
            visible: !is_display_none(el),
            under_skip_region: false,
            descendant_count,
            line: Some(el.line),
            spots,
        });
    }

    ContainerObservation {
        containers,
        truncated_reason: None,
    }
}

fn collect_candidate_containers(
    doc: &DomDocument,
    node_id: usize,
    parent_under_skip: bool,
    out: &mut Vec<usize>,
    set: &mut BTreeSet<usize>,
) {
    let mut under_skip = parent_under_skip;
    if let NodeKind::Element(el) = &doc.nodes[node_id].kind {
        if is_skip_element(el) {
            under_skip = true;
        }
        if !under_skip
            && CARD_CONTAINER_TAGS.contains(&el.tag.as_str())
            && is_card_like_style(el.attr("style"))
        {
            out.push(node_id);
            set.insert(node_id);
        }
    }
    for &child in &doc.nodes[node_id].children {
        collect_candidate_containers(doc, child, under_skip, out, set);
    }
}

fn collect_element_descendants(doc: &DomDocument, node_id: usize, out: &mut Vec<usize>) {
    for &child in &doc.nodes[node_id].children {
        if matches!(doc.nodes[child].kind, NodeKind::Element(_)) {
            out.push(child);
            collect_element_descendants(doc, child, out);
        }
    }
}

fn is_owned_by_inner_container(
    doc: &DomDocument,
    desc_id: usize,
    container_id: usize,
    container_set: &BTreeSet<usize>,
) -> bool {
    let mut cur = doc.nodes[desc_id].parent;
    while let Some(anc) = cur {
        if anc == container_id {
            return false;
        }
        if container_set.contains(&anc) {
            return true;
        }
        cur = doc.nodes[anc].parent;
    }
    false
}

fn is_under_skip_region(doc: &DomDocument, node_id: usize) -> bool {
    let mut cur = Some(node_id);
    while let Some(id) = cur {
        if let NodeKind::Element(el) = &doc.nodes[id].kind {
            if is_skip_element(el) {
                return true;
            }
        }
        cur = doc.nodes[id].parent;
    }
    false
}

fn is_skip_element(el: &ElementData) -> bool {
    if SKIP_CONTAINER_TAGS.contains(&el.tag.as_str()) {
        return true;
    }
    if el.attr("role").is_some_and(|role| {
        let lower = role.trim().to_ascii_lowercase();
        SKIP_CONTAINER_ROLES.contains(&lower.as_str())
    }) {
        return true;
    }
    el.attr("aria-hidden")
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
}

fn is_display_none(el: &ElementData) -> bool {
    el.attr("style").is_some_and(|style| {
        style_prop(style, "display").is_some_and(|v| v.trim().eq_ignore_ascii_case("none"))
    })
}

fn build_structural_signature(doc: &DomDocument, container_id: usize, desc_id: usize) -> String {
    let mut hops = Vec::new();
    let mut cur = Some(desc_id);
    while let Some(id) = cur {
        if id == container_id {
            break;
        }
        if let NodeKind::Element(el) = &doc.nodes[id].kind {
            let classes = normalized_sorted_classes(el.attr("class").unwrap_or(""));
            if classes.is_empty() {
                hops.push(el.tag.clone());
            } else {
                hops.push(format!("{}.{}", el.tag, classes));
            }
        }
        cur = doc.nodes[id].parent;
    }
    hops.reverse();
    hops.join(">")
}

fn normalized_sorted_classes(raw_class: &str) -> String {
    let mut tokens: Vec<&str> = raw_class
        .split(javascript_space)
        .filter(|token| !token.is_empty() && !is_id_like_class(token))
        .collect();
    tokens.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    tokens.join(".")
}

/// Return true when a class token contains a generated hex identifier segment.
fn is_id_like_class(token: &str) -> bool {
    token.split(['-', '_']).any(|part| {
        part.len() >= 4
            && part.bytes().all(|byte| byte.is_ascii_hexdigit())
            && part.bytes().any(|byte| byte.is_ascii_digit())
    })
}

fn is_icon_class(raw_class: &str) -> bool {
    let lower = raw_class.to_ascii_lowercase();
    if lower.contains("icon") || lower.contains("material-symbols") {
        return true;
    }
    lower.split(javascript_space).any(|token| {
        matches!(token, "fa" | "fas" | "far" | "fal" | "fab" | "fad")
            || token.starts_with("fa-")
            || token.starts_with("fas-")
            || token.starts_with("far-")
            || token.starts_with("fal-")
            || token.starts_with("fab-")
            || token.starts_with("fad-")
    })
}

fn element_selector(el: &ElementData) -> String {
    if let Some(id) = el.attr("id").filter(|id| !id.trim().is_empty()) {
        return format!("#{}", id.trim());
    }
    if let Some(raw_class) = el.attr("class") {
        if let Some(first) = raw_class
            .split(javascript_space)
            .find(|token| !token.is_empty() && !is_id_like_class(token))
        {
            return format!(".{first}");
        }
    }
    el.tag.clone()
}

// ---------------------------------------------------------------------------
// Inline CSS helpers for static card-like container detection
// ---------------------------------------------------------------------------

fn style_prop<'a>(style: &'a str, property: &str) -> Option<&'a str> {
    let mut found = None;
    for declaration in style.split(';') {
        if let Some((key, value)) = declaration.split_once(':') {
            if key.trim().eq_ignore_ascii_case(property) {
                found = Some(value.trim());
            }
        }
    }
    found
}

fn is_card_like_style(style: Option<&str>) -> bool {
    let Some(style) = style else {
        return false;
    };
    let has_shadow = style_prop(style, "box-shadow").is_some_and(|value| {
        let lower = value.trim().to_ascii_lowercase();
        !lower.is_empty() && lower != "none"
    });

    let has_border = count_border_sides(style) >= 3;

    let has_radius = style_prop(style, "border-radius")
        .and_then(parse_leading_px)
        .is_some_and(|radius| radius > 0.0);

    let has_bg = style_prop(style, "background-color")
        .or_else(|| style_prop(style, "background"))
        .and_then(parse_color_alpha)
        .is_some_and(|alpha| alpha > 0.1);

    (has_shadow || has_border) && (has_radius || has_bg)
}

fn count_border_sides(style: &str) -> usize {
    let shorthand_all = style_prop(style, "border")
        .and_then(parse_border_shorthand_px)
        .or_else(|| style_prop(style, "border-width").and_then(parse_leading_px))
        .unwrap_or(0.0);

    let sides = ["top", "right", "bottom", "left"];
    sides
        .iter()
        .filter(|side| {
            let width_prop = format!("border-{side}-width");
            let side_prop = format!("border-{side}");
            let width = style_prop(style, &width_prop)
                .and_then(parse_leading_px)
                .or_else(|| style_prop(style, &side_prop).and_then(parse_border_shorthand_px))
                .unwrap_or(shorthand_all);
            width >= 1.0
        })
        .count()
}

fn parse_border_shorthand_px(value: &str) -> Option<f64> {
    let lower = value.trim().to_ascii_lowercase();
    if lower == "none" || lower == "0" {
        return Some(0.0);
    }
    for token in lower.split_whitespace() {
        if let Some(px) = parse_leading_px(token) {
            return Some(px);
        }
    }
    None
}

fn parse_leading_px(value: &str) -> Option<f64> {
    let token = value.split_whitespace().next()?;
    let lower = token.to_ascii_lowercase();
    let numeric = lower.strip_suffix("px").unwrap_or(&lower);
    numeric.parse::<f64>().ok()
}

fn parse_color_alpha(value: &str) -> Option<f64> {
    let trimmed = value.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == "transparent" || trimmed == "none" {
        return Some(0.0);
    }
    if let Some(hex) = trimmed.strip_prefix('#') {
        return match hex.len() {
            3 | 6 => Some(1.0),
            4 => u8::from_str_radix(&hex[3..4], 16)
                .ok()
                .map(|v| f64::from(v) / 15.0),
            8 => u8::from_str_radix(&hex[6..8], 16)
                .ok()
                .map(|v| f64::from(v) / 255.0),
            _ => None,
        };
    }
    if let Some(inner) = trimmed
        .strip_prefix("rgba(")
        .or_else(|| trimmed.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        if let Some((_, alpha_str)) = inner.split_once('/') {
            return parse_alpha_token(alpha_str.trim());
        }
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        return match parts.len() {
            3 => Some(1.0),
            4 => parse_alpha_token(parts[3]),
            _ => None,
        };
    }
    // Named opaque CSS colors (for example, "white" or "lightgray").
    if trimmed.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Some(1.0);
    }
    None
}

fn parse_alpha_token(token: &str) -> Option<f64> {
    if let Some(pct) = token.strip_suffix('%') {
        pct.trim().parse::<f64>().ok().map(|v| v / 100.0)
    } else {
        token.parse::<f64>().ok()
    }
}
