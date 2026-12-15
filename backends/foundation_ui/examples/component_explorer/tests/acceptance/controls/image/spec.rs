use super::{
    dsl::{
        ChartState::{Shares, Trend, TrendUnavailable, Visits, VisitsUnavailable},
        ImageDsl,
        Input::{self, Keyboard, Pointer},
    },
    protocol::{
        Control::{Back, Fail, FailPreview, Next, Open, Previous, Reset, Retry},
        ImagePanel, Viewport,
    },
};

const FAILED_SECOND: &[Input] = &[Pointer(Next), Pointer(Fail)];
const THIRD_AFTER_FAILURE: &[Input] = &[Pointer(Next), Pointer(Fail), Keyboard(Next)];
const RETURNED_TO_FAILED_SECOND: &[Input] = &[
    Pointer(Next),
    Pointer(Fail),
    Keyboard(Next),
    Pointer(Previous),
];
const FIRST_AFTER_FAILURE: &[Input] = &[
    Pointer(Next),
    Pointer(Fail),
    Keyboard(Next),
    Pointer(Previous),
    Keyboard(Previous),
];
const REVISITED_FAILED_SECOND: &[Input] = &[
    Pointer(Next),
    Pointer(Fail),
    Keyboard(Next),
    Pointer(Previous),
    Keyboard(Previous),
    Keyboard(Next),
];

pub(super) struct ImageSpec<'a, D> {
    image: ImageDsl<'a, D>,
}

