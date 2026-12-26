//! Aligned source rows and gutters for a read-only comparison.

use alloc::{borrow::ToOwned, format, string::ToString, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    collections::{named, scroll_rows, text},
    editor::CODE_LINE_CLASS,
    messages::SELECTABLE_DOCUMENT_CLASS,
    visuals::Icon,
};

/// The two scroll thumbs control the same vertical offset.
pub const PAIRED_SCROLLBARS_CLASS: &str = "editor-diff-paired-scrollbars";

/// The gutter arrangement for a source comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GutterLayout {
    pub mirrored: bool,
    pub icons_before_numbers: bool,
}

impl Default for GutterLayout {
    fn default() -> Self {
        Self {
            mirrored: true,
            icons_before_numbers: false,
        }
    }
}

/// Show corresponding source lines in one vertical viewport with fixed headings.
#[must_use]
pub fn render_source_comparison(
    name: &str,
    original: &str,
    modified: &str,
    original_heading: impl Into<HtmlText>,
    modified_heading: impl Into<HtmlText>,
    gutters: GutterLayout,
) -> Html {
    let before: Vec<_> = original.lines().collect();
    let after: Vec<_> = modified.lines().collect();
    let rows = (0..before.len().max(after.len())).map(|index| {
        let original = before.get(index).copied();
        let modified = after.get(index).copied();
        let change = original != modified;
        let mut row = horizontal(format!("{name}-row-{index}"), "editor-diff-row");
        row.children.extend([
            source_cell(name, Revision::Original, index, original, change, gutters),
            source_cell(name, Revision::Modified, index, modified, change, gutters),
        ]);
        row
    });
    let mut heading = horizontal(format!("{name}-heading"), "editor-diff-row");
    heading.children.extend([
        caption(
            format!("{name}-original-heading"),
            original_heading.into(),
            original.ends_with('\n'),
        ),
        caption(
            format!("{name}-modified-heading"),
            modified_heading.into(),
            modified.ends_with('\n'),
        ),
    ]);
    let mut viewport = scroll_rows(name.to_owned(), rows);
    if let Some((_, class)) = viewport
        .attributes
        .iter_mut()
        .find(|(attr, _)| attr.name() == Some("class"))
    {
        let placement = if gutters.mirrored {
            crate::shared::rows::SCROLLBAR_LEFT_CLASS
        } else {
            ""
        };
        *class = format!(
            "{} {SELECTABLE_DOCUMENT_CLASS} editor-diff-viewport {} {PAIRED_SCROLLBARS_CLASS} {placement}",
            class.as_ref(),
            crate::shared::rows::SCROLLBAR_VERTICAL_CLASS,
        ).into();
    }

    let mut comparison = named("Stack", format!("{name}-comparison"), None);
    comparison.attributes.push((
        "class".into(),
        "editor-diff-comparison editor-diff-frame".into(),
    ));
    comparison.children.extend([heading, viewport]);
    comparison
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Revision {
    Original,
    Modified,
}

fn source_cell(
    name: &str,
    revision: Revision,
    index: usize,
    source: Option<&str>,
    changed: bool,
    gutters: GutterLayout,
) -> Html {
    let original = revision == Revision::Original;
    let revision_key = if original { "before" } else { "after" };
    let style = match (original, changed, index == 0) {
        (true, true, _) => "editor-diff-cell editor-diff-removed",
        (false, true, _) => "editor-diff-cell editor-diff-added",
        (true, false, true) => "editor-diff-cell editor-diff-original editor-diff-active-line",
        (false, false, true) => "editor-diff-cell editor-diff-modified editor-diff-active-line",
        (true, false, false) => "editor-diff-cell editor-diff-original",
        (false, false, false) => "editor-diff-cell editor-diff-modified",
    };
    let mut cell = horizontal(format!("{name}-{revision_key}-cell-{index}"), style);
    let number_suffix = if original {
        "line-number"
    } else {
        "modified-line-number"
    };
    let number = source.map_or_else(alloc::string::String::new, |_| (index + 1).to_string());
    let number = line(
        format!("{name}-{number_suffix}-{index}"),
        number,
        "editor-diff-gutter",
    );
    let icon_name = format!("{name}-{revision_key}-icon-{index}");
    let icon = if source.is_some() && changed {
        Icon::new(icon_name, "")
            .with_utility_classes("editor-diff-marker")
            .render(if original { "minus" } else { "plus" })
    } else {
        let mut space = named("Stack", icon_name, None);
        space
            .attributes
            .push(("class".into(), "editor-diff-marker".into()));
        space
    };
    let source = line(
        format!("{name}-{revision_key}-{index}"),
        source.unwrap_or_default().to_owned(),
        CODE_LINE_CLASS,
    );
    // Order the gutter from the source edge, which changes sides on the mirrored pane.
    let icon_first = gutters.icons_before_numbers == (original && gutters.mirrored);
    let [first, second] = if icon_first {
        [icon, number]
    } else {
        [number, icon]
    };
    if original && gutters.mirrored {
        cell.children.extend([source, first, second]);
    } else {
        cell.children.extend([first, second, source]);
    }
    cell
}

fn horizontal(name: alloc::string::String, class: &str) -> Html {
    let mut node = named("Stack", name, None);
    node.attributes.extend([
        ("axis".into(), "horizontal".into()),
        ("class".into(), class.to_owned().into()),
    ]);
    node
}

fn caption(name: alloc::string::String, label: HtmlText, final_newline: bool) -> Html {
    let class = if final_newline {
        "editor-diff-caption editor-diff-final-newline"
    } else {
        "editor-diff-caption"
    };
    let mut node = text(label);
    node.attributes
        .extend([("id".into(), name.into()), ("class".into(), class.into())]);
    node
}

fn line(name: alloc::string::String, value: alloc::string::String, class: &str) -> Html {
    let mut node = text(value.into());
    node.attributes.extend([
        ("id".into(), name.into()),
        ("class".into(), class.to_owned().into()),
    ]);
    node
}
