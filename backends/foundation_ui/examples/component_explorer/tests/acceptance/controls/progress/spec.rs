//! Read shared progress in the gallery and detail.

use super::{
    dsl::{DisplayedProgress, ProgressDsl},
    protocol::{Action, AnimationTime, Preset, ProgressPanel, Size},
};

pub(super) struct ProgressSpec<'a, D>(ProgressDsl<'a, D>);

impl<'a, D: ProgressPanel> ProgressSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(ProgressDsl::new(panel))
    }

    pub(super) async fn opening_detail_keeps_the_gallery_value(&mut self) {
        self.0.given_the_gallery_is_at_three_quarters().await;
        self.0.when_i(Action::OpenDetail).await;
        self.0
            .then_the_detail_shows_three_quarters_with_upload_and_analysis_labels();
    }

    pub(super) async fn choosing_empty_updates_both_displays(&mut self) {
        self.0.given_the_detail_is_open().await;
        self.0.when_i(Action::Preset(Preset::Empty)).await;
        self.0.then_both_displays_show(DisplayedProgress::Empty);
        self.0
            .then_only_the_chosen_preset_is_selected(Preset::Empty);
    }

    pub(super) async fn choosing_quarter_updates_both_displays(&mut self) {
        self.0.given_the_detail_is_empty().await;
        self.0.when_i(Action::Preset(Preset::Quarter)).await;
        self.0.then_both_displays_show(DisplayedProgress::Quarter);
        self.0
            .then_only_the_chosen_preset_is_selected(Preset::Quarter);
    }

    pub(super) async fn choosing_three_quarters_updates_both_displays(&mut self) {
        self.0.given_the_detail_is_open().await;
        self.0.when_i(Action::Preset(Preset::ThreeQuarters)).await;
        self.0
            .then_both_displays_show(DisplayedProgress::ThreeQuarters);
        self.0
            .then_only_the_chosen_preset_is_selected(Preset::ThreeQuarters);
    }

    pub(super) async fn choosing_full_updates_both_displays(&mut self) {
        self.0.given_the_detail_is_open().await;
        self.0.when_i(Action::Preset(Preset::Full)).await;
        self.0.then_both_displays_show(DisplayedProgress::Full);
        self.0.then_only_the_chosen_preset_is_selected(Preset::Full);
    }

    pub(super) async fn returning_to_the_gallery_keeps_full_progress(&mut self) {
        self.0.given_the_detail_is_full().await;
        self.0.when_i(Action::ReturnToPreview).await;
        self.0.then_the_gallery_circle_shows_full_progress();
    }

    pub(super) async fn clicking_loading_hides_analysis_progress(&mut self) {
        self.0.given_the_detail_is_open().await;
        self.0.when_i(Action::ClickLoading).await;
        self.0.then_loading_hides_the_analysis_percentage();
    }

    pub(super) async fn choosing_a_preset_while_loading_updates_the_upload(&mut self) {
        self.0.given_the_analysis_is_loading().await;
        self.0.when_i(Action::Preset(Preset::ThreeQuarters)).await;
        self.0.then_loading_keeps_the_new_upload_value();
    }

    pub(super) async fn leaving_loading_restores_progress_and_the_estimate(&mut self) {
        self.0
            .given_the_upload_is_at_three_quarters_and_loading()
            .await;
        self.0.when_i(Action::ToggleLoading).await;
        self.0.then_progress_and_the_estimate_return();
    }

    pub(super) async fn enter_selects_extra_small_and_keeps_the_value(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0
            .when_i(Action::PressEnterOnSize(Size::ExtraSmall))
            .await;
        self.0
            .then_the_size_is_selected_and_focused(Size::ExtraSmall);
        self.0.then_both_displays_show(DisplayedProgress::Quarter);
    }

    pub(super) async fn enter_selects_small_and_keeps_the_value(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.when_i(Action::PressEnterOnSize(Size::Small)).await;
        self.0.then_the_size_is_selected_and_focused(Size::Small);
        self.0.then_both_displays_show(DisplayedProgress::Quarter);
    }

    pub(super) async fn enter_selects_medium_and_keeps_the_value(&mut self) {
        self.0.given_i_changed_the_size_to_large().await;
        self.0.when_i(Action::PressEnterOnSize(Size::Medium)).await;
        self.0.then_the_size_is_selected_and_focused(Size::Medium);
        self.0.then_both_displays_show(DisplayedProgress::Quarter);
    }

    pub(super) async fn enter_selects_large_and_keeps_the_value(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.when_i(Action::PressEnterOnSize(Size::Large)).await;
        self.0.then_the_size_is_selected_and_focused(Size::Large);
        self.0.then_both_displays_show(DisplayedProgress::Quarter);
    }

    pub(super) async fn starting_the_upload_shows_sixty_percent(&mut self) {
        self.0.given_the_detail_is_open().await;
        self.0.when_i(Action::Start).await;
        self.0.then_both_displays_show(DisplayedProgress::Started);
    }

    pub(super) async fn cancelling_the_upload_marks_both_displays(&mut self) {
        self.0.given_the_upload_has_started().await;
        self.0.when_i(Action::Cancel).await;
        self.0.then_both_displays_show(DisplayedProgress::Cancelled);
    }

    pub(super) async fn playing_after_cancel_starts_at_zero(&mut self) {
        self.0.given_the_upload_is_cancelled().await;
        self.0.when_i(Action::Play).await;
        self.0.then_both_displays_show(DisplayedProgress::Empty);
    }

    pub(super) async fn one_tick_advances_both_displays_to_two_percent(&mut self) {
        self.0.given_i_replayed_after_cancel().await;
        self.0.when_time_advances(AnimationTime::OneTick).await;
        self.0.then_both_displays_show(DisplayedProgress::OneTick);
    }

    pub(super) async fn time_does_not_advance_a_cancelled_replay(&mut self) {
        self.0.given_i_cancelled_during_replay().await;
        self.0.when_time_advances(AnimationTime::TwoTicks).await;
        self.0.then_both_displays_show(DisplayedProgress::Cancelled);
    }

    pub(super) async fn full_playback_after_a_second_cancel_reaches_completion(&mut self) {
        self.0.given_i_replayed_after_the_second_cancel().await;
        self.0.when_time_advances(AnimationTime::FullPlayback).await;
        self.0.then_both_displays_show(DisplayedProgress::Full);
    }

    pub(super) async fn reset_stops_playback_and_restores_the_sample_after_two_ticks(&mut self) {
        self.0.given_i_reset_during_playback().await;
        self.0.when_time_advances(AnimationTime::TwoTicks).await;
        self.0.then_both_displays_show(DisplayedProgress::Reset);
    }
}
