//! Save observations at each user action. Compare them only in outcome steps.
use super::protocol::{Commands, Palette, Reading};
mod expectations;
mod quotes;

pub(super) struct Steps<D> {
    driver: D,
    before: Reading,
    now: Reading,
}
impl<D: Commands> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            before: Reading::default(),
            now: Reading::default(),
        }
    }
    fn remember(&mut self) {
        self.before = std::mem::replace(&mut self.now, self.driver.read());
    }
    fn arrange(&mut self, palette: Palette) {
        self.driver.open_command();
        self.driver.visit(palette);
        self.remember();
    }
    fn calendar(&mut self) {
        self.arrange(Palette::Inline);
        self.driver.confirm();
        self.remember();
    }
    pub(super) fn given_gallery(&mut self) {
        self.driver.find_command();
    }
    pub(super) fn given_detail(&mut self) {
        self.driver.open_command();
        self.remember();
    }
    pub(super) fn given_inline(&mut self) {
        self.arrange(Palette::Inline);
    }
    pub(super) fn given_smile_matches(&mut self) {
        self.arrange(Palette::Inline);
        self.driver.search("smile");
        self.remember();
    }
    pub(super) fn given_menu(&mut self) {
        self.arrange(Palette::Dialog);
    }
    pub(super) fn given_previous_confirmation(&mut self) {
        self.calendar();
    }
    pub(super) fn given_quick(&mut self) {
        self.arrange(Palette::Quick);
    }
    fn quick_after_calendar(&mut self) {
        self.calendar();
        self.driver.visit(Palette::Quick);
        self.remember();
    }
    pub(super) fn given_quick_with_confirmation(&mut self) {
        self.quick_after_calendar();
    }
    pub(super) fn given_duplicate_selected(&mut self) {
        self.quick_after_calendar();
        self.driver.next();
        self.remember();
    }
    pub(super) fn given_scrollable(&mut self) {
        self.arrange(Palette::Scrollable);
    }
    pub(super) fn given_custom_rows(&mut self) {
        self.arrange(Palette::Variable);
    }
    pub(super) fn when_reopening_in_dark(&mut self) {
        self.driver.dismiss();
        self.driver.switch_theme();
        self.driver.visit(Palette::Stock);
        self.remember();
    }
    pub(super) fn given_stocks(&mut self) {
        self.arrange(Palette::Stock);
    }
    pub(super) fn given_stock_trigger(&mut self) {
        self.driver.open_command();
        self.driver.focus_stocks();
        self.remember();
    }
    fn chosen_stock(&mut self, query: &str) {
        self.arrange(Palette::Stock);
        self.driver.search(query);
        self.driver.wait_for_quotes();
        self.remember();
    }
    pub(super) fn given_empty_stocks(&mut self) {
        self.chosen_stock("zzz");
    }
    pub(super) fn given_tesla_selected(&mut self) {
        self.chosen_stock("tesla");
    }
    pub(super) fn given_disabled_match(&mut self) {
        self.calendar();
        self.driver.visit(Palette::Dialog);
        self.driver.search("calc");
        self.remember();
    }
    pub(super) fn when_open_command(&mut self) {
        self.driver.open_command();
        self.remember();
    }
    pub(super) fn when_read_palette(&mut self) {
        self.remember();
    }
    pub(super) fn when_search(&mut self, text: &str) {
        self.driver.search(text);
        self.remember();
    }
    pub(super) fn when_confirm(&mut self) {
        self.driver.confirm();
        self.remember();
    }
    pub(super) fn when_open_menu(&mut self) {
        self.driver.visit(Palette::Dialog);
        self.remember();
    }
    pub(super) fn when_dismiss_menu(&mut self) {
        self.driver.visit(Palette::Dialog);
        self.driver.dismiss();
        self.remember();
    }
    pub(super) fn when_down(&mut self) {
        self.driver.next();
        self.remember();
    }
    pub(super) fn when_move_to_end(&mut self) {
        for _ in 0..12 {
            self.driver.next();
        }
        self.remember();
    }
    pub(super) fn when_lookup(&mut self, text: &str) {
        self.driver.search(text);
        self.driver.wait_for_quotes();
        self.remember();
    }
    pub(super) fn when_open_stocks(&mut self) {
        self.driver.visit(Palette::Stock);
        self.remember();
    }
    pub(super) fn when_start_lookup(&mut self) {
        self.driver.search("Moutai");
        self.driver.wait_before_quotes();
        self.remember();
    }
    pub(super) fn when_clear_query(&mut self) {
        self.driver.clear_query();
        self.remember();
    }
    pub(super) fn when_let_time_pass(&mut self) {
        self.driver.wait_for_quotes();
        self.remember();
    }
    pub(super) fn when_dismiss(&mut self) {
        self.driver.dismiss();
        self.remember();
    }
}
impl<D: Commands> Steps<D> {
    pub(super) fn given_dialog_after_calendar(&mut self) {
        self.calendar();
        self.driver.visit(Palette::Dialog);
        self.remember();
    }
    pub(super) fn given_stocks_after_calendar(&mut self) {
        self.calendar();
        self.driver.visit(Palette::Stock);
        self.remember();
    }
    pub(super) fn when_shortcut(&mut self, action: super::protocol::Shortcut) {
        self.driver.shortcut(action);
        self.remember();
    }
    pub(super) fn when_backspace(&mut self) {
        self.driver.backspace();
        self.remember();
    }
    pub(super) fn when_focus_moves_to_a_result(&mut self) {
        self.driver.focus_next_control();
        self.remember();
    }
    pub(super) fn when_delay_ends(&mut self) {
        self.driver.finish_delay();
        self.remember();
    }
}
