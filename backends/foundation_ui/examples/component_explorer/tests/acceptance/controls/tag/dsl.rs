//! Compare both labels from the same visit to the examples.

use super::protocol::{LabelLists, TagExamples, TagReader, TagSize, TagWidths};

pub(super) struct TagDsl<'a, D> {
    reader: &'a mut D,
    lists: Option<LabelLists>,
    colors: Option<Vec<String>>,
    original: Option<TagWidths>,
    resized: Option<(TagSize, TagWidths)>,
    examples: Option<TagExamples>,
}

const STATUS: [&str; 6] = ["Tag", "Secondary", "Danger", "Success", "Warning", "Info"];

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

    pub(super) fn then_the_outline_tag_reads(&self, expected: &str) {
        assert!(
            self.examples().separate_rows,
            "The two tags appear in separate rows"
        );

        assert_eq!(self.examples().outline, expected, "Outline tag");
    }
    pub(super) async fn when_i_compare_the_filled_and_outline_examples(&mut self) {
        self.lists = Some(self.reader.open_styles().await);
    }

    pub(super) fn then_both_lists_end_with_custom_after_the_six_status_labels(&self) {
        let mut expected = STATUS.to_vec();
        expected.push("Custom");
        let LabelLists {
            first: filled,
            second: outline,
        } = self.lists.as_ref().expect("Compare the two lists");
        assert_eq!(filled, &expected, "Filled labels");
        assert_eq!(outline, &expected, "Outline labels");
    }

    pub(super) async fn when_i_compare_the_rounded_and_square_examples(&mut self) {
        self.lists = Some(self.reader.open_shapes().await);
    }

    pub(super) fn then_both_shapes_show_the_six_status_labels(&self) {
        let LabelLists {
            first: rounded,
            second: square,
        } = self.lists.as_ref().expect("Compare the two shapes");
        assert_eq!(rounded.as_slice(), STATUS, "Rounded labels");
        assert_eq!(square.as_slice(), STATUS, "Square labels");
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
        self.original = Some(initial);
    }

    pub(super) async fn given_i_have_enlarged_the_tags(&mut self) {
        self.given_the_tags_start_at_medium().await;
        let enlarged = self.reader.resize(TagSize::Large).await;
        assert_eq!(enlarged.size, "Size: Large");
        assert!(enlarged.filled > self.original.as_ref().expect("Measure Medium").filled);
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
        self.resized = Some((size, self.reader.resize(size).await));
    }

    fn measurements(&self) -> (&TagWidths, &TagWidths) {
        let before = self.original.as_ref().expect("Measure the original tags");
        let (chosen, after) = self.resized.as_ref().expect("Change the tag size");
        let expected = match chosen {
            TagSize::ExtraSmall => "Size: XSmall",
            TagSize::Small => "Size: Small",
            TagSize::Medium => "Size: Medium",
            TagSize::Large => "Size: Large",
        };
        assert_eq!(after.size, expected);
        assert_eq!(after.labels, ["Danger", "Danger"]);
        (before, after)
    }

    pub(super) fn then_both_danger_tags_grow_without_changing_their_text(&self) {
        let (before, after) = self.measurements();
        assert!(after.filled > before.filled && after.outline > before.outline);
    }

    pub(super) fn then_both_danger_tags_shrink_without_changing_their_text(&self) {
        let (before, after) = self.measurements();
        assert!(after.filled < before.filled && after.outline < before.outline);
    }

    pub(super) fn then_both_danger_tags_return_to_their_original_size(&self) {
        let (before, after) = self.measurements();
        assert_eq!(after, before);
    }
}
