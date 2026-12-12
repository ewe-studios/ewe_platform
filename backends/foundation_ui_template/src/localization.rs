use foundation_ui_traits::accepts_author_text;

use super::parser::{ParsedAttr, ParsedNode};

/// Marks complete template messages and visible attributes.
pub fn mark_authored_text(tree: &mut ParsedNode) {
    mark_children(core::slice::from_mut(tree), true, true);
}

fn mark_children(children: &mut [ParsedNode], independent: bool, enabled: bool) {
    let inline_children = children.iter().filter(|node| match node {
        ParsedNode::Element { tag, .. } => inline_text(tag),
        ParsedNode::Text(text, _) | ParsedNode::AuthoredText(text, _) => !text.trim().is_empty(),
        _ => true,
    });
    let localize = independent && inline_children.take(2).count() < 2;
    for child in children {
        match child {
            ParsedNode::Text(source, span) if enabled && localize && !source.trim().is_empty() => {
                *child = ParsedNode::AuthoredText(core::mem::take(source), *span);
            }
            ParsedNode::Element {
                tag,
                attrs,
                children,
                ..
            } => {
                let explicit = translation_mode(attrs);
                let enabled = explicit.unwrap_or(enabled);
                for attr in attrs.iter_mut() {
                    if let ParsedAttr::Static { name, authored, .. } = attr {
                        *authored = enabled && !is_source_code(tag) && accepts_author_text(name);
                    }
                }
                if permits_body_text(tag, attrs) {
                    mark_children(
                        children,
                        localize || !inline_text(tag) || explicit == Some(true),
                        enabled,
                    );
                }
            }
            ParsedNode::Either { left, right, .. } => {
                mark_children(left, localize, enabled);
                mark_children(right, localize, enabled);
            }
            _ => {}
        }
    }
}

fn translation_mode(attributes: &[ParsedAttr]) -> Option<bool> {
    attributes.iter().find_map(|attribute| match attribute {
        ParsedAttr::Static { name, value, .. } if name.eq_ignore_ascii_case("translate") => {
            match value.as_str() {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            }
        }
        _ => None,
    })
}

/// Reports whether a tag contains scripting or style source.
#[must_use]
pub fn is_source_code(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("script") || tag.eq_ignore_ascii_case("style")
}

fn permits_body_text(tag: &str, attributes: &[ParsedAttr]) -> bool {
    if is_source_code(tag) || tag.eq_ignore_ascii_case("textarea") {
        return false;
    }
    !tag.eq_ignore_ascii_case("option")
        || attributes.iter().any(|attribute| {
            matches!(attribute, ParsedAttr::Static { name, .. } if name.eq_ignore_ascii_case("value"))
        })
}

fn inline_text(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "abbr"
            | "b"
            | "bdi"
            | "bdo"
            | "cite"
            | "code"
            | "data"
            | "del"
            | "dfn"
            | "em"
            | "i"
            | "ins"
            | "kbd"
            | "mark"
            | "q"
            | "ruby"
            | "s"
            | "samp"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "time"
            | "u"
            | "var"
    )
}
