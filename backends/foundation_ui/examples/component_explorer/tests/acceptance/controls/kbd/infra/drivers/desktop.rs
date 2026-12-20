//! Select each visible keyboard hint by its accessibility name.

use super::super::super::protocol::{Hint, Keyboard, Keycap, ShortcutReader, Shortcuts};

use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
};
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

impl ShortcutReader for DesktopDriver {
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
        let request = read_hints("", hints);
        observe(&self.observe(request).await, "", hints)
    }

    async fn find_preview(&mut self, title: &str, hints: &[Hint]) -> Shortcuts {
        let window = self.search_example(title).await;
        let mut request = read_hints("gallery-", hints);
        request.window = Some(window);
        request.absent = vec![
            text("kbd-plus".into()),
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

// Accept either theme. Compare the sampled edge with the fill and outline colors.
const FILL: [[u8; 3]; 2] = [[0xed, 0xf2, 0xfb], [0x30, 0x3d, 0x53]];
const OUTLINE: [[u8; 3]; 2] = [[0xcc, 0xd6, 0xe5], [0x52, 0x61, 0x7a]];
const TOLERANCE: u8 = 12;

fn read_hints(prefix: &str, hints: &[Hint]) -> WindowRequest {
    let sample_edges = hints
        .iter()
        .any(|hint| matches!(hint, Hint::Choice | Hint::OutlinedEnter));
    let required = hints
        .iter()
        .map(|&hint| {
            let mut selector = text(format!("{prefix}{}", name(hint)));
            selector.border = sample_edges.then(|| BorderSample {
                colors: [FILL, OUTLINE].concat(),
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
                OUTLINE.iter().any(|color| {
                    color
                        .iter()
                        .zip(pixel)
                        .all(|(expected, actual)| expected.abs_diff(actual) <= TOLERANCE)
                })
            });
            (
                hint,
                Keycap {
                    text: element.text.clone(),
                    outlined,
                    readable: element
                        .bounds
                        .as_ref()
                        .is_some_and(|b| b.width > 0. && b.height > 0.),
                },
            )
        })
        .collect();
    Shortcuts {
        keyboard: if cfg!(target_os = "macos") {
            Keyboard::Apple
        } else {
            Keyboard::Other
        },
        caps,
    }
}
