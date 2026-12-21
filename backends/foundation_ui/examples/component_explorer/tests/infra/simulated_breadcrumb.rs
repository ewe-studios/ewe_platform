//! Read the same named controls that the desktop draws.

use crate::breadcrumb::protocol::{Breadcrumb, Level, Section};
use foundation_ui_native::desktop::{px, HeadlessDesktop};

use gpui::{Bounds, Quad, Rgba, ScaledPixels};
use std::future::{ready, Future};

fn luminance(color: Rgba) -> f32 {
    let linear = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

fn contrast(background: Rgba, text: &str) -> f32 {
    let color = Rgba::try_from(text).expect("Read the text color");
    let base = luminance(background);
    let ink = luminance(background.blend(color));
    (base.max(ink) + 0.05) / (base.min(ink) + 0.05)
}

// Sample the empty left margin inside the section. Include inherited backgrounds.
fn frame_fill(paint: &[Quad], frame: Bounds<ScaledPixels>) -> Rgba {
    let mut sample = frame.center();
    sample.x.0 = frame.left().0 + frame.size.width.0 / 8.;
    let mut background: Option<Rgba> = None;
    for layer in paint {
        if !layer.bounds.contains(&sample)
            || !layer.content_mask.bounds.contains(&sample)
            || layer.background.is_transparent()
        {
            continue;
        }
        let color: Rgba = layer
            .background
            .as_solid()
            .expect("A solid path background")
            .into();
        if (color.a - 1.).abs() < f32::EPSILON {
            background = Some(color);
        } else if let Some(base) = background {
            background = Some(base.blend(color));
        }
    }
    background.expect("Measure an opaque background behind the path")
}

fn unboxed(
    paint: &[Quad],
    frame: Bounds<ScaledPixels>,
    label: Bounds<ScaledPixels>,
    base: Rgba,
) -> bool {
    let center = label.center();
    !paint.iter().any(|layer| {
        let area = layer.bounds;
        if !area.contains(&center)
            || !layer.content_mask.bounds.contains(&center)
            || area.size.width >= frame.size.width
            || area.size.height >= frame.size.height
        {
            return false;
        }
        let edges = &layer.border_widths;
        let border = layer.border_color.a > 0.
            && [edges.left, edges.right, edges.top, edges.bottom]
                .iter()
                .any(|edge| edge.0 > 0.);
        let fill = !layer.background.is_transparent()
            && layer
                .background
                .as_solid()
                .is_none_or(|color| base.blend(color.into()) != base);
        border || fill
    })
}

pub(crate) struct DesktopBreadcrumb {
    pub(crate) app: HeadlessDesktop,
    reversed: bool,
}

fn name(level: Level) -> &'static str {
    match level {
        Level::DefaultHome => "breadcrumb-default-home",
        Level::DefaultDocuments => "breadcrumb-default-documents",
        Level::DefaultProjects => "breadcrumb-default-projects",
        Level::Home => "breadcrumb-home",
        Level::Documents => "breadcrumb-documents",
        Level::Projects => "breadcrumb-projects",
        Level::Current => "breadcrumb-current",
    }
}

impl DesktopBreadcrumb {
    pub(crate) async fn open(server: bool) -> Self {
        Self::gallery(server, true).await
    }

    pub(crate) async fn preview(server: bool) -> Self {
        Self::gallery(server, false).await
    }

    async fn gallery(server: bool, detail: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("gallery-category").await;
        catalog.tap("category-navigation").await;
        if detail {
            catalog.tap("Breadcrumb").await;
        }
        let (view, core) = catalog.into_view();
        let app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            gpui::size(px(1141.), px(1399.)),
            crate::native_theme().expect("Load Explorer theme"),
            &crate::launch_assets(),
            !server,
        );
        assert_eq!(app.surface_error(), None);
        Self {
            app,
            reversed: false,
        }
    }

    fn text(&mut self, id: &str) -> String {
        assert!(self.app.named_bounds(id).is_some(), "Display {id}");
        self.app
            .named_text(id)
            .unwrap_or_else(|| panic!("Read {id}"))
    }

    fn section(&mut self, prefix: &str, levels: &[Level]) -> Section {
        let heading = self.text(&format!("{prefix}-title"));

        let frame = self
            .app
            .named_bounds(&format!("{prefix}-frame"))
            .expect("Measure the example");

        let scale = self.app.scale_factor();
        let mut paint = self.app.painted_quads();
        paint.sort_by_key(|layer| layer.order);
        let surface = frame.scale(scale);
        let background = frame_fill(&paint, surface);
        let mut plain_labels = true;
        let mut colors = Vec::new();
        let mut chevrons = Vec::new();
        let mut boxes = Vec::new();
        for (index, &level) in levels.iter().enumerate() {
            let id = name(level);

            let bounds = self.app.named_bounds(id).expect("Measure the path level");
            plain_labels &= unboxed(&paint, surface, bounds.scale(scale), background);
            boxes.push(bounds);
            colors.push(self.app.named_text_color(id).expect("Read the label color"));
            let divider = format!("{prefix}-separator-{index}");
            if let Some(bounds) = self.app.named_bounds(&divider) {
                assert!(index + 1 < levels.len(), "No trailing separator");
                assert!(
                    (bounds.size.width - px(14.)).abs() <= px(1.),
                    "Chevron width"
                );
                assert!(
                    (bounds.size.height - px(14.)).abs() <= px(1.),
                    "Chevron height"
                );
                boxes.push(bounds);
                let source = self
                    .app
                    .image_source(&divider)
                    .expect("Read the separator icon");
                chevrons.push(match source.rsplit('/').next() {
                    Some("chevron-left.svg") => "ChevronLeft".to_owned(),
                    Some("chevron-right.svg") => "ChevronRight".to_owned(),
                    _ => source,
                });
            }
        }
        if self.reversed {
            boxes.reverse();
        }
        let first = boxes.first().unwrap();
        let last = boxes.last().unwrap();
        let margin = first.left() - frame.left();
        let end_margin = frame.right() - last.right();
        let spaced = boxes.windows(2).all(|pair| {
            let gap = pair[1].left() - pair[0].right();
            (px(5.)..=px(7.)).contains(&gap)
                && (pair[1].center().y - pair[0].center().y).abs() <= px(2.)
        });
        let current = colors.pop().unwrap();
        let last_emphasized = colors.iter().all(|color| {
            color == &colors[0]
                && color != &current
                && contrast(background, &current) > contrast(background, color)
                && contrast(background, color) > 1.
        });
        Section {
            heading,
            chevrons,
            margins: (margin.into(), end_margin.into()),
            spaced,
            plain_labels,
            last_emphasized,
        }
    }
}

