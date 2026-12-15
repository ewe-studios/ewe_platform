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
    }
    #[scenario]
    #[valtron::test]
    pub async fn filled_and_outline_examples_include_the_custom_label(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags
            .when_i_compare_the_filled_and_outline_examples()
            .await;
        self.tags
            .then_both_lists_end_with_custom_after_the_six_status_labels();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rounded_and_square_tags_keep_the_same_status_labels(&mut self) {
        self.tags.given_i_am_in_the_component_catalog().await;
        self.tags
            .when_i_compare_the_rounded_and_square_examples()
            .await;
        self.tags.then_both_shapes_show_the_six_status_labels();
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
        self.tags
            .then_both_danger_tags_grow_without_changing_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn small_tags_keep_the_danger_label(&mut self) {
        self.tags.given_the_tags_start_at_medium().await;
        self.tags.when_i_choose_small_tags().await;
        self.tags
            .then_both_danger_tags_shrink_without_changing_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn extra_small_tags_keep_the_danger_label(&mut self) {
        self.tags.given_the_tags_start_at_medium().await;
        self.tags.when_i_choose_extra_small_tags().await;
        self.tags
            .then_both_danger_tags_shrink_without_changing_their_text();
    }

    #[scenario]
    #[valtron::test]
    pub async fn medium_restores_the_original_tag_size(&mut self) {
        self.tags.given_i_have_enlarged_the_tags().await;
        self.tags.when_i_choose_medium_tags().await;
        self.tags
            .then_both_danger_tags_return_to_their_original_size();
    }
}

pub(super) use tag_cases;
