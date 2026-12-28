//! Drive the Table gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use num_traits::ToPrimitive;

use super::protocol::{Input, Rect, Size, TablePanel, TableSection};

pub(super) struct SimulatedTable<const SERVER: bool>(DesktopTable);

pub(super) struct DesktopTable {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedTable<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopTable { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopTable {
        &mut self.0
    }
}

impl TablePanel for DesktopTable {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenTable => self.app.enter_named("Table"),
            Input::OpenSizeMenu => self.app.enter_named("table-size"),
            Input::ChooseSize(size) => {
                let id = match size {
                    Size::XSmall => "table-size-xsmall",
                    Size::Small => "table-size-small",
                    Size::Medium => "table-size-medium",
                    Size::Large => "table-size-large",
                };
                self.app.enter_named(id)
            }
            Input::HoverRow(section, row) => {
                let id = match section {
                    TableSection::Default => format!("table-default-row-{row}"),
                    TableSection::Bordered => format!("table-bordered-row-{row}"),
                };
                if let Some(bounds) = self.app.named_bounds(&id) {
                    self.app.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::HoverAway => {
                if let Some(bounds) = self.app.named_bounds("panel-title") {
                    self.app.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
        };
        self.app.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn menu_checked(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        let id = match size {
            Size::XSmall => "table-size-xsmall",
            Size::Small => "table-size-small",
            Size::Medium => "table-size-medium",
            Size::Large => "table-size-large",
        };
        ready(Some(
            self.app.named_bounds(&format!("{id}-check")).is_some(),
        ))
    }

    fn row_fill(
        &mut self,
        section: TableSection,
        row: usize,
    ) -> impl Future<Output = Option<[u8; 3]>> {
        let id = match section {
            TableSection::Default => format!("table-default-row-{row}"),
            TableSection::Bordered => format!("table-bordered-row-{row}"),
        };
        let Some(bounds) = self.app.named_bounds(&id) else {
            return ready(None);
        };
        let scaled = bounds.scale(self.app.scale_factor());
        let fill = self
            .app
            .painted_quads()
            .into_iter()
            .rev()
            .find(|quad| {
                quad.bounds == scaled
                    && quad
                        .background
                        .as_solid()
                        .is_some_and(|c| !c.is_transparent())
            })
            .and_then(|quad| quad.background.as_solid())
            .map(|color| {
                let rgba: gpui::Rgba = color.into();
                [rgba.r, rgba.g, rgba.b].map(|c| (c * 255.).round().to_u8().unwrap_or(0))
            });
        ready(fill)
    }

    fn tag_outline(&mut self, row: usize) -> impl Future<Output = Option<[u8; 3]>> {
        let id = format!("table-default-row-{row}-tag");
        let Some(bounds) = self.app.named_bounds(&id) else {
            return ready(None);
        };
        let scaled = bounds.scale(self.app.scale_factor());
        let border = self
            .app
            .painted_quads()
            .into_iter()
            .rev()
            .find(|quad| {
                quad.bounds == scaled
                    && quad.border_color.a > 0.
                    && (quad.border_widths.top.0 > 0. || quad.border_widths.left.0 > 0.)
            })
            .map(|quad| {
                let rgba: gpui::Rgba = quad.border_color.into();
                [rgba.r, rgba.g, rgba.b].map(|c| (c * 255.).round().to_u8().unwrap_or(0))
            });
        ready(border)
    }
}