impl<'a, D: ImagePanel> ImageSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            image: ImageDsl::new(panel),
        }
    }

    pub(super) async fn wide_detail_explains_the_local_vector_example(&mut self) {
        self.image.given_the_detail_is_open(&[]).await;
        self.image.when_i_resize(Viewport::Wide).await;
        self.image
            .then_the_vector_explains_the_local_example()
            .await;
    }

    pub(super) async fn narrow_detail_explains_the_local_vector_example(&mut self) {
        self.image.given_the_detail_is_open(&[]).await;
        self.image.when_i_resize(Viewport::Narrow).await;
        self.image
            .then_the_vector_explains_the_local_example()
            .await;
    }

    pub(super) async fn opening_detail_shows_the_first_chart(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image.when_i_use(Keyboard(Open)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn keyboard_previous_stops_at_the_first_chart(&mut self) {
        self.image.given_the_detail_is_open(&[]).await;
        self.image.when_i_use(Keyboard(Previous)).await;
        self.image.then_the_input_is_rejected();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn pointer_previous_stops_at_the_first_chart(&mut self) {
        self.image.given_the_detail_is_open(&[]).await;
        self.image.when_i_use(Pointer(Previous)).await;
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn pointer_next_shows_the_second_chart(&mut self) {
        self.image.given_the_detail_is_open(&[]).await;
        self.image.when_i_use(Pointer(Next)).await;
        self.image.then_the_chart_shows(Trend).await;
    }

    pub(super) async fn failing_the_second_chart_keeps_its_description(&mut self) {
        self.image.given_the_detail_is_open(&[Pointer(Next)]).await;
        self.image.when_i_use(Pointer(Fail)).await;
        self.image.then_the_chart_shows(TrendUnavailable).await;
    }

    pub(super) async fn keyboard_next_leaves_the_failed_chart_for_the_third(&mut self) {
        self.image.given_the_detail_is_open(FAILED_SECOND).await;
        self.image.when_i_use(Keyboard(Next)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Shares).await;
    }

    pub(super) async fn keyboard_next_stops_at_the_third_chart(&mut self) {
        self.image
            .given_the_detail_is_open(THIRD_AFTER_FAILURE)
            .await;
        self.image.when_i_use(Keyboard(Next)).await;
        self.image.then_the_input_is_rejected();
        self.image.then_the_chart_shows(Shares).await;
    }

    pub(super) async fn pointer_next_stops_at_the_third_chart(&mut self) {
        self.image
            .given_the_detail_is_open(THIRD_AFTER_FAILURE)
            .await;
        self.image.when_i_use(Pointer(Next)).await;
        self.image.then_the_chart_shows(Shares).await;
    }

    pub(super) async fn pointer_previous_returns_to_the_failed_chart(&mut self) {
        self.image
            .given_the_detail_is_open(THIRD_AFTER_FAILURE)
            .await;
        self.image.when_i_use(Pointer(Previous)).await;
        self.image.then_the_chart_shows(TrendUnavailable).await;
    }

    pub(super) async fn keyboard_previous_returns_to_the_first_chart(&mut self) {
        self.image
            .given_the_detail_is_open(RETURNED_TO_FAILED_SECOND)
            .await;
        self.image.when_i_use(Keyboard(Previous)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn keyboard_next_returns_to_the_failed_chart(&mut self) {
        self.image
            .given_the_detail_is_open(FIRST_AFTER_FAILURE)
            .await;
        self.image.when_i_use(Keyboard(Next)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(TrendUnavailable).await;
    }

    pub(super) async fn back_restores_search_focus_and_the_failed_chart_preview(&mut self) {
        self.image
            .given_the_detail_is_open(REVISITED_FAILED_SECOND)
            .await;
        self.image.when_i_use(Keyboard(Back)).await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_gallery_restores_focus_and_search()
            .await;
        self.image
            .then_the_preview_describes(TrendUnavailable)
            .await;
    }

    pub(super) async fn reopening_detail_restores_the_failed_second_chart(&mut self) {
        self.image
            .given_the_detail_is_open(REVISITED_FAILED_SECOND)
            .await;
        self.image.given_i_used(&[Keyboard(Back)]).await;
        self.image.when_i_use(Keyboard(Open)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(TrendUnavailable).await;
    }

    pub(super) async fn retry_restores_the_second_chart_in_place(&mut self) {
        self.image.given_the_detail_is_open(FAILED_SECOND).await;
        self.image
            .given_i_used(&[Keyboard(Back), Keyboard(Open)])
            .await;
        self.image.when_i_use(Keyboard(Retry)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Trend).await;
    }

    pub(super) async fn reset_returns_to_the_first_chart_after_the_second_fails(&mut self) {
        self.given_the_second_chart_failed_again_after_retry().await;
        self.image.when_i_use(Keyboard(Reset)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn revisiting_the_second_chart_after_reset_shows_it_available(&mut self) {
        self.given_the_second_chart_failed_again_after_retry().await;
        self.image.given_i_used(&[Keyboard(Reset)]).await;
        self.image.when_i_use(Keyboard(Next)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Trend).await;
    }

    pub(super) async fn filtering_components_keeps_the_image_card_and_hides_button(&mut self) {
        self.image.given_the_gallery_shows_button().await;
        self.image.when_i_filter_for_image().await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_gallery_shows_image_and_hides_button()
            .await;
    }

    pub(super) async fn failing_the_preview_keeps_the_first_chart_description(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image.when_i_use(Keyboard(FailPreview)).await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_preview_describes(VisitsUnavailable)
            .await;
    }

    pub(super) async fn pointer_open_carries_the_failed_preview_into_detail(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image.given_i_used(&[Keyboard(FailPreview)]).await;
        self.image.when_i_use(Pointer(Open)).await;
        self.image.then_the_chart_shows(VisitsUnavailable).await;
    }

    pub(super) async fn retry_restores_the_first_chart_after_preview_failure(&mut self) {
        self.given_the_failed_preview_is_open_in_detail().await;
        self.image.when_i_use(Keyboard(Retry)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn reset_restores_the_first_chart_after_preview_failure(&mut self) {
        self.given_the_first_chart_failed_again_after_retry().await;
        self.image.when_i_use(Keyboard(Reset)).await;
        self.image.then_the_input_is_accepted();
        self.image.then_the_chart_shows(Visits).await;
    }

    pub(super) async fn back_restores_search_focus_and_the_reset_chart_preview(&mut self) {
        self.given_the_first_chart_failed_again_after_retry().await;
        self.image.given_i_used(&[Keyboard(Reset)]).await;
        self.image.when_i_use(Keyboard(Back)).await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_gallery_restores_focus_and_search()
            .await;
        self.image.then_the_preview_describes(Visits).await;
    }

    async fn given_the_second_chart_failed_again_after_retry(&mut self) {
        self.image
            .given_the_detail_is_open(REVISITED_FAILED_SECOND)
            .await;
        self.image
            .given_i_used(&[
                Keyboard(Back),
                Keyboard(Open),
                Keyboard(Retry),
                Keyboard(Fail),
            ])
            .await;
    }

    async fn given_the_failed_preview_is_open_in_detail(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image
            .given_i_used(&[Keyboard(FailPreview), Pointer(Open)])
            .await;
    }

    async fn given_the_first_chart_failed_again_after_retry(&mut self) {
        self.given_the_failed_preview_is_open_in_detail().await;
        self.image
            .given_i_used(&[Keyboard(Retry), Keyboard(Fail)])
            .await;
    }
}
