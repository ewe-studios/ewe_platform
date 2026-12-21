use super::super::super::protocol::PaginationNavigation;
use crate::simulated_pagination::{open, resize, EDITABLE_NEXT, LOCKED_NEXT};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedPagination<const SERVER: bool>(DesktopPagination);

pub(crate) struct DesktopPagination(HeadlessDesktop);

impl<const SERVER: bool> SimulatedPagination<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopPagination(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopPagination {
        &mut self.0
    }
}

impl PaginationNavigation for DesktopPagination {
    async fn prepare_narrow_results(&mut self) {
        resize(&mut self.0, 1320.);
        resize(&mut self.0, 640.);
    }

    fn click_next(&mut self) -> impl Future<Output = Option<String>> {
        let point = self
            .0
            .named_bounds(EDITABLE_NEXT)
            .expect("Draw the editable Next control")
            .center();
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.0.redraw();
        ready(self.0.named_text("pagination-current"))
    }

    fn focus_locked_next(&mut self) -> impl Future<Output = bool> {
        ready(self.0.focus_named(LOCKED_NEXT))
    }

    fn focus_editable_next(&mut self) -> impl Future<Output = bool> {
        ready(self.0.focus_named(EDITABLE_NEXT))
    }

    fn press_enter(&mut self) -> impl Future<Output = Option<String>> {
        self.0.press_key("enter");
        self.0.redraw();
        ready(self.0.named_text("pagination-current"))
    }
}
