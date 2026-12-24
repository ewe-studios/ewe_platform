use super::protocol::{Driver, Preview, Selection};

pub(super) struct Steps<D> {
    driver: D,
    preview: Preview,
    selection: Option<Selection>,
    repeated: Vec<Selection>,
    settings: Option<String>,
}
impl<D: Driver> Steps<D> {
    pub(super) async fn given_the_catalog() -> Self {
        let driver = D::open().await;
        Self {
            preview: driver.preview(),
            driver,
            selection: None,
            repeated: Vec::new(),
            settings: None,
        }
    }
    pub(super) async fn when_i_choose_notes(&mut self) {
        self.driver.choose_notes().await;
        self.preview = self.driver.preview();
    }
    pub(super) fn then_notes_are_mixed(&self) {
        assert!(self.preview.mixed);
        assert!(!self.preview.switch);
        assert_eq!(self.preview.count, "Selected 1 of 2");
    }
    pub(super) async fn when_i_add_cargo(&mut self) {
        self.selection = Some(self.driver.add_cargo().await);
    }
    pub(super) fn then_two_project_files_are_checked(&self) {
        let s = self.selection.as_ref().unwrap();
        assert_eq!(s.files, [true, true, false]);
        assert!(s.mixed && !s.checked);
    }
    pub(super) async fn when_i_visit_settings_and_return(&mut self) {
        let (settings, files) = self.driver.visit_settings().await;
        self.selection = Some(files);
        self.settings = Some(settings);
    }
    pub(super) fn then_settings_and_the_selection_are_preserved(&self) {
        assert_eq!(self.settings.as_deref(), Some("Accepted changes: 0"));
        self.then_two_project_files_are_checked();
    }
    pub(super) async fn when_i_repeat_select_all(&mut self) {
        for _ in 0..2 {
            self.repeated.push(self.driver.select_group().await);
        }
    }
    pub(super) fn then_one_change_selects_all_three(&self) {
        for s in &self.repeated {
            assert_eq!(s.files, [true; 3]);
            assert_eq!(s.id, self.selection.as_ref().unwrap().id);
            assert!(s.checked && !s.mixed);
        }
    }
    pub(super) async fn when_i_return_to_the_preview(&mut self) {
        self.preview = self.driver.back().await;
    }
    pub(super) fn then_the_preview_is_independent(&self) {
        self.then_notes_are_mixed();
        assert_eq!(self.preview.activations, "Checkbox activations: 3");
        assert_eq!(self.preview.locked, (false, true, false));
    }
    pub(super) async fn when_i_select_the_preview_group(&mut self) {
        self.preview = self.driver.choose_group().await;
    }
    pub(super) fn then_both_preview_files_are_checked(&self) {
        assert_eq!(self.preview.count, "Selected 2 of 2");
        assert_eq!(self.preview.activations, "Checkbox activations: 4");
    }
    pub(super) async fn when_i_reset_the_preview(&mut self) {
        self.preview = self.driver.reset().await;
    }
    pub(super) fn then_the_counts_clear(&self) {
        assert_eq!(self.preview.count, "Selected 0 of 2");
        assert_eq!(self.preview.activations, "Checkbox activations: 0");
    }
}
