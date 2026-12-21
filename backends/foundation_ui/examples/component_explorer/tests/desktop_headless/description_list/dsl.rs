//! Keep independent expected readings in the scenario steps.
mod layout;
use super::protocol::{Choice, Navigation, Panel, Setting, Size, SizeChange, Summary};
use layout::{choices, REPOSITORY};

pub(super) struct Steps<P> {
    panel: P,
    visible: Option<Summary>,
    options: Option<[Choice; 2]>,
    open_after_toggle: Option<bool>,
    sizes: Option<(Size, SizeChange)>,
    file: Option<[Option<f32>; 3]>,
    navigation: Option<Navigation>,
    links: Option<Vec<String>>,
    scroll: Option<super::protocol::ScrollEvidence>,
}
impl<P: Panel> Steps<P> {
    pub(super) fn new(panel: Result<P, String>) -> Self {
        Self {
            panel: panel.expect("Mount DescriptionList gallery"),
            visible: None,
            options: None,
            open_after_toggle: None,
            sizes: None,
            file: None,
            navigation: None,
            links: None,
            scroll: None,
        }
    }
    pub(super) fn when_i_scroll_in_a_short_window(&mut self) {
        self.scroll = Some(
            self.panel
                .scroll_detail(1141., 420.)
                .expect("Scroll the summary"),
        );
    }
    pub(super) fn then_the_status_stays_below_the_scrolling_body(&self) {
        let evidence = self.scroll.as_ref().expect("Scroll the detail first");
        assert!(evidence.sample_shift < 0., "{evidence:?}");
        assert!(evidence.status_shift.abs() < 1., "{evidence:?}");
        assert!(
            evidence.below_viewport >= -1.
                && evidence.lower_margin >= 0.
                && evidence.status_height > 0.,
            "{evidence:?}"
        );
        assert_eq!(evidence.text.as_deref(), Some("DescriptionList"));
    }
    pub(super) fn given_i_find_the_component(&mut self) {
        self.panel
            .find_components("descriptionlist")
            .expect("Find DescriptionList in Components");
    }
    pub(super) fn when_i_read_the_file_preview(&mut self) {
        self.file = Some(self.panel.file_positions());
    }
    pub(super) fn when_i_open_the_card(&mut self) {
        self.panel.open_card().expect("Open DescriptionList");
        self.record();
    }
    pub(super) fn given_i_open_the_summary(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
    }
    fn record(&mut self) {
        self.visible = Some(self.panel.read_summary().expect("Read the visible summary"));
    }
    fn summary(&self) -> &Summary {
        assert_ne!(
            self.open_after_toggle,
            Some(true),
            "The options menu remains open"
        );
        self.visible.as_ref().expect("Open the summary")
    }
    pub(super) fn then_the_summary_is_horizontal_and_bordered(&self) {
        self.summary().summary(false, true, Size::Medium);
    }
    pub(super) fn then_i_see_the_heading_and_description(&self) {
        self.summary().heading();
    }
    pub(super) fn then_the_description_has_three_paragraphs(&self) {
        self.summary().paragraphs();
    }
    pub(super) fn then_the_separator_and_spans_match_the_reference(&self) {
        self.summary().grid(true, Size::Medium);
    }
    pub(super) fn then_the_light_layout_matches_the_reference(&self) {
        self.summary().reference_positions();
    }
    pub(super) fn when_i_read_the_options(&mut self) {
        self.options = Some(self.panel.options().expect("Open Options"));
    }
    pub(super) fn then_i_see_the_options(&self, vertical: bool, bordered: bool) {
        let menu = self.options.as_ref().expect("Read the menu");
        choices(menu, [("Vertical", vertical), ("Bordered", bordered)]);
    }
    pub(super) fn when_i_toggle_vertical(&mut self) {
        let still_open = self
            .panel
            .toggle(Setting::Vertical)
            .expect("Toggle Vertical");
        self.open_after_toggle = Some(still_open);
        self.record();
    }
    pub(super) fn when_i_toggle_bordered(&mut self) {
        let still_open = self
            .panel
            .toggle(Setting::Bordered)
            .expect("Toggle Bordered");
        self.open_after_toggle = Some(still_open);
        self.record();
    }
    pub(super) fn then_all_pairs_are_stacked(&self, bordered: bool) {
        self.summary().summary(true, bordered, Size::Medium);
    }
    pub(super) fn then_horizontal_pairs_have_no_borders(&self) {
        self.summary().summary(false, false, Size::Medium);
    }
    pub(super) fn given_i_stack_the_pairs(&mut self) {
        self.given_i_open_the_summary();
        self.when_i_toggle_vertical();
        self.then_all_pairs_are_stacked(true);
    }
    pub(super) fn when_i_select_size(&mut self, from: Size, to: Size) {
        let change = self.panel.change_size(to).expect("Select Size");
        self.sizes = Some((from, change));
        self.record();
    }
    pub(super) fn then_the_size_preserves_all_pairs(&self, size: Size) {
        let (from, change) = self.sizes.as_ref().expect("Select the size");
        for (rows, active) in [(&change.before, *from), (&change.after, size)] {
            choices(
                rows,
                [
                    ("XSmall", active == Size::XSmall),
                    ("Small", active == Size::Small),
                    ("Medium", active == Size::Medium),
                    ("Large", active == Size::Large),
                ],
            );
        }
        assert!(!change.menu_visible, "Size remains open after Escape");

        self.summary().summary(false, true, size);
    }
    pub(super) fn when_i_follow_the_repository(&mut self) {
        self.links = Some(
            self.panel
                .activate_repository()
                .expect("Activate the repository address"),
        );
    }
    pub(super) fn then_the_repository_opens_once(&self) {
        let ink = &self.summary().repository_underlines;
        assert!(!ink.is_empty(), "Underline the repository address");
        for color in ink {
            for (&channel, expected) in color.iter().zip([23., 23., 23., 255.]) {
                assert!(
                    (channel - expected).abs() <= 1.,
                    "Repository underline {color:?}"
                );
            }
        }
        assert_eq!(
            self.links.as_ref().expect("Activate the address"),
            &[REPOSITORY]
        );
    }
    pub(super) fn given_i_search_the_sidebar_for_list(&mut self) {
        self.given_i_open_the_summary();
        self.panel
            .search_sidebar("list")
            .expect("Search the detail sidebar");
    }
    pub(super) fn when_i_choose_description_list(&mut self) {
        self.navigation = Some(
            self.panel
                .choose_summary()
                .expect("Choose DescriptionList in the sidebar"),
        );
        self.record();
    }
    pub(super) fn then_the_sidebar_and_detail_agree(&self) {
        let result = self.navigation.as_ref().expect("Choose the sidebar result");
        assert_eq!(result.results, ["DescriptionList", "List", "VirtualList"]);
        assert_eq!(result.retained_query.as_deref(), Some("list"));
        assert_eq!(result.selected.as_deref(), Some("DescriptionList"));
        assert_eq!(result.title.as_deref(), Some("DescriptionList"));
        assert_eq!(result.status.as_deref(), Some("DescriptionList"));
        assert!(result.body_visible);
    }
}

impl<P: Panel> Steps<P> {
    pub(super) fn when_i_stack_and_border_the_file(&mut self) {
        use super::protocol::FileAction;
        self.panel
            .change_file(FileAction::Stack)
            .expect("Stack the file labels");
        self.panel
            .change_file(FileAction::Border)
            .expect("Add the file border");
        self.file = Some(self.panel.file_positions());
    }
    pub(super) fn when_i_reset_the_file_preview(&mut self) {
        self.panel
            .change_file(super::protocol::FileAction::Reset)
            .expect("Reset the file preview");
        self.file = Some(self.panel.file_positions());
    }
    pub(super) fn then_the_file_keeps_its_order(&self) {
        let [owner, separator, size] = self
            .file
            .expect("Read file entries")
            .map(|area| area.expect("Read the visible file entry"));
        assert!(
            owner < separator && separator < size,
            "File entries {owner:?} {separator:?} {size:?}"
        );
    }
}
