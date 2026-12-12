use super::parser::{ParsedAttr, ParsedNode};

pub(super) fn mark_authored_text(tree: &mut ParsedNode) {
    mark_children(core::slice::from_mut(tree), true, true);
}

fn mark_children(children: &mut [ParsedNode], independent: bool, enabled: bool) {
    let inline_children = children.iter().filter(|node| match node {
        ParsedNode::Element { tag, .. } => inline_text(tag),
        ParsedNode::Text(text) | ParsedNode::AuthoredText(text) => !text.trim().is_empty(),
        _ => true,
    });
    let localize = independent && inline_children.take(2).count() < 2;
    for child in children {
        match child {
            ParsedNode::Text(source) if enabled && localize && !source.trim().is_empty() => {
                *child = ParsedNode::AuthoredText(core::mem::take(source));
            }
            ParsedNode::Element {
                tag,
                attrs,
                children,
                authored_attributes,
                ..
            } => {
                let explicit = translation_mode(attrs);
                let enabled = explicit.unwrap_or(enabled);
                *authored_attributes = enabled && !is_code(tag);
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
        ParsedAttr::Static { name, value } if name.eq_ignore_ascii_case("translate") => {
            match value.as_str() {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            }
        }
        _ => None,
    })
}

fn is_code(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("script") || tag.eq_ignore_ascii_case("style")
}

fn permits_body_text(tag: &str, attributes: &[ParsedAttr]) -> bool {
    let tag = tag.to_ascii_lowercase();
    match tag.as_str() {
        "script" | "style" | "textarea" => false,
        "option" => attributes.iter().any(|attribute| {
            matches!(attribute, ParsedAttr::Static { name, .. } if name.eq_ignore_ascii_case("value"))
        }),
        _ => true,
    }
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
