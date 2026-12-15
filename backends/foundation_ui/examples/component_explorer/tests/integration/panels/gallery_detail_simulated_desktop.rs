use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use crate::{
    gallery_detail::{
        dsl::GalleryDetail,
        protocol::{Action, GalleryDetailPanel, ScrollArea},
    },
    simulated_gallery_detail::SimulatedGalleryDetail,
};

#[valtron_test]
fn wide_calendar_rail_stays_left_and_scrolls_independently_of_the_sample() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut fixture = SimulatedGalleryDetail::setup(server).await;
            GalleryDetail::new(&mut fixture)
                .given_calendar_is_open_from_filtered_catalog()
                .await;

            let host = fixture.host();
            let search = host
                .named_bounds("panel-side-search")
                .expect("Show the searchable detail rail at 1320 points");
            let title = host.named_bounds("panel-title").expect("Measure the title");
            assert!(search.right() <= title.left());

            let selected_row = host
                .named_bounds("panel-side-Calendar")
                .expect("Measure the selected Calendar row");
            let example = host
                .named_bounds("panel-content")
                .expect("Measure the Calendar example");
            fixture
                .act(Action::ScrollDown(ScrollArea::DetailRail))
                .await
                .expect("Scroll the detail rail");
            let host = fixture.host();
            let moved = host
                .named_bounds("panel-side-Calendar")
                .expect("Measure the Calendar row after scrolling");
            assert!(moved.top() < selected_row.top());
            assert_eq!(host.named_bounds("panel-content"), Some(example));
        }
    });
}

#[valtron_test]
fn compact_calendar_heading_description_and_viewport_stay_fixed_while_the_sample_scrolls() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut fixture = SimulatedGalleryDetail::setup(server).await;
            GalleryDetail::new(&mut fixture)
                .given_compact_calendar_is_open()
                .await;

            let host = fixture.host();
            let title = host.named_bounds("panel-title").expect("Measure the title");
            let description = host
                .named_bounds("panel-description")
                .expect("Measure the fixed description");
            let viewport = host
                .named_bounds("panel-detail-scroll")
                .expect("Measure the detail viewport");
            let sample = host
                .named_bounds("panel-content")
                .expect("Measure the Calendar example");
            assert!(description.bottom() <= viewport.top());

            fixture
                .act(Action::ScrollDown(ScrollArea::Example))
                .await
                .expect("Scroll the example");
            let host = fixture.host();
            let moved = host
                .named_bounds("panel-content")
                .expect("Measure the Calendar example after scrolling");
            assert!(moved.top() < sample.top());
            assert_eq!(host.named_bounds("panel-title"), Some(title));
            assert_eq!(host.named_bounds("panel-description"), Some(description));
            assert_eq!(host.named_bounds("panel-detail-scroll"), Some(viewport));
        }
    });
}

#[valtron_test]
fn opened_input_row_fits_vertically_inside_the_wide_rail() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut fixture = SimulatedGalleryDetail::setup(server).await;
            GalleryDetail::new(&mut fixture)
                .given_input_is_open_from_catalog()
                .await;

            let host = fixture.host();
            let rail = host
                .named_bounds("panel-side-scroll")
                .expect("Measure the detail rail");
            let selected = host
                .named_bounds("panel-side-Input")
                .expect("Measure the selected Input row");
            assert!(selected.top() >= rail.top() && selected.bottom() <= rail.bottom());
        }
    });
}
