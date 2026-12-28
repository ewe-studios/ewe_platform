use super::protocol::{Action, Driver, Input, Layout, Paint, Reading};
pub(super) struct Steps<D> {
    d: D,
    state: Option<Reading>,
    layout: Option<Layout>,
    paint: Option<Paint>,
    positions: Option<[(f32, f32); 3]>,
}
impl<D: Driver> Steps<D> {
    pub(super) fn new(d: D) -> Self {
        Self {
            d,
            state: None,
            layout: None,
            paint: None,
            positions: None,
        }
    }
    fn read(&mut self) {
        self.state = Some(self.d.read());
    }
    fn result(&self) -> &Reading {
        self.state.as_ref().expect("Read outcome")
    }
    fn layout(&self) -> &Layout {
        self.layout.as_ref().expect("Read positions")
    }
    pub(super) fn given_explorer_has_an_empty_clipboard(&mut self) {
        self.read();
        self.then_the_clipboard_is_untouched();
    }
    pub(super) fn given_the_clipboard_contains_previous_text(&mut self) {
        self.d.seed("previous text");
        self.read();
    }
    pub(super) fn when_i_search(&mut self) {
        self.d.search();
        self.read();
    }
    pub(super) fn when_i_open_clipboard(&mut self) {
        self.d.open_card();
        self.read();
    }
    pub(super) fn given_clipboard_is_open(&mut self) {
        self.when_i_search();
        self.when_i_open_clipboard();
    }
    pub(super) fn when_i_edit(&mut self, text: &str) {
        self.d.edit(text);
        self.read();
    }
    pub(super) fn when_i_append_sample(&mut self) {
        self.d.append_to_preview("sample");
        self.read();
    }
    pub(super) fn when_i_click_copy_value(&mut self) {
        self.d.activate(Action::Default, Input::Pointer);
        self.read();
    }
    pub(super) fn when_i_press_enter_on_copy_value(&mut self) {
        self.d.activate(Action::Default, Input::Enter);
        self.read();
    }
    pub(super) fn when_i_click_the_suffix(&mut self) {
        self.d.activate(Action::Suffix, Input::Pointer);
        self.read();
    }
    pub(super) fn when_i_press_enter_on_the_suffix(&mut self) {
        self.d.activate(Action::Suffix, Input::Enter);
        self.read();
    }
    pub(super) fn when_i_copy_the_preview(&mut self) {
        self.d.activate(Action::PreviewCopy, Input::Enter);
        self.read();
    }
    pub(super) fn when_i_reset_the_preview(&mut self) {
        self.d.activate(Action::PreviewReset, Input::Enter);
        self.read();
    }
    pub(super) fn when_i_wait(&mut self, ms: u64) {
        self.d.advance(ms);
        self.read();
    }
    pub(super) fn when_i_inspect_the_page(&mut self) {
        self.layout = Some(self.d.layout());
    }
    pub(super) fn when_i_inspect_the_field(&mut self) {
        self.paint = Some(self.d.paint());
    }
    pub(super) fn when_i_record_the_positions(&mut self) {
        self.positions = Some(self.d.layout().anchors);
    }
    pub(super) fn when_i_narrow_the_window(&mut self) {
        self.d.narrow();
        self.when_i_inspect_the_page();
    }
    pub(super) fn then_the_clipboard_is_untouched(&self) {
        let r = self.result();
        assert_eq!(r.text, None);
        self.then_no_copy();
    }
    pub(super) fn then_previous_text_remains(&self) {
        assert_eq!(self.result().text.as_deref(), Some("previous text"));
        self.then_no_copy();
    }
    fn then_no_copy(&self) {
        let r = self.result();
        assert_eq!(r.writes, 0);
        assert_eq!(r.requests, 0);
        assert_eq!(r.confirmation, None);
        assert_eq!(r.notices, Vec::<String>::new());
    }
    pub(super) fn then_the_field_contains(&self, text: &str) {
        assert_eq!(self.result().field.as_deref(), Some(text));
    }
    pub(super) fn then_the_confirmation_matches(&self, text: &str, count: usize) {
        let r = self.result();
        let notice = format!("Copied value: {text}");
        assert_eq!(r.writes, count);
        assert_eq!(r.requests, count);
        assert_eq!(r.text.as_deref(), Some(text));
        assert_eq!(r.confirmation.as_ref(), Some(&notice));
        assert_eq!(r.notices, [notice]);
    }
    pub(super) fn then_the_icons_are(&self, first: &str, second: &str) {
        assert_eq!(
            self.result().icons,
            [first, second].map(|name| Some(format!("/explorer-media/{name}.svg")))
        );
    }
    pub(super) fn then_the_preview_contains(&self, text: &str) {
        assert_eq!(self.result().preview.as_deref(), Some(text));
    }
    pub(super) fn then_the_preview_copied(&self, text: &str) {
        let r = self.result();
        assert_eq!(r.text.as_deref(), Some(text));
        assert_eq!(r.writes, 1);
        assert_eq!(r.status, Some(format!("Copied: {text}")));
    }
    pub(super) fn then_reset_leaves_the_clipboard_alone(&self) {
        let r = self.result();
        assert_eq!(r.text.as_deref(), Some("Project brief.pdf"));
        assert_eq!(r.writes, 1);
        assert_eq!(r.status.as_deref(), Some("Ready to copy"));
    }
    pub(super) fn then_there_are_two_copy_actions(&self) {
        let r = self.result();
        assert_eq!(r.controls, ["Copy", "Copy value"]);
        assert!(!r.reset);
    }
    pub(super) fn then_the_description_matches(&self) {
        assert_eq!(
            self.layout().labels[1],
            "Copy text or generated values to the clipboard."
        );
    }
    pub(super) fn then_the_sections_match(&self) {
        let l = &self.layout().labels;
        assert_eq!(l[0], "Clipboard");
        assert_eq!(
            l[2..],
            [
                "Default",
                "Copies a value supplied by the application.",
                "Copy value",
                "With Input",
                "Copies the field's current value."
            ]
        );
    }
    pub(super) fn then_the_order_matches(&self) {
        let mut bottom = 0.;
        for &(top, end) in &self.layout().rows {
            assert!(top >= bottom && end > top, "{:?}", self.layout());
            bottom = end;
        }
    }
    pub(super) fn then_the_field_matches(&self) {
        let paint = self.paint.as_ref().unwrap();
        assert_eq!(paint.white, [1.; 4]);
        assert_eq!(paint.widths, [1.; 4]);
        assert_eq!(paint.corners, [[6.; 4]; 2]);
        let [red, green, blue, alpha] = paint.outline;
        assert_eq!(alpha, 1.);
        for channel in [red, green, blue] {
            assert!((224.0..=231.0).contains(&(channel * 255.).round()));
            assert!((channel - red).abs() <= 1. / 255.);
        }
    }
    pub(super) fn then_the_positions_are_unchanged(&self) {
        assert_eq!(self.positions, Some(self.layout().anchors));
    }
    pub(super) fn then_the_layout_matches(&self) {
        let l = self.layout();
        assert_eq!(
            l.frames,
            [(271., 203., 854., 54.), (271., 344., 854., 66.)],
            "{l:?}"
        );
        assert_eq!(l.frame_gap, 87.);
        assert_eq!(l.field_gap, 34.);
        assert_eq!(l.field_size, (480., 32.));
        assert!(l.insets.iter().all(|x| *x <= 1.), "{l:?}");
        assert_eq!(l.icon_sizes[0], l.icon_sizes[1]);
        let (w, h) = l.icon_sizes[0];
        assert!((w - 12.).abs() <= 1. && (h - 12.).abs() <= 1.);
        assert!(l.centers.iter().all(|&(x, y)| x <= 1. && y <= 1.), "{l:?}");
        assert!(
            l.spacing.iter().all(|&v| v >= 0.) && l.spacing[1] > 0.,
            "{l:?}"
        );
        self.then_the_suffix_fits();
    }
    pub(super) fn then_the_suffix_fits(&self) {
        let l = self.layout();
        assert!(
            l.suffix_gaps.iter().all(|&x| x >= 0.) && l.suffix_gaps[1] > 0.,
            "{l:?}"
        );
        assert!(l.clearance.iter().all(|&x| x >= 0.), "{l:?}");
        assert!((l.suffix_inset - 21.).abs() <= 1., "{l:?}");
        assert!(l.vertical.iter().all(|&v| v <= 1.), "{l:?}");
    }
}

use super::protocol::{Rejected, Rejection};
pub(super) struct RejectedSteps<D> {
    driver: D,
    before: Option<String>,
    after: Option<Rejected>,
}
impl<D: Rejection> RejectedSteps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            before: None,
            driver,
            after: None,
        }
    }
    pub(super) fn given_an_unavailable_action(&mut self) {
        self.before = self.driver.initial();
    }
    pub(super) fn when_i_try_to_copy(&mut self) {
        self.after = Some(self.driver.try_copy());
    }
    pub(super) fn then_the_error_leaves_the_clipboard_empty(&self) {
        let r = self.after.as_ref().unwrap();
        assert!(r.sent && r.error);
        assert_eq!(self.before, None);
        assert_eq!(r.text, None);
        assert_eq!(r.writes, 0);
        assert_eq!(r.requests, 1);
    }
}

impl<D: Driver> Steps<D> {
    pub(super) fn then_the_notification_is_gone(&self) {
        let r = self.result();
        assert_eq!(r.notices, Vec::<String>::new());
        assert_eq!(r.confirmation, None);
        assert_eq!(r.text.as_deref(), Some("masked :false"));
        assert_eq!((r.writes, r.requests), (1, 1));
    }
}
