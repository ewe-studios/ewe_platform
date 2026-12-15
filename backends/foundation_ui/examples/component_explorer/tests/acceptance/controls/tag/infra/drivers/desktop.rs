//! Read visible labels and their bounds in the same native window.

use super::super::super::protocol::{LabelLists, TagExamples, TagReader, TagSize, TagWidths};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
};
use foundation_ui_native::infrastructure::testing::desktop::{
    ElementBounds, ElementCollection, TextChange,
};

const FILLED: &str = "tag-filled-danger";
const OUTLINE: &str = "tag-outline-danger";
const SIZE: &str = "tag-size";

fn text(id: &str) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role: ElementRole::Text,
        require_bounds: true,
        border: None,
    }
}

fn request(ids: &[&str]) -> WindowRequest {
    WindowRequest {
        required: ids.iter().map(|id| text(id)).collect(),
        ..WindowRequest::default()
    }
}

fn widths(view: &WindowObservation) -> TagWidths {
    TagWidths {
        size: view.elements[SIZE].text.clone(),
        filled: view.elements[FILLED]
            .bounds
            .expect("Measure filled tag")
            .width,
        outline: view.elements[OUTLINE]
            .bounds
            .expect("Measure outline tag")
            .width,
        labels: [FILLED, OUTLINE].map(|id| view.elements[id].text.clone()),
    }
}

fn ordered_labels(tags: impl Iterator<Item = (ElementBounds, String)>) -> Vec<String> {
    let mut items = tags.collect::<Vec<_>>();
    items.sort_by(|(a, _), (b, _)| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    items.into_iter().map(|(_, label)| label).collect()
}

fn ordered(view: &WindowObservation, names: &[String]) -> Vec<String> {
    ordered_labels(names.iter().map(|id| {
        let tag = &view.elements[id];
        let bounds = tag.bounds.expect("Locate the tag");
        (bounds, tag.text.clone())
    }))
}

async fn compare(driver: &mut DesktopDriver, rows: [&str; 2], custom: bool) -> LabelLists {
    driver.open_example(Example::Tag).await;
    let mut names = vec![
        "primary",
        "secondary",
        "danger",
        "success",
        "warning",
        "info",
    ];
    if custom {
        names.push("custom");
    }
    let [first, second] = rows.map(|row| {
        names
            .iter()
            .map(|name| format!("tag-{row}-{name}"))
            .collect::<Vec<_>>()
    });
    let view = driver
        .observe(WindowRequest {
            required: first.iter().chain(&second).map(|name| text(name)).collect(),
            absent: if custom {
                Vec::new()
            } else {
                rows.map(|row| text(&format!("tag-{row}-custom"))).to_vec()
            },
            ..WindowRequest::default()
        })
        .await;
    LabelLists {
        first: ordered(&view, &first),
        second: ordered(&view, &second),
    }
}

impl TagReader for DesktopDriver {
    async fn catalog_section(&mut self) -> String {
        self.observe(request(&["catalog-section-title"]))
            .await
            .elements["catalog-section-title"]
            .text
            .clone()
    }

    async fn open_tags(&mut self) -> TagExamples {
        self.open_example(Example::Tag).await;
        let view = self.observe(request(&[FILLED, OUTLINE])).await;
        let filled = &view.elements[FILLED];
        let outline = &view.elements[OUTLINE];
        let upper = filled.bounds.expect("Locate the filled danger tag");
        let lower = outline.bounds.expect("Locate the outline danger tag");
        TagExamples {
            separate_rows: upper.y + upper.height <= lower.y,
            filled: filled.text.clone(),
            outline: outline.text.clone(),
        }
    }

    async fn open_styles(&mut self) -> LabelLists {
        compare(self, ["filled", "outline"], true).await
    }

    async fn open_shapes(&mut self) -> LabelLists {
        compare(self, ["rounded", "square"], false).await
    }

    async fn open_colors(&mut self) -> Vec<String> {
        self.open_example(Example::Tag).await;
        let view = self
            .observe(WindowRequest {
                collect: vec![ElementCollection {
                    id_prefix: "tag-color-".into(),
                    role: ElementRole::Text,
                }],
                ..WindowRequest::default()
            })
            .await;
        ordered_labels(view.elements.into_values().map(|tag| {
            let bounds = tag.bounds.expect("Locate the color tag");
            (bounds, tag.text)
        }))
    }

    async fn open_and_measure(&mut self) -> TagWidths {
        self.open_example(Example::Tag).await;
        widths(&self.observe(request(&[SIZE, FILLED, OUTLINE])).await)
    }

    async fn resize(&mut self, size: TagSize, previous_size: &str) -> TagWidths {
        let id = match size {
            TagSize::ExtraSmall => "tag-size-xsmall",
            TagSize::Small => "tag-size-small",
            TagSize::Medium => "tag-size-medium",
            TagSize::Large => "tag-size-large",
        };
        let view = self
            .observe(WindowRequest {
                steps: vec![WindowStep::Press { id: id.into() }],
                text_change: Some(TextChange {
                    id: SIZE.into(),
                    previous: previous_size.into(),
                }),
                ..request(&[SIZE, FILLED, OUTLINE])
            })
            .await;
        widths(&view)
    }
}
