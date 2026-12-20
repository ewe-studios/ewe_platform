//! Select each visible keyboard hint by its accessibility name.

use super::super::super::protocol::{
    Area, Hint, Keyboard, Keycap, Page, Reading, ShortcutReader, Shortcuts,
};

use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
};
use foundation_ui::gpui::inspection::{ElementBounds, ElementCollection};
use foundation_ui_native::infrastructure::testing::desktop::BorderSample;

fn name(hint: Hint) -> &'static str {
    match hint {
        Hint::Plus => "kbd-plus",
        Hint::Minus => "kbd-minus",
        Hint::Escape => "kbd-escape",
        Hint::ShiftP => "kbd-shift-p",
        Hint::ControlT => "kbd-control-t",
        Hint::Backspace => "kbd-backspace",
        Hint::Slash => "kbd-slash",
        Hint::Enter => "kbd-enter",
        Hint::OutlinedShiftP => "kbd-outlined-shift-p",
        Hint::OutlinedControlT => "kbd-outlined-control-t",
        Hint::OutlinedEnter => "kbd-outlined-enter",
        Hint::Abbreviation => "kbd-label-esc",
        Hint::Range => "kbd-label-range",
        Hint::Arrows => "kbd-label-arrows",
        Hint::Choice => "kbd-label-choice",
    }
}

fn area(bounds: Option<ElementBounds>) -> Area {
    let ElementBounds {
        x,
        y,
        width,
        height,
    } = bounds.expect("Measure visible text");
    Area {
        x,
        y,
        width,
        height,
    }
}

impl ShortcutReader for DesktopDriver {
    async fn read_page(&mut self, reading: Reading) -> Page {
        use Hint::*;
        let detail = self.open_example(Example::Kbd).await;
        let mut hints = Vec::new();
        if matches!(reading, Reading::Page | Reading::Defaults) {
            hints.extend([
                ShiftP, ControlT, Minus, Plus, Escape, Backspace, Slash, Enter,
            ]);
        }
        if matches!(reading, Reading::Page | Reading::Comparison) {
            hints.extend([
                OutlinedShiftP,
                OutlinedControlT,
                OutlinedEnter,
                Abbreviation,
                Range,
                Arrows,
                Choice,
            ]);
        }
        let headings = if matches!(reading, Reading::Page | Reading::Headings) {
            vec![
                "panel-title",
                "panel-description",
                "kbd-default-title",
                "kbd-default-description",
                "kbd-outlined-title",
                "kbd-outlined-description",
                "kbd-label-title",
                "kbd-label-description",
            ]
        } else {
            vec![]
        };
        let mut request = read_hints("", &hints, true);
        request.window = Some(detail.window);
        request.absent = [Plus, Minus, Escape]
            .into_iter()
            .map(|hint| text(format!("gallery-{}", name(hint))))
            .collect();
        request
            .required
            .extend(headings.iter().map(|id| text((*id).into())));
        request.collect = [
            ElementRole::Text,
            ElementRole::Image,
            ElementRole::Button,
            ElementRole::RadioButton,
            ElementRole::Checkbox,
            ElementRole::TextField,
        ]
        .into_iter()
        .map(|role| ElementCollection {
            id_prefix: "kbd-".into(),
            role,
        })
        .collect();
        let window = self.observe(request).await;
        let unexpected = window
            .elements
            .iter()
            .filter(|(id, element)| {
                id.starts_with("kbd-")
                    && (element.role.is_some_and(|role| role != ElementRole::Text)
                        || (matches!(reading, Reading::Page)
                            && !headings.contains(&id.as_str())
                            && !hints.iter().any(|hint| name(*hint) == id.as_str())))
            })
            .map(|(id, _)| id.clone())
            .collect();
        let headings = headings
            .into_iter()
            .map(|id| {
                let element = &window.elements[id];
                (element.text.clone(), area(element.bounds))
            })
            .collect();
        Page {
            headings,
            hints: observe(&window, "", &hints),
            unexpected,
        }
    }

    async fn gallery_title(&mut self) -> String {
        let title = "catalog-section-title";
        let window = self
            .observe(WindowRequest {
                required: vec![
                    text(title.to_owned()),
                    ElementSelector {
                        id: "component-search".into(),
                        role: ElementRole::TextField,
                        require_bounds: true,
                        border: None,
                    },
                ],
                ..WindowRequest::default()
            })
            .await;
        window.elements[title].text.clone()
    }

    async fn open_shortcuts(&mut self, hints: &[Hint]) -> Shortcuts {
        self.open_example(Example::Kbd).await;
        let request = read_hints(
            "",
            hints,
            hints
                .iter()
                .any(|hint| matches!(hint, Hint::Choice | Hint::OutlinedEnter)),
        );
        observe(&self.observe(request).await, "", hints)
    }

    async fn find_preview(&mut self, title: &str, hints: &[Hint]) -> Shortcuts {
        let window = self.search_example(title).await;
        let mut request = read_hints("gallery-", hints, false);
        request.window = Some(window);
        request.absent = vec![
            text("kbd-plus".into()),
            text("kbd-minus".into()),
            text("kbd-escape".into()),
            ElementSelector {
                id: "panel-back".into(),
                role: ElementRole::Button,
                require_bounds: false,
                border: None,
            },
        ];
        observe(&self.observe(request).await, "gallery-", hints)
    }
}

fn text(id: String) -> ElementSelector {
    ElementSelector {
        id,
        role: ElementRole::Text,
        require_bounds: true,
        border: None,
    }
}

// The Kit light capture distinguishes the muted fill from the outline.
// Dark mode uses the same color for both edges.
const FILL: [u8; 3] = [0xf5; 3];
const OUTLINE: [u8; 3] = [0xe5; 3];
const TOLERANCE: u8 = 6;

fn read_hints(prefix: &str, hints: &[Hint], sample_edges: bool) -> WindowRequest {
    let required = hints
        .iter()
        .map(|&hint| {
            let mut selector = text(format!("{prefix}{}", name(hint)));
            selector.border = sample_edges.then(|| BorderSample {
                colors: vec![FILL, OUTLINE],
                tolerance: TOLERANCE,
            });
            selector
        })
        .collect();
    WindowRequest {
        required,
        ..WindowRequest::default()
    }
}

fn observe(window: &WindowObservation, prefix: &str, hints: &[Hint]) -> Shortcuts {
    let caps = hints
        .iter()
        .map(|&hint| {
            let id = format!("{prefix}{}", name(hint));
            let element = &window.elements[&id];
            let outlined = element.border.map(|pixel| {
                OUTLINE
                    .iter()
                    .zip(pixel)
                    .all(|(expected, actual)| expected.abs_diff(actual) <= TOLERANCE)
            });
            (
                hint,
                Keycap {
                    text: element.text.clone(),
                    outlined,
                    area: area(element.bounds),
                },
            )
        })
        .collect();
    Shortcuts {
        window: area(window.window_bounds),
        keyboard: if cfg!(target_os = "macos") {
            Keyboard::Apple
        } else {
            Keyboard::Other
        },
        caps,
    }
}
