//! Readers can identify danger in either tag style.

use super::{dsl::TagDsl, protocol::TagReader};
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) struct TagSpec<'a, F: AsyncFixture> {
    tags: TagDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = tag_cases, async_fixture)]
impl<'a, F> TagSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: TagReader,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            tags: TagDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn danger_reads_the_same_on_filled_and_outline_tags(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags.when_i_open_the_tag_examples().await;
        self.tags.then_the_filled_tag_reads("Danger");
        self.tags.then_the_outline_tag_reads("Danger");
        self.tags.then_the_tags_appear_in_separate_rows();
    }
    #[scenario]
    #[valtron::test]
    pub async fn filled_and_outline_examples_include_the_custom_label(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags
            .when_i_compare_the_filled_and_outline_examples()
            .await;
        self.tags.then_the_filled_labels_end_with_custom();
        self.tags.then_the_outline_labels_end_with_custom();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rounded_and_square_tags_keep_the_same_status_labels(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags.when_i_read_the_rounded_and_square_labels().await;
        self.tags.then_the_rounded_row_shows_the_six_status_labels();
        self.tags.then_the_square_row_shows_the_six_status_labels();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_color_examples_name_each_color_except_gray(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags.when_i_read_the_color_examples().await;
        self.tags.then_i_see_the_eighteen_color_names_in_order();
    }

    #[scenario]
    #[valtron::test]
    pub async fn large_tags_keep_the_danger_label(&mut self) {
        self.tags.given_the_tags_start_at_medium().await;
        self.tags.when_i_choose_large_tags().await;
        self.tags.then_the_selected_size_reads("Size: Large");
        self.tags.then_both_danger_tags_grow();
        self.tags.then_both_danger_tags_keep_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn small_tags_keep_the_danger_label(&mut self) {
        self.tags.given_the_tags_start_at_medium().await;
        self.tags.when_i_choose_small_tags().await;
        self.tags.then_the_selected_size_reads("Size: Small");
        self.tags.then_both_danger_tags_shrink();
        self.tags.then_both_danger_tags_keep_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn extra_small_tags_keep_the_danger_label(&mut self) {
        self.tags.given_the_tags_start_at_medium().await;
        self.tags.when_i_choose_extra_small_tags().await;
        self.tags.then_the_selected_size_reads("Size: XSmall");
        self.tags.then_both_danger_tags_shrink();
        self.tags.then_both_danger_tags_keep_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn medium_restores_the_original_tag_size(&mut self) {
        self.tags.given_i_have_enlarged_the_tags().await;
        self.tags.when_i_choose_medium_tags().await;
        self.tags.then_the_selected_size_reads("Size: Medium");
        self.tags
            .then_both_danger_tags_return_to_their_original_widths();
        self.tags.then_both_danger_tags_keep_their_text();
    }
}

pub(super) use tag_cases as cases;
