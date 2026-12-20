use super::{
    dsl::{changes::*, SliderDsl, Window},
    protocol::{SliderPanel, Track},
};

pub(super) struct SliderSpec<'a, D> {
    slider: SliderDsl<'a, D>,
}

macro_rules! movement_cases {
    ($($scenario:ident: [$($prior:ident),*] => $change:ident;)+) => {
        $(
            pub(super) async fn $scenario(&mut self) {
                self.slider.given_the_detail_is_open().await;
                self.slider.given_changes(&[$($prior),*]).await;
                self.slider.given_the_thumb_is_ready($change).await;
                let result = self.slider.when_i_move_the_thumb($change).await;
                SliderDsl::<D>::then_the_readout_matches($change, &result);
            }
        )+
    };
}

macro_rules! locked_focus_cases {
    ($($scenario:ident: $track:ident;)+) => {
        $(
            pub(super) async fn $scenario(&mut self) {
                self.slider.given_the_detail_is_open().await;
                self.slider.given_the_tracks_are_locked().await;
                let focused = self.slider.when_i_try_to_focus(Track::$track).await;
                SliderDsl::<D>::then_the_track_rejects_focus(Track::$track, focused);
            }
        )+
    };
}

impl<'a, D: SliderPanel> SliderSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            slider: SliderDsl::new(driver),
        }
    }

    // Each case starts with a fresh panel and checks one input transition.
    movement_cases! {
        right_increases_volume_by_one_step: [] => VOLUME_STEP;
        home_sets_the_minimum_volume: [VOLUME_STEP] => VOLUME_MINIMUM;
        left_keeps_volume_at_its_minimum: [VOLUME_STEP, VOLUME_MINIMUM] => VOLUME_STAYS_AT_MINIMUM;
        end_sets_the_maximum_volume: [VOLUME_STEP, VOLUME_MINIMUM, VOLUME_STAYS_AT_MINIMUM] => VOLUME_MAXIMUM;
        the_volume_midpoint_is_zero: [VOLUME_STEP, VOLUME_MINIMUM, VOLUME_STAYS_AT_MINIMUM, VOLUME_MAXIMUM] => VOLUME_MIDPOINT;
        the_lower_price_stops_at_the_upper_price: [] => LOWER_PRICE_MEETS_UPPER;
        the_upper_price_cannot_cross_the_lower_price: [LOWER_PRICE_MEETS_UPPER] => UPPER_PRICE_STAYS_AT_LOWER;
        the_upper_price_reaches_one_hundred: [LOWER_PRICE_MEETS_UPPER, UPPER_PRICE_STAYS_AT_LOWER] => UPPER_PRICE_MAXIMUM;
        the_lower_price_moves_without_the_upper_price: [LOWER_PRICE_MEETS_UPPER, UPPER_PRICE_STAYS_AT_LOWER, UPPER_PRICE_MAXIMUM] => LOWER_PRICE_STEP;
        right_increases_the_displayed_capacity: [] => CAPACITY_STEP;
        the_reversed_capacity_track_shows_two_gigabytes: [CAPACITY_STEP] => CAPACITY_POSITION;
        end_sets_the_duration_to_twelve_months: [] => DURATION_MAXIMUM;
        up_increases_temperature_by_one_step: [] => TEMPERATURE_STEP;
        home_sets_the_minimum_temperature: [TEMPERATURE_STEP] => TEMPERATURE_MINIMUM;
        end_sets_the_maximum_temperature: [TEMPERATURE_STEP, TEMPERATURE_MINIMUM] => TEMPERATURE_MAXIMUM;
        right_increases_speed_by_one_step: [] => SPEED_STEP;
        the_first_speed_quarter_is_half_speed: [SPEED_STEP] => SPEED_QUARTER;
        the_speed_midpoint_is_normal_speed: [SPEED_STEP, SPEED_QUARTER] => SPEED_MIDPOINT;
        the_third_speed_quarter_doubles_speed: [SPEED_STEP, SPEED_QUARTER, SPEED_MIDPOINT] => SPEED_THREE_QUARTERS;
        home_sets_the_minimum_speed: [SPEED_STEP, SPEED_QUARTER, SPEED_MIDPOINT, SPEED_THREE_QUARTERS] => SPEED_MINIMUM;
        end_sets_the_maximum_speed: [SPEED_STEP, SPEED_QUARTER, SPEED_MIDPOINT, SPEED_THREE_QUARTERS, SPEED_MINIMUM] => SPEED_MAXIMUM;
        the_lower_level_position_attenuates_output: [] => LEVEL_LOW_POSITION;
        the_unity_position_shows_zero_decibels: [LEVEL_LOW_POSITION] => LEVEL_UNITY_POSITION;
        the_upper_level_position_boosts_output: [LEVEL_LOW_POSITION, LEVEL_UNITY_POSITION] => LEVEL_HIGH_POSITION;
        home_sets_the_output_level_to_silence: [LEVEL_LOW_POSITION, LEVEL_UNITY_POSITION, LEVEL_HIGH_POSITION] => LEVEL_MINIMUM;
        end_sets_the_maximum_output_level: [LEVEL_LOW_POSITION, LEVEL_UNITY_POSITION, LEVEL_HIGH_POSITION, LEVEL_MINIMUM] => LEVEL_MAXIMUM;
        the_vertical_hue_position_shows_ninety_degrees: [] => HUE_POSITION;
    }

    // Each focus attempt targets one locked channel.
    locked_focus_cases! {
        locked_volume_rejects_focus: Volume;
        locked_lower_price_rejects_focus: LowerPrice;
        locked_upper_price_rejects_focus: UpperPrice;
        locked_capacity_rejects_focus: Capacity;
        locked_duration_rejects_focus: Duration;
        locked_temperature_rejects_focus: Temperature;
        locked_hue_rejects_focus: Hue;
        locked_saturation_rejects_focus: Saturation;
        locked_lightness_rejects_focus: Lightness;
        locked_alpha_rejects_focus: Alpha;
        locked_speed_rejects_focus: Speed;
        locked_output_level_rejects_focus: Level;
    }

    pub(super) async fn a_pointer_cannot_change_locked_volume(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider.given_the_locked_tracks_rejected_focus().await;
        let result = self
            .slider
            .when_i_move_the_thumb(LOCKED_VOLUME_POSITION)
            .await;
        SliderDsl::<D>::then_the_readout_matches(LOCKED_VOLUME_POSITION, &result);
    }

    pub(super) async fn duration_labels_show_each_even_month(&mut self) {
        self.slider.given_the_detail_is_open().await;
        let labels = self.slider.when_i_read_duration_ticks().await;
        SliderDsl::<D>::then_each_even_month_is_labeled(&labels);
    }

    pub(super) async fn changing_temperature_preserves_the_duration(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider
            .given_changes(&[DURATION_MAXIMUM, TEMPERATURE_STEP, TEMPERATURE_MINIMUM])
            .await;
        self.slider
            .given_the_thumb_is_ready(TEMPERATURE_MAXIMUM)
            .await;
        let result = self.slider.when_i_set_the_maximum_temperature().await;
        SliderDsl::<D>::then_duration_stays_at_the_maximum(&result);
    }

    pub(super) async fn color_tracks_are_vertical_at_narrow_width(&mut self) {
        self.slider.given_the_color_tracks_are_visible().await;
        let layouts = self.slider.when_i_resize_the_window(Window::Narrow).await;
        SliderDsl::<D>::then_the_color_tracks_are_vertical(&layouts);
    }

    pub(super) async fn color_tracks_fit_inside_the_panel_at_narrow_width(&mut self) {
        self.slider.given_the_color_tracks_are_visible().await;
        let layouts = self.slider.when_i_resize_the_window(Window::Narrow).await;
        SliderDsl::<D>::then_the_color_tracks_fit_inside_the_panel(&layouts);
    }

    pub(super) async fn color_tracks_are_vertical_at_wide_width(&mut self) {
        self.slider
            .given_the_color_tracks_are_visible_at_narrow_width()
            .await;
        let layouts = self.slider.when_i_resize_the_window(Window::Wide).await;
        SliderDsl::<D>::then_the_color_tracks_are_vertical(&layouts);
    }

    pub(super) async fn color_tracks_fit_inside_the_panel_at_wide_width(&mut self) {
        self.slider
            .given_the_color_tracks_are_visible_at_narrow_width()
            .await;
        let layouts = self.slider.when_i_resize_the_window(Window::Wide).await;
        SliderDsl::<D>::then_the_color_tracks_fit_inside_the_panel(&layouts);
    }

    pub(super) async fn maximum_lightness_updates_the_color_to_white(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider
            .given_changes(&[HUE_POSITION, ALPHA_MAXIMUM])
            .await;
        self.slider
            .given_the_thumb_is_ready(LIGHTNESS_MAXIMUM)
            .await;
        let result = self.slider.when_i_set_the_maximum_lightness().await;
        SliderDsl::<D>::then_the_color_readout_is_white(&result);
    }

    pub(super) async fn copy_places_the_latest_color_on_the_clipboard(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider.given_the_latest_color_is_white().await;
        let result = self.slider.when_i_copy_the_color().await;
        SliderDsl::<D>::then_the_clipboard_contains_white(&result);
    }

    pub(super) async fn copy_confirms_that_the_color_is_on_the_clipboard(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider.given_the_latest_color_is_white().await;
        let result = self.slider.when_i_copy_the_color().await;
        SliderDsl::<D>::then_i_see_a_copy_confirmation(&result);
    }

    pub(super) async fn reset_restores_the_default_volume(&mut self) {
        self.slider.given_the_detail_is_open().await;
        self.slider
            .given_locked_volume_rejected_pointer_input()
            .await;
        let result = self.slider.when_i_reset_the_example().await;
        SliderDsl::<D>::then_the_default_volume_returns(&result);
    }

    pub(super) async fn opening_detail_keeps_the_changed_preview_speed(&mut self) {
        self.slider.given_i_changed_the_preview_speed().await;
        let result = self.slider.when_i_open_the_changed_speed_detail().await;
        SliderDsl::<D>::then_the_detail_shows_the_preview_speed(&result);
    }

    pub(super) async fn returning_to_the_catalog_keeps_the_changed_detail_speed(&mut self) {
        self.slider.given_i_changed_the_detail_speed().await;
        let result = self.slider.when_i_go_back_to_the_catalog().await;
        SliderDsl::<D>::then_the_preview_shows_the_detail_speed(&result);
    }

    pub(super) async fn returning_to_the_catalog_restores_slider_card_focus(&mut self) {
        self.slider.given_i_changed_the_detail_speed().await;
        let result = self.slider.when_i_go_back_to_the_catalog().await;
        SliderDsl::<D>::then_focus_returns_to_the_slider_card(&result);
    }
}
