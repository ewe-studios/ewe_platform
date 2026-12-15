//! Compare both labels from the same visit to the examples.

use super::protocol::{LabelLists, TagExamples, TagReader, TagSize, TagWidths};

pub(super) struct TagDsl<'a, D> {
    reader: &'a mut D,
    lists: Option<LabelLists>,
    colors: Option<Vec<String>>,
    original: Option<TagWidths>,
    resized: Option<TagWidths>,
    examples: Option<TagExamples>,
}

const STATUS: [&str; 6] = ["Tag", "Secondary", "Danger", "Success", "Warning", "Info"];
const STATUS_WITH_CUSTOM: [&str; 7] = [
    "Tag",
    "Secondary",
    "Danger",
    "Success",
    "Warning",
    "Info",
    "Custom",
];

impl<'a, D: TagReader> TagDsl<'a, D> {
    pub(super) fn new(reader: &'a mut D) -> Self {
        Self {
            reader,
            lists: None,
            colors: None,
            original: None,
            resized: None,
            examples: None,
        }
    }

    pub(super) async fn given_i_am_in_the_component_catalog(&mut self) {
        assert_eq!(self.reader.catalog_section().await, "Components");
    }

    pub(super) async fn when_i_open_the_tag_examples(&mut self) {
        self.examples = Some(self.reader.open_tags().await);
    }

    fn examples(&self) -> &TagExamples {
        self.examples.as_ref().expect("Open the tag examples first")
    }

    pub(super) fn then_the_filled_tag_reads(&self, expected: &str) {
        assert_eq!(self.examples().filled, expected, "Filled tag");
    }

    pub(super) fn then_the_tags_appear_in_separate_rows(&self) {
        assert!(
            self.examples().separate_rows,
            "The two tags appear in separate rows"
        );
    }

    pub(super) fn then_the_outline_tag_reads(&self, expected: &str) {
        assert_eq!(self.examples().outline, expected, "Outline tag");
    }
    pub(super) async fn when_i_compare_the_filled_and_outline_examples(&mut self) {
        self.lists = Some(self.reader.open_styles().await);
    }

    fn lists(&self) -> &LabelLists {
        self.lists.as_ref().expect("Read both rows of tag labels")
    }

    pub(super) fn then_the_filled_labels_end_with_custom(&self) {
        assert_eq!(self.lists().first, STATUS_WITH_CUSTOM, "Filled labels");
    }

    pub(super) fn then_the_outline_labels_end_with_custom(&self) {
        assert_eq!(self.lists().second, STATUS_WITH_CUSTOM, "Outline labels");
    }

    pub(super) async fn when_i_read_the_rounded_and_square_labels(&mut self) {
        self.lists = Some(self.reader.open_shapes().await);
    }

    pub(super) fn then_the_rounded_row_shows_the_six_status_labels(&self) {
        assert_eq!(self.lists().first, STATUS, "Rounded labels");
    }

    pub(super) fn then_the_square_row_shows_the_six_status_labels(&self) {
        assert_eq!(self.lists().second, STATUS, "Square labels");
    }

    pub(super) async fn when_i_read_the_color_examples(&mut self) {
        self.colors = Some(self.reader.open_colors().await);
    }

    pub(super) fn then_i_see_the_eighteen_color_names_in_order(&self) {
        assert_eq!(
            self.colors.as_deref().expect("Read the color examples"),
            [
                "Neutral", "Red", "Orange", "Amber", "Yellow", "Lime", "Green", "Emerald", "Teal",
                "Cyan", "Sky", "Blue", "Indigo", "Violet", "Purple", "Fuchsia", "Pink", "Rose"
            ]
        );
    }

    pub(super) async fn given_the_tags_start_at_medium(&mut self) {
        let initial = self.reader.open_and_measure().await;
        assert_eq!(initial.size, "Size: Medium");
        assert_eq!(initial.labels, ["Danger", "Danger"]);
        self.original = Some(initial);
    }

    pub(super) async fn given_i_have_enlarged_the_tags(&mut self) {
        self.given_the_tags_start_at_medium().await;
        self.resize(TagSize::Large).await;
        self.then_the_selected_size_reads("Size: Large");
        self.then_both_danger_tags_keep_their_text();
        self.then_both_danger_tags_grow();
    }

    pub(super) async fn when_i_choose_large_tags(&mut self) {
        self.resize(TagSize::Large).await;
    }

    pub(super) async fn when_i_choose_medium_tags(&mut self) {
        self.resize(TagSize::Medium).await;
    }

    pub(super) async fn when_i_choose_small_tags(&mut self) {
        self.resize(TagSize::Small).await;
    }

    pub(super) async fn when_i_choose_extra_small_tags(&mut self) {
        self.resize(TagSize::ExtraSmall).await;
    }

    async fn resize(&mut self, size: TagSize) {
        let previous = self
            .resized
            .as_ref()
            .or(self.original.as_ref())
            .expect("Read the size before changing it");
        self.resized = Some(self.reader.resize(size, &previous.size).await);
    }

    fn original(&self) -> &TagWidths {
        self.original.as_ref().expect("Measure the original tags")
    }

    fn resized(&self) -> &TagWidths {
        self.resized.as_ref().expect("Change the tag size")
    }

    pub(super) fn then_the_selected_size_reads(&self, expected: &str) {
        assert_eq!(self.resized().size, expected);
    }

    pub(super) fn then_both_danger_tags_keep_their_text(&self) {
        assert_eq!(self.resized().labels, self.original().labels);
    }

    pub(super) fn then_both_danger_tags_grow(&self) {
        let before = self.original();
        let after = self.resized();
        assert!(after.filled > before.filled, "Filled tag width");
        assert!(after.outline > before.outline, "Outline tag width");
    }

    pub(super) fn then_both_danger_tags_shrink(&self) {
        let before = self.original();
        let after = self.resized();
        assert!(after.filled < before.filled, "Filled tag width");
        assert!(after.outline < before.outline, "Outline tag width");
    }

    pub(super) fn then_both_danger_tags_return_to_their_original_widths(&self) {
        let before = self.original();
        let after = self.resized();
        assert_eq!(after.filled, before.filled, "Filled tag width");
        assert_eq!(after.outline, before.outline, "Outline tag width");
    }
}
