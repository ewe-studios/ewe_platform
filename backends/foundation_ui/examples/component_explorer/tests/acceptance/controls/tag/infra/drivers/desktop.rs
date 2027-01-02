//! Read named tag boxes in the native window.

use super::super::super::protocol::{Gallery, Item, TagReader};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
};
use foundation_ui_native::infrastructure::testing::desktop::{
    BorderSample, ElementCollection, TextChange,
};

const SIZE: &str = "tag-size";

fn selector(id: &str, role: ElementRole) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role,
        require_bounds: true,
        border: None,
    }
}

fn collect(prefix: &str, role: ElementRole) -> ElementCollection {
    ElementCollection {
        id_prefix: prefix.into(),
        role,
    }
}

fn request() -> WindowRequest {
    let mut required = vec![
        selector("panel-back", ElementRole::Button),
        selector("panel-description", ElementRole::Text),
        selector(SIZE, ElementRole::Button),
    ];
    // Solid filled tags use matching fill and border colors in native-theme.json.
    // Outline tags use bright status borders. Accept light and dark tokens in
    // standard Red Green Blue (sRGB) and macOS Display-P3 captures.
    let filled_colors: &[(&str, &[[u8; 3]])] = &[
        ("primary", &[[23, 23, 23], [250, 250, 250]]),
        (
            "secondary",
            &[[225, 225, 225], [229, 229, 229], [39, 39, 42]],
        ),
        (
            "danger",
            &[[198, 40, 40], [182, 56, 49], [185, 28, 28], [170, 46, 38]],
        ),
        (
            "success",
            &[[21, 128, 61], [60, 126, 68], [22, 101, 52], [48, 99, 57]],
        ),
        (
            "warning",
            &[[154, 91, 0], [145, 94, 30], [133, 77, 14], [125, 80, 31]],
        ),
        (
            "info",
            &[
                [14, 116, 144],
                [38, 114, 141],
                [52, 114, 141],
                [3, 105, 161],
                [45, 103, 156],
            ],
        ),
        ("custom", &[[81, 89, 233], [99, 102, 241]]),
    ];
    let outline_colors: &[(&str, &[[u8; 3]])] = &[
        ("primary", &[[23, 23, 23]]),
        ("secondary", &[[225, 225, 225], [229, 229, 229]]),
        ("danger", &[[236, 55, 62], [239, 68, 68]]),
        ("success", &[[7, 189, 87], [34, 197, 94]]),
        ("warning", &[[231, 169, 0], [234, 179, 8]]),
        ("info", &[[0, 172, 206], [6, 182, 212]]),
        ("custom", &[[81, 89, 233], [99, 102, 241]]),
    ];
    for row in ["filled", "outline", "rounded", "square"] {
        let status_colors = if row == "outline" {
            outline_colors
        } else {
            filled_colors
        };
        for &(name, colors) in status_colors {
            if name == "custom" && matches!(row, "rounded" | "square") {
                continue;
            }
            let mut tag = selector(&format!("tag-{row}-{name}"), ElementRole::Text);
            tag.border = Some(BorderSample {
                colors: colors.to_vec(),
                tolerance: 10,
            });
            required.push(tag);
        }
    }
    WindowRequest {
        required,
        collect: vec![
            collect("panel-title", ElementRole::Text),
            collect("tag-", ElementRole::Text),
            collect("tag-", ElementRole::Image),
            collect("tag-", ElementRole::Button),
        ],
        ..WindowRequest::default()
    }
}

fn item(view: &WindowObservation, id: &str) -> Item {
    let node = &view.elements[id];
    if node.border.is_some() {
        let status = if node.text == "Tag" {
            "primary".to_owned()
        } else {
            node.text.to_ascii_lowercase()
        };
        assert_eq!(
            id.rsplit('-').next(),
            Some(status.as_str()),
            "Status name for {id}"
        );
    }
    let bounds = node.bounds.expect("Measure the visible element");
    Item {
        label: node.text.clone(),
        edge: node.border,
        x: bounds.x,
        y: bounds.y,
        width: bounds.width,
        height: bounds.height,
    }
}

fn ordered(view: &WindowObservation, prefix: &str) -> Vec<Item> {
    let mut items = view
        .elements
        .keys()
        .filter(|id| id.starts_with(prefix))
        .map(|id| item(view, id))
        .collect::<Vec<_>>();
    items.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    items
}

fn gallery(view: &WindowObservation) -> Gallery {
    let headings = ordered(view, "tag-heading-");
    let groups = [
        "tag-filled-",
        "tag-outline-",
        "tag-rounded-",
        "tag-square-",
        "tag-color-",
    ]
    .map(|prefix| ordered(view, prefix));
    let mut icons = Vec::new();
    let mut actions = Vec::new();
    let tag_elements = view
        .elements
        .iter()
        .filter(|(id, _)| id.starts_with("tag-"));
    let count = tag_elements.clone().count();
    for (id, node) in tag_elements {
        match node.role {
            Some(ElementRole::Image) => icons.push(id.clone()),
            Some(ElementRole::Button) => actions.push(id.clone()),
            _ => {}
        }
    }
    let known = headings.len() + groups.iter().map(Vec::len).sum::<usize>() + actions.len();
    assert_eq!(count, known, "Unexpected Tag content");
    Gallery {
        title: view
            .elements
            .get("panel-title")
            .filter(|node| node.role == Some(ElementRole::Text))
            .and_then(|node| node.bounds)
            .filter(|bounds| bounds.width > 0.0 && bounds.height > 0.0)
            .map(|_| item(view, "panel-title")),
        description: item(view, "panel-description"),
        size: item(view, SIZE),
        headings,
        groups,
        icons,
        actions,
    }
}

impl TagReader for DesktopDriver {
    async fn open_tags(&mut self) -> Gallery {
        let panel = self.open_example(Example::Tag).await;
        gallery(
            &self
                .observe(WindowRequest {
                    window: Some(panel.window),
                    ..request()
                })
                .await,
        )
    }

    async fn size_menu(&mut self) -> Vec<String> {
        let view = self
            .observe(WindowRequest {
                steps: vec![WindowStep::Press { id: SIZE.into() }],
                required: ["xsmall", "small", "medium", "large"]
                    .map(|size| selector(&format!("tag-size-{size}"), ElementRole::Button))
                    .to_vec(),
                collect: vec![collect("tag-size-", ElementRole::Button)],
                ..WindowRequest::default()
            })
            .await;
        ordered(&view, "tag-size-")
            .into_iter()
            .map(|item| item.label)
            .collect()
    }

    async fn choose(&mut self, size: &str, previous: &str) -> Gallery {
        gallery(
            &self
                .observe(WindowRequest {
                    steps: vec![WindowStep::Press {
                        id: format!("tag-size-{}", size.to_ascii_lowercase()),
                    }],
                    text_change: Some(TextChange {
                        id: SIZE.into(),
                        previous: previous.into(),
                    }),
                    ..request()
                })
                .await,
        )
    }
}
