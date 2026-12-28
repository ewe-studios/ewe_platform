//! Compare only the saved evidence with the approved gallery.
use super::driver::{Catalog, Choice, Driver, Header, View, Window};
pub(super) struct Steps {
    driver: Driver,
    view: View,
    header: Option<Header>,
    accepted: Option<bool>,
    catalog: Option<Catalog>,
    choice: Option<Choice>,
}
impl Steps {
    pub(super) async fn start(server: bool, filtered: bool) -> Self {
        let mut driver = Driver::start(server, filtered).await;
        let view = driver.observe();
        Self {
            driver,
            view,
            header: None,
            accepted: None,
            catalog: None,
            choice: None,
        }
    }
    pub(super) fn given_combobox_is_open(&self) {
        assert_eq!(self.view.title.as_deref(), Some("Combobox"));
    }
    pub(super) fn then_the_sidebar_touches_the_main_pane(&self) {
        assert_eq!(self.view.pane, (255., 886.), "{:?}", self.view);
        assert_eq!(self.view.viewport, (255., 886.));
        assert_eq!(self.view.rail, Some((0., 255.)));
    }
    pub(super) fn then_the_rule_is_painted_inside_the_rail(&self) {
        assert_eq!(self.view.rule, Some((254., 1., true, Some(0xe5e5_e5ff))));
    }
    pub(super) fn when_i_switch_to_the_dark_theme(&mut self) {
        self.accepted = Some(self.driver.switch_theme());
        self.view = self.driver.observe();
    }
    pub(super) fn then_the_rule_uses_the_dark_border(&self) {
        assert!(self.view.dark);
        assert_eq!(self.accepted, Some(true));
        assert_eq!(self.view.rule, Some((254., 1., true, Some(0x2626_26ff))));
    }
    pub(super) fn then_the_frame_has_equal_gutters(&self) {
        assert_eq!(self.view.gutters, (16., 16.), "{:?}", self.view);
    }
    pub(super) fn then_the_heading_aligns_with_the_frame(&self) {
        assert_eq!(self.view.frame, (271., 203., 854., 66.));
        assert_eq!(self.view.header.title.0, 271.);
        assert_eq!(self.view.header.description.0, 271.);
        assert_eq!(self.view.header.inset, 16.);
    }
    pub(super) fn when_i_scroll_one_page(&mut self) {
        self.driver.scroll();
        let previous = std::mem::replace(&mut self.view, self.driver.observe());
        self.header = Some(previous.header);
    }
    pub(super) fn then_the_heading_stays_above_the_lower_examples(&self) {
        assert_eq!(self.header.as_ref(), Some(&self.view.header));
        assert_eq!(self.view.badges_top, 226.);
    }
    pub(super) fn when_i_use_the_smallest_wide_window(&mut self) {
        self.driver.resize(Window::SmallestWide);
        self.view = self.driver.observe();
    }
    pub(super) fn when_i_use_a_short_window(&mut self) {
        self.driver.resize(Window::Short);
        self.view = self.driver.observe();
    }
    pub(super) fn when_i_use_a_narrow_window(&mut self) {
        self.driver.resize(Window::Narrow);
        self.view = self.driver.observe();
    }
    pub(super) fn when_i_collapse_the_sidebar(&mut self) {
        self.driver.resize(Window::Collapse);
        self.view = self.driver.observe();
    }
    pub(super) fn then_the_sidebar_is_visible(&self) {
        assert!(self.view.search);
        assert!(self.view.rail.is_some());
    }
    pub(super) fn then_the_sidebar_disappears(&self) {
        assert!(!self.view.search);
        assert!(self.view.rail.is_none());
        assert!(self.view.rule.is_none());
        assert_eq!(self.view.pane.0, 0.);
        assert_eq!(self.view.viewport.0, 0.);
    }
    pub(super) fn when_i_filter_the_sidebar(&mut self) {
        self.driver.filter();
        self.view = self.driver.observe();
    }
    pub(super) fn then_the_filtered_choice_is_selected(&self) {
        assert_eq!(self.view.query.as_deref(), Some("combo"));
        assert_eq!(self.view.selection, Some(true));
        assert_eq!(self.view.title.as_deref(), Some("Combobox"));
    }
    pub(super) fn when_i_tab_to_the_choice(&mut self) {
        self.choice = Some(self.driver.next_choice());
    }
    pub(super) fn then_the_choice_has_visible_focus(&self) {
        let choice = self.choice.as_ref().expect("Focused row");
        let (ink, surface) = if self.view.dark {
            ("#f1f4fb", 0x0a0a_0aff)
        } else {
            ("#17243b", 0xfafa_faff)
        };
        assert!(choice.focused, "{choice:?}");
        assert_eq!(choice.ink.as_deref(), Some(ink), "{choice:?}");
        assert_eq!(choice.surface, Some(surface), "{choice:?}");
        assert_eq!(choice.border, Some(0x4169_e1ff), "{choice:?}");
    }
    pub(super) fn when_i_focus_the_search(&mut self) {
        self.accepted = Some(self.driver.focus_search());
    }
    pub(super) fn when_i_try_to_focus_the_search(&mut self) {
        self.accepted = Some(self.driver.focus_search());
        self.view = self.driver.observe();
    }
    pub(super) fn when_i_try_to_focus_the_selected_row(&mut self) {
        self.accepted = Some(self.driver.focus_choice());
        self.view = self.driver.observe();
    }
    pub(super) fn then_search_accepts_focus(&self) {
        assert_eq!(self.accepted, Some(true));
    }
    pub(super) fn then_focus_is_refused(&self) {
        assert_eq!(self.accepted, Some(false));
    }
    pub(super) fn then_back_has_focus(&self) {
        assert!(self.view.back_focused);
    }
    pub(super) fn when_i_press_enter(&mut self) {
        self.catalog = Some(self.driver.enter());
    }
    pub(super) fn then_the_filtered_catalog_regains_focus(&self) {
        let catalog = self.catalog.as_ref().expect("Returned to catalog");
        assert_eq!(catalog.query.as_deref(), Some("combobox"));
        assert!(catalog.card_focused);
    }
}
