//! Run the Kbd acceptance suite through the simulated desktop host.

#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use std::future::{ready, Future};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::HeadlessDesktop;
use num_traits::ToPrimitive;
use protocol::{Area, Hint, Keyboard, Keycap, Page, Reading, ShortcutReader, Shortcuts};
use spec::{cases, KbdSpec};

use super::HeadlessSession;

const OUTLINE: [u8; 3] = [0xe5; 3];
const TOLERANCE: u8 = 6;
const VIEWPORT_WIDTH: f32 = 1141.;
const VIEWPORT_HEIGHT: f32 = 1399.;

struct Fixture<const SERVER: bool>(Option<HeadlessSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

cases!(desktop_local, Local);
cases!(desktop_in_process_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(
            HeadlessSession::open(SERVER, VIEWPORT_WIDTH, VIEWPORT_HEIGHT, true, |_| {}).await,
        );
        Ok(())
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(session) = self.0.take() {
            session.close();
        }
        ready(())
    }
}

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

fn area(bounds: gpui::Bounds<gpui::Pixels>) -> Area {
    Area {
        x: bounds.left().into(),
        y: bounds.top().into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

fn rgb(color: gpui::Hsla) -> [u8; 3] {
    let rgba: gpui::Rgba = color.into();
    [rgba.r, rgba.g, rgba.b].map(|channel| {
        (channel * 255.)
            .round()
            .to_u8()
            .expect("Read a valid color channel")
    })
}

fn matches_rgb(actual: [u8; 3], expected: [u8; 3]) -> bool {
    expected
        .into_iter()
        .zip(actual)
        .all(|(lhs, rhs)| lhs.abs_diff(rhs) <= TOLERANCE)
}

fn is_outlined(app: &mut HeadlessDesktop, id: &str) -> Option<bool> {
    let bounds = app.named_bounds(id)?.scale(app.scale_factor());
    let quads = app.painted_quads();
    let border = quads.iter().find(|quad| {
        quad.bounds == bounds
            && quad.border_color.a > 0.
            && (quad.border_widths.top.0 > 0. || quad.border_widths.left.0 > 0.)
    });
    if let Some(quad) = border {
        let color = rgb(quad.border_color);
        if matches_rgb(color, OUTLINE) {
            return Some(true);
        }
    }
    let fill = quads
        .iter()
        .filter(|quad| quad.bounds == bounds && !quad.background.is_transparent())
        .find_map(|quad| quad.background.as_solid())?;
    let color = rgb(fill);
    Some(matches_rgb(color, OUTLINE))
}

fn observe(
    app: &mut HeadlessDesktop,
    prefix: &str,
    hints: &[Hint],
    sample_edges: bool,
) -> Shortcuts {
    let caps = hints
        .iter()
        .map(|&hint| {
            let id = format!("{prefix}{}", name(hint));
            let bounds = app
                .named_bounds(&id)
                .unwrap_or_else(|| panic!("Measure {id}"));
            let text = app.named_text(&id).unwrap_or_else(|| panic!("Read {id}"));
            let outlined = sample_edges.then(|| is_outlined(app, &id).unwrap_or(false));
            (
                hint,
                Keycap {
                    text,
                    outlined,
                    area: area(bounds),
                },
            )
        })
        .collect();
    Shortcuts {
        window: Area {
            x: 0.,
            y: 0.,
            width: f64::from(VIEWPORT_WIDTH),
            height: f64::from(VIEWPORT_HEIGHT),
        },
        keyboard: if cfg!(target_os = "macos") {
            Keyboard::Apple
        } else {
            Keyboard::Other
        },
        caps,
    }
}

fn open_kbd_panel(app: &mut HeadlessDesktop) {
    assert!(app.enter_named("catalog-components"), "Open Components");
    assert!(app.enter_named("Kbd"), "Open Kbd");
    app.redraw();
}

impl<const SERVER: bool> ShortcutReader for Fixture<SERVER> {
    fn read_page(&mut self, reading: Reading) -> impl Future<Output = Page> {
        use Hint::*;
        let session = self.0.as_ref().expect("Open the Kbd fixture");
        ready(session.run(move |app| {
            open_kbd_panel(app);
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
            let heading_ids = if matches!(reading, Reading::Page | Reading::Headings) {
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
            for hint in [Plus, Minus, Escape] {
                let gallery_id = format!("gallery-{}", name(hint));
                assert!(
                    app.named_bounds(&gallery_id).is_none(),
                    "Expected {gallery_id} to stay absent inside the panel"
                );
            }
            let unexpected = app
                .displayed_descendants("panel-content")
                .into_iter()
                .filter_map(|(id, _)| {
                    if !id.starts_with("kbd-") {
                        return None;
                    }
                    if matches!(
                        id.as_str(),
                        "kbd-hints"
                            | "kbd-default-frame"
                            | "kbd-outlined-frame"
                            | "kbd-label-frame"
                    ) {
                        return None;
                    }
                    let is_text = app.named_text(&id).is_some();
                    let allowed = is_text
                        && (!matches!(reading, Reading::Page)
                            || heading_ids.contains(&id.as_str())
                            || hints.iter().any(|hint| name(*hint) == id.as_str()));
                    (!allowed).then_some(id)
                })
                .collect();
            let headings = heading_ids
                .into_iter()
                .map(|id| {
                    let text = app
                        .named_text(id)
                        .unwrap_or_else(|| panic!("Read heading {id}"));
                    let bounds = app
                        .named_bounds(id)
                        .unwrap_or_else(|| panic!("Measure heading {id}"));
                    (text, area(bounds))
                })
                .collect();
            Page {
                headings,
                hints: observe(app, "", &hints, true),
                unexpected,
            }
        }))
    }

    fn gallery_title(&mut self) -> impl Future<Output = String> {
        let session = self.0.as_ref().expect("Open the Kbd fixture");
        ready(session.run(|app| {
            app.named_text("catalog-section-title")
                .expect("Read catalog section title")
        }))
    }

    fn open_shortcuts(&mut self, hints: &[Hint]) -> impl Future<Output = Shortcuts> {
        let session = self.0.as_ref().expect("Open the Kbd fixture");
        let hints = hints.to_vec();
        ready(session.run(move |app| {
            open_kbd_panel(app);
            let sample_edges = hints
                .iter()
                .any(|hint| matches!(hint, Hint::Choice | Hint::OutlinedEnter));
            observe(app, "", &hints, sample_edges)
        }))
    }

    fn find_preview(&mut self, title: &str, hints: &[Hint]) -> impl Future<Output = Shortcuts> {
        let session = self.0.as_ref().expect("Open the Kbd fixture");
        let title = title.to_owned();
        let hints = hints.to_vec();
        ready(session.run(move |app| {
            crate::type_into(app, "component-search", &title);
            app.redraw();
            for id in ["kbd-plus", "kbd-minus", "kbd-escape", "panel-back"] {
                assert!(
                    app.named_bounds(id).is_none(),
                    "Expected {id} to stay absent in gallery preview"
                );
            }
            observe(app, "gallery-", &hints, false)
        }))
    }
}
