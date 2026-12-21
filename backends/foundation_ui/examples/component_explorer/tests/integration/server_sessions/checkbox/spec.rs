use super::{dsl::Steps, protocol::Driver};

pub(super) async fn signed_checkbox_keeps_the_three_files_when_size_changes<D: Driver>() {
    let mut steps = Steps::<D>::given_the_signed_gallery_is_open().await;
    steps.when_i_inspect_the_initial_selection();
    steps.then_only_readme_is_selected();
    steps.when_i_select_all_files_twice().await;
    steps.then_all_files_are_checked_once();
    steps.when_i_choose_large().await;
    steps.then_large_keeps_the_files();
}
