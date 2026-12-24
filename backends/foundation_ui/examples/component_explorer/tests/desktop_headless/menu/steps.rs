//! Set up visible examples and save the readings after each action.
use super::protocol::{Action, Driver, Page};
mod checks;
mod details;
pub(super) struct Steps<D> {
    driver: D,
    before: Page,
    now: Page,
}
impl<D: Driver> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            before: Page::default(),
            now: Page::default(),
        }
    }
    fn capture(&mut self, actions: &[Action]) {
        for &action in actions {
            self.driver.perform(action);
        }
        self.before = std::mem::replace(&mut self.now, self.driver.read());
    }
    pub(super) fn given_gallery(&mut self) {
        self.capture(&[]);
    }
    pub(super) fn given_page(&mut self) {
        self.capture(&[Action::Open]);
    }
    pub(super) fn given_edit(&mut self) {
        self.capture(&[Action::Open, Action::Edit]);
    }
    pub(super) fn given_renamed_edit(&mut self) {
        self.capture(&[
            Action::Open,
            Action::Destructive,
            Action::Rename,
            Action::Edit,
        ]);
    }
    pub(super) fn given_links(&mut self) {
        self.capture(&[Action::Open, Action::Edit, Action::Links]);
    }
    pub(super) fn given_destructive(&mut self) {
        self.capture(&[Action::Open, Action::Destructive]);
    }
    pub(super) fn given_context(&mut self) {
        self.capture(&[Action::Open, Action::First]);
    }
    pub(super) fn given_settings(&mut self) {
        self.capture(&[Action::Open, Action::First, Action::Settings]);
    }
    pub(super) fn given_more(&mut self) {
        self.capture(&[Action::Open, Action::First, Action::Settings, Action::More]);
    }
    pub(super) fn given_even_more(&mut self) {
        self.capture(&[
            Action::Open,
            Action::First,
            Action::Settings,
            Action::More,
            Action::Deeper,
        ]);
    }
    pub(super) fn given_deepest(&mut self) {
        self.capture(&[
            Action::Open,
            Action::First,
            Action::Settings,
            Action::More,
            Action::Deeper,
            Action::Deepest,
        ]);
    }
    pub(super) fn given_left(&mut self) {
        self.capture(&[Action::Open, Action::Edit, Action::Toggle]);
    }
    pub(super) fn given_right(&mut self) {
        self.capture(&[
            Action::Open,
            Action::Edit,
            Action::Toggle,
            Action::Edit,
            Action::Toggle,
        ]);
    }
    pub(super) fn given_renamed_destructive(&mut self) {
        self.capture(&[
            Action::Open,
            Action::Destructive,
            Action::Rename,
            Action::Destructive,
        ]);
    }
    pub(super) fn given_long(&mut self) {
        self.capture(&[Action::Open, Action::Long]);
    }
    pub(super) fn given_short(&mut self) {
        self.capture(&[Action::Open, Action::Short]);
    }
    pub(super) fn given_matches(&mut self) {
        self.capture(&[Action::Open, Action::Filter]);
    }
    pub(super) fn given_scrolled(&mut self) {
        self.capture(&[Action::Open, Action::Long, Action::Last]);
    }
    pub(super) fn when_enable(&mut self) {
        self.capture(&[Action::Edit, Action::Toggle, Action::Edit]);
    }
    pub(super) fn when_move(&mut self) {
        self.capture(&[Action::Edit, Action::Toggle, Action::Edit]);
    }
    pub(super) fn when_clear(&mut self) {
        self.capture(&[Action::Edit, Action::Toggle, Action::Edit]);
    }
    pub(super) fn when_cross(&mut self) {
        self.capture(&[Action::Edit, Action::Toggle, Action::First]);
    }
    pub(super) fn when_custom_check(&mut self) {
        self.capture(&[Action::Edit, Action::Checked, Action::Edit]);
    }
    pub(super) fn when_shortcut(&mut self) {
        self.capture(&[Action::ClearShortcut]);
    }
    pub(super) fn when_choose_title(&mut self) {
        self.capture(&[Action::ChooseTitle]);
    }
    pub(super) fn when_inspect_links(&mut self) {
        self.capture(&[Action::InspectLinks]);
    }
    pub(super) fn when_search_all(&mut self) {
        self.capture(&[Action::SearchAll]);
    }
    pub(super) fn when_open(&mut self) {
        self.capture(&[Action::Open]);
    }
    pub(super) fn when_edit(&mut self) {
        self.capture(&[Action::Edit]);
    }
    pub(super) fn when_copy(&mut self) {
        self.capture(&[Action::Copy]);
    }
    pub(super) fn when_cut(&mut self) {
        self.capture(&[Action::Cut]);
    }
    pub(super) fn when_paste(&mut self) {
        self.capture(&[Action::Paste]);
    }
    pub(super) fn when_handle(&mut self) {
        self.capture(&[Action::Handle]);
    }
    pub(super) fn when_custom(&mut self) {
        self.capture(&[Action::Custom]);
    }
    pub(super) fn when_disabled(&mut self) {
        self.capture(&[Action::Disabled]);
    }
    pub(super) fn when_read(&mut self) {
        self.capture(&[Action::Read]);
    }
    pub(super) fn when_first(&mut self) {
        self.capture(&[Action::First]);
    }
    pub(super) fn when_settings(&mut self) {
        self.capture(&[Action::Settings]);
    }
    pub(super) fn when_more(&mut self) {
        self.capture(&[Action::More]);
    }
    pub(super) fn when_deeper(&mut self) {
        self.capture(&[Action::Deeper]);
    }
    pub(super) fn when_deepest(&mut self) {
        self.capture(&[Action::Deepest]);
    }
    pub(super) fn when_leaf(&mut self) {
        self.capture(&[Action::Leaf]);
    }
    pub(super) fn when_second(&mut self) {
        self.capture(&[Action::Second]);
    }
    pub(super) fn when_long(&mut self) {
        self.capture(&[Action::Long]);
    }
    pub(super) fn when_short(&mut self) {
        self.capture(&[Action::Short]);
    }
    pub(super) fn when_third(&mut self) {
        self.capture(&[Action::Third]);
    }
    pub(super) fn when_permanent(&mut self) {
        self.capture(&[Action::Permanent]);
    }
    pub(super) fn when_last(&mut self) {
        self.capture(&[Action::Last]);
    }
    pub(super) fn when_rename(&mut self) {
        self.capture(&[Action::Rename]);
    }
    pub(super) fn when_duplicate(&mut self) {
        self.capture(&[Action::Duplicate]);
    }
}
