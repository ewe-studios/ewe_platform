//! Verify a signed file selection across a menu replacement.
mod dsl;
mod infra;
mod protocol;
mod spec;

use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_checkbox_keeps_the_three_files_when_size_changes() {
    spec::signed_checkbox_keeps_the_three_files_when_size_changes::<infra::drivers::Gallery>()
        .await;
}
