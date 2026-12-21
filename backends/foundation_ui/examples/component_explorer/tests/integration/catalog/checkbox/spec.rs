use super::{dsl::Steps, protocol::Driver};

pub(super) async fn checkbox_group_keeps_selection_across_its_related_story<D: Driver>() {
    let mut steps = Steps::<D>::given_the_catalog().await;
    steps.when_i_choose_notes().await;
    steps.then_notes_are_mixed();
    steps.when_i_add_cargo().await;
    steps.then_two_project_files_are_checked();
    steps.when_i_visit_settings_and_return().await;
    steps.then_settings_and_the_selection_are_preserved();
    steps.when_i_repeat_select_all().await;
    steps.then_one_change_selects_all_three();
    steps.when_i_return_to_the_preview().await;
    steps.then_the_preview_is_independent();
    steps.when_i_select_the_preview_group().await;
    steps.then_both_preview_files_are_checked();
    steps.when_i_reset_the_preview().await;
    steps.then_the_counts_clear();
}
