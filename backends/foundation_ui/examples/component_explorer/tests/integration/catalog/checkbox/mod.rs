//! Confirm that the preview, project selection and settings state stay independent.
mod dsl;
mod infra;
mod protocol;
mod spec;

use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn checkbox_group_keeps_selection_across_its_related_story() {
    spec::checkbox_group_keeps_selection_across_its_related_story::<infra::drivers::Catalog>()
        .await;
}