impl Breadcrumb for DesktopBreadcrumb {
    fn description(&mut self) -> impl Future<Output = String> {
        ready(self.text("panel-description"))
    }

    fn paths(&mut self) -> impl Future<Output = [Vec<String>; 2]> {
        use Level::*;
        let mut read = |levels: &[Level]| {
            let mut entries = levels
                .iter()
                .map(|&level| {
                    let id = name(level);
                    let text = self.text(id);
                    (self.app.named_bounds(id).unwrap().left(), text)
                })
                .collect::<Vec<_>>();
            entries.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("Compare label positions"));
            entries.into_iter().map(|(_, text)| text).collect()
        };
        ready([
            read(&[DefaultHome, DefaultDocuments, DefaultProjects]),
            read(&[Home, Documents, Projects, Current]),
        ])
    }

    fn sections_align(&mut self) -> impl Future<Output = bool> {
        let [plain, active] = ["breadcrumb-default", "breadcrumb-interactive"].map(|prefix| {
            ["title", "description", "frame"].map(|part| {
                let id = format!("{prefix}-{part}");
                self.app
                    .named_bounds(&id)
                    .unwrap_or_else(|| panic!("Measure {id}"))
            })
        });
        let aligned = [plain, active].iter().all(|[title, help, frame]| {
            title.bottom() <= help.top()
                && help.bottom() <= frame.top()
                && (title.left() - frame.left()).abs() <= px(2.)
                && (help.left() - frame.left()).abs() <= px(2.)
        });
        ready(
            aligned
                && plain[2].bottom() < active[0].top()
                && (plain[2].left() - active[2].left()).abs() <= px(2.)
                && (plain[2].right() - active[2].right()).abs() <= px(2.)
                && (plain[2].size.height - active[2].size.height).abs() <= px(2.),
        )
    }

    fn titles(&mut self) -> impl Future<Output = [(String, String); 2]> {
        ready(
            ["breadcrumb-default", "breadcrumb-interactive"].map(|prefix| {
                (
                    self.text(&format!("{prefix}-title")),
                    self.text(&format!("{prefix}-description")),
                )
            }),
        )
    }

    fn trails(&mut self) -> impl Future<Output = [Section; 2]> {
        use Level::*;
        ready([
            self.section(
                "breadcrumb-default",
                &[DefaultHome, DefaultDocuments, DefaultProjects],
            ),
            self.section(
                "breadcrumb-interactive",
                &[Home, Documents, Projects, Current],
            ),
        ])
    }

    fn click(&mut self, level: Level) -> impl Future<Output = ()> {
        let point = self
            .app
            .named_bounds(name(level))
            .unwrap_or_else(|| panic!("Find {level:?}"))
            .center();
        self.app.pointer_press(point);
        self.app.pointer_release(point);
        self.app.redraw();
        ready(())
    }

    fn selection(&mut self) -> impl Future<Output = Option<String>> {
        ready(
            self.app
                .named_bounds("breadcrumb-result")
                .map(|_| self.text("breadcrumb-result")),
        )
    }

    fn has_reset(&mut self) -> impl Future<Output = bool> {
        ready(self.app.named_bounds("breadcrumb-reset").is_some())
    }

    fn links(&mut self) -> impl Future<Output = Vec<String>> {
        let tree: serde_json::Value = serde_json::from_str(
            &self
                .app
                .current_accessibility_tree()
                .expect("Read the page"),
        )
        .expect("Read accessibility nodes");
        ready(
            tree["nodes"]
                .as_object()
                .unwrap()
                .values()
                .map(|node| &node["aria"])
                .filter(|item| item["role"] == "Link")
                .filter_map(|item| item["label"].as_str())
                .filter(|label| matches!(*label, "Home" | "Documents" | "Projects" | "Current"))
                .map(str::to_owned)
                .collect(),
        )
    }

    fn right_to_left(&mut self) -> impl Future<Output = ()> {
        assert!(self.app.enter_named("panel-back"));
        assert!(self.app.enter_named("catalog-stories"));
        assert!(self.app.enter_named("focused-command"));
        assert!(self.app.invoke_named("language-ar"));
        assert!(self.app.enter_named("show-catalog"));
        assert!(self.app.enter_named("catalog-components"));
        assert!(self.app.enter_named("gallery-category"));
        assert!(self.app.enter_named("category-navigation"));
        assert!(self.app.enter_named("Breadcrumb"));
        self.app.redraw();
        self.reversed = true;
        ready(())
    }

    fn switch_theme(&mut self) -> impl Future<Output = ()> {
        let dark = self.app.is_dark();
        assert!(self.app.enter_named("catalog-theme"));
        self.app.redraw();
        assert_ne!(self.app.is_dark(), dark);
        ready(())
    }
}
