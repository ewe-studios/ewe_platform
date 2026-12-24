//! Arrange the requested user state. Each action records the page for the outcome steps.
mod outcomes;
use super::protocol::{Group, OptionName, Page, SplitButtons};
use Group::{Export, Recent, Save};
use OptionName::{Compact, Disabled, Loading, Selected, Shadow};

pub(super) struct Steps<D> {
    driver: D,
    now: Page,
    before: Page,
    resting: Vec<Page>,
    opened: Vec<Page>,
    settings: Vec<Page>,
}
impl<D: SplitButtons> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            now: Page::default(),
            before: Page::default(),
            resting: Vec::new(),
            opened: Vec::new(),
            settings: Vec::new(),
        }
    }
    fn see(&mut self) {
        self.now = self.driver.read();
    }
    fn visit(&mut self) {
        self.driver.open_gallery_entry();
        self.before = self.driver.read();
    }
    fn commands(&mut self, group: Group) {
        self.visit();
        self.driver.open_commands(group);
        self.before = self.driver.read();
    }
    fn toggle(&mut self, option: OptionName) {
        self.driver.open_options();
        self.driver.change(option);
    }
    fn shadow_state(&mut self) {
        self.driver.open_options();
        self.settings.push(self.driver.read());
        self.driver.dismiss();
        self.driver.rest_pointer();
        self.resting.push(self.driver.read());
        self.driver.open_commands(Export);
        self.opened.push(self.driver.read());
        self.driver.dismiss();
    }
    fn saved(&mut self, toggles: usize) {
        self.visit();
        self.driver.choose_primary(Save);
        self.shadow_state();
        for _ in 0..toggles {
            self.toggle(Shadow);
            self.shadow_state();
        }
    }
    pub(super) fn given_gallery(&mut self) {
        self.before = self.driver.read();
    }
    pub(super) fn given_split_buttons(&mut self) {
        self.visit();
    }
    pub(super) fn given_export_commands(&mut self) {
        self.commands(Export);
    }
    pub(super) fn given_save_commands(&mut self) {
        self.commands(Save);
    }
    pub(super) fn given_recent_files(&mut self) {
        self.commands(Recent);
    }
    pub(super) fn given_disabled_buttons(&mut self) {
        self.visit();
        self.toggle(Disabled);
        self.before = self.driver.read();
    }
    pub(super) fn given_save_loading(&mut self) {
        self.visit();
        self.toggle(Loading);
        self.before = self.driver.read();
    }
    pub(super) fn given_saved_document(&mut self) {
        self.saved(0);
    }
    pub(super) fn given_shadow_off(&mut self) {
        self.saved(1);
    }
    pub(super) fn given_shadow_restored(&mut self) {
        self.saved(2);
    }
    pub(super) fn given_button_results(&mut self) {
        self.visit();
        self.driver.search_buttons();
        self.before = self.driver.read();
    }
    pub(super) fn when_open_dropdown_button(&mut self) {
        self.driver.open_gallery_entry();
        self.see();
    }
    pub(super) fn when_read_page(&mut self) {
        self.see();
    }
    pub(super) fn when_export(&mut self) {
        self.driver.choose_primary(Export);
        self.see();
    }
    pub(super) fn when_save(&mut self) {
        self.driver.choose_primary(Save);
        self.see();
    }
    pub(super) fn when_open_latest(&mut self) {
        self.driver.choose_primary(Recent);
        self.see();
    }
    pub(super) fn when_export_rows(&mut self) {
        self.driver.choose_item(Export, 0);
        self.see();
    }
    pub(super) fn when_download_report(&mut self) {
        self.driver.choose_item(Export, 1);
        self.see();
    }
    pub(super) fn when_save_as_file(&mut self) {
        self.driver.choose_item(Save, 0);
        self.see();
    }
    pub(super) fn when_save_template(&mut self) {
        self.driver.choose_item(Save, 1);
        self.see();
    }
    pub(super) fn when_open_report(&mut self) {
        self.driver.choose_item(Recent, 0);
        self.see();
    }
    pub(super) fn when_open_watchlist(&mut self) {
        self.driver.choose_item(Recent, 1);
        self.see();
    }
    pub(super) fn when_export_arrow(&mut self) {
        self.driver.open_commands(Export);
        self.see();
    }
    pub(super) fn when_save_arrow(&mut self) {
        self.driver.open_commands(Save);
        self.see();
    }
    pub(super) fn when_hover_save(&mut self) {
        self.driver.hover_save();
        self.see();
    }
    pub(super) fn when_loading(&mut self) {
        self.toggle(Loading);
        self.see();
    }
    pub(super) fn when_options(&mut self) {
        self.driver.open_options();
        self.see();
    }
    pub(super) fn when_turn_shadow_off(&mut self) {
        self.toggle(Shadow);
        self.shadow_state();
        self.see();
    }
    pub(super) fn when_large(&mut self) {
        self.driver.open_sizes();
        self.settings.push(self.driver.read());
        self.driver.choose_large();
        self.see();
    }
    pub(super) fn when_selected(&mut self) {
        self.toggle(Selected);
        self.see();
    }
    pub(super) fn when_compact(&mut self) {
        self.toggle(Compact);
        self.see();
    }
    pub(super) fn when_try_disabled_controls(&mut self) {
        for group in [Save, Recent, Export] {
            self.driver.open_commands(group);
            self.opened.push(self.driver.read());
            self.driver.choose_primary(group);
            self.resting.push(self.driver.read());
        }
        self.see();
    }
    pub(super) fn when_cancel(&mut self) {
        self.driver.dismiss();
        self.see();
    }
    pub(super) fn when_focus_arrow(&mut self) {
        self.driver.tab_to_arrow();
        self.see();
    }
    pub(super) fn when_choose_matching_entry(&mut self) {
        self.driver.choose_matching_entry();
        self.see();
    }

    pub(super) fn when_enter_export(&mut self) {
        self.driver.enter_export();
        self.see();
    }
    pub(super) fn when_enter_report(&mut self) {
        self.driver.enter_report();
        self.see();
    }
    pub(super) fn when_hover_each_half(&mut self) {
        self.driver.hover_latest();
        self.resting.push(self.driver.read());
        self.driver.hover_recent_arrow();
        self.resting.push(self.driver.read());
        self.driver.open_commands(Recent);
        self.driver.rest_pointer();
        self.see();
    }
    pub(super) fn given_selected_export_menu(&mut self) {
        self.visit();
        self.toggle(Selected);
        self.driver.open_commands(Export);
        self.before = self.driver.read();
    }
}
