use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use crate::{
    collection_workflow::{
        dsl::Collection,
        protocol::{CollectionPanel, Control, Input},
    },
    simulated_collection_viewports::{wheel_wide_rows, SimulatedCollection},
};

#[valtron_test]
fn scrollbar_horizontal_wheel_and_track_placement_preserve_the_other_offsets() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut fixture = SimulatedCollection::setup(server).await;
            Collection::new(&mut fixture)
                .given_wide_scrollbar_after_the_virtual_row_return()
                .await;

            let row = "scrollbar-row-1";
            let start = fixture
                .host()
                .named_bounds(row)
                .expect("Find the first row");
            wheel_wide_rows(fixture.host());
            let moved = fixture
                .host()
                .named_bounds(row)
                .expect("Find the moved row");
            assert!(moved.left() < start.left());
            assert_eq!(moved.top(), start.top());

            fixture
                .act(Input::Activate(Control::MoveScrollbars))
                .await
                .expect("Move scrollbars");
            assert_eq!(fixture.host().named_bounds(row), Some(moved));
        }
    });
}
