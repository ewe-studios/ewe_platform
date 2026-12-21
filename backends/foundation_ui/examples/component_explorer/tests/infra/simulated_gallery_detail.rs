//! Drive the gallery through simulated desktop input.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

use crate::gallery_detail::protocol::{
    Action, AfterTyping, Component, GalleryDetailPanel, InputRejected, ScrollArea, Search, Target,
    WindowSize,
};

pub(crate) struct SimulatedGalleryDetail {
    host: HeadlessDesktop,
}

impl SimulatedGalleryDetail {
    // GPUI keeps the window on its creating thread across scenario awaits.
    pub(crate) fn run(server: bool, scenario: impl std::ops::AsyncFnOnce(&mut Self)) {
        foundation_core::valtron::block_on_future_scoped(async {
            let mut fixture = Self::setup(server).await;
            scenario(&mut fixture).await;
        });
    }

    pub(crate) async fn setup(server: bool) -> Self {
        Self {
            host: crate::explorer(server).await,
        }
    }

    pub(crate) fn host(&mut self) -> &mut HeadlessDesktop {
        &mut self.host
    }
}

fn target_name(target: Target) -> &'static str {
    use Component::*;
    use Target::*;

    match target {
        CatalogHeading => "catalog-title",
        CatalogIntroduction => "catalog-intro",
        CatalogCard(Button) => "gallery-card-Button",
        CatalogCard(Calendar) => "gallery-card-Calendar",
        CatalogCard(Input) => "gallery-card-Input",
        CatalogLink(Button) => "Button",
        CatalogLink(Calendar) => "Calendar",
        CatalogLink(Input) => "Input",
        StoriesTab => "catalog-stories",
        LanguageStoryGroup => "story-group-language",
        DetailHeading => "panel-title",
        DetailRow(Button) => "panel-side-Button",
        DetailRow(Calendar) => "panel-side-Calendar",
        DetailRow(Input) => "panel-side-Input",
        SearchField(Search::Catalog) => "component-search",
        SearchField(Search::DetailRail) => "panel-side-search",
        Back => "panel-back",
    }
}

fn wheel(host: &mut HeadlessDesktop, area: ScrollArea) -> Result<(), InputRejected> {
    let (name, distance) = match area {
        ScrollArea::DetailRail => ("panel-side-scroll", -220.),
        ScrollArea::Example => ("panel-detail-scroll", -240.),
    };
    let bounds = host.named_bounds(name).ok_or(InputRejected)?;
    host.scroll_event(ScrollEvent {
        position: point(bounds.right() - px(4.), bounds.center().y),
        delta: ScrollDelta::Pixels(point(px(0.), px(distance))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    host.redraw();
    Ok(())
}

impl GalleryDetailPanel for SimulatedGalleryDetail {
    async fn rapid_search(
        &mut self,
        query: &str,
        finish: AfterTyping,
    ) -> Result<(), InputRejected> {
        let mut keys = query.chars();
        let first = keys.next().ok_or(InputRejected)?;
        if !self.host.focus_named("component-search") {
            return Err(InputRejected);
        }
        let hold = self.host.hold_next_reply().map_err(|_| InputRejected)?;
        self.host.press_key(&first.to_string());
        hold.wait_ready().await.map_err(|_| InputRejected)?;
        for key in keys {
            self.host.press_key(&key.to_string());
        }
        match finish {
            AfterTyping::Stay => {}
            AfterTyping::Tab => self.host.press_key("tab"),
            AfterTyping::Clear => {
                for _ in query.chars() {
                    self.host.press_key("backspace");
                }
            }
        }
        hold.release().map_err(|_| InputRejected)?;
        self.host.redraw();
        if self.host.surface_error().is_some() {
            return Err(InputRejected);
        }
        Ok(())
    }

    fn has_card(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(
            self.host
                .named_enabled(&format!("gallery-card-{name}"))
                .is_some(),
        )
    }

    fn act(&mut self, action: Action) -> impl Future<Output = Result<(), InputRejected>> {
        match action {
            Action::Enter(target) => {
                if !self.host.enter_named(target_name(target)) {
                    return ready(Err(InputRejected));
                }
                if matches!(target, Target::CatalogLink(Component::Input)) {
                    // Settle the Input detail before checking the rail or changing its viewport.
                    self.host.redraw();
                }
            }
            Action::Focus(target) => {
                if !self.host.focus_named(target_name(target)) {
                    return ready(Err(InputRejected));
                }
            }
            Action::SubmitSearch(search, query) => {
                crate::type_into(
                    &mut self.host,
                    target_name(Target::SearchField(search)),
                    query,
                );
            }
            Action::ScrollDown(area) => return ready(wheel(&mut self.host, area)),
            Action::Resize(window) => {
                let (width, height) = match window {
                    WindowSize::CompactShort => (640., 590.),
                    WindowSize::CompactTall => (640., 760.),
                    WindowSize::Wide => (1320., 900.),
                };
                self.host.resize(size(px(width), px(height)));
            }
        }
        ready(Ok(()))
    }

    fn is_shown(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.named_bounds(target_name(target)).is_some())
    }

    fn has_focus(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.focused_name().as_deref() == Some(target_name(target)))
    }

    fn rail_selection(&mut self, component: Component) -> impl Future<Output = Option<bool>> {
        ready(
            self.host
                .selected_flag(target_name(Target::DetailRow(component))),
        )
    }

    fn detail_heading(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text(target_name(Target::DetailHeading)))
    }

    fn query(&mut self, search: Search) -> impl Future<Output = Option<String>> {
        ready(
            self.host
                .named_value(target_name(Target::SearchField(search))),
        )
    }
}
