use super::protocol::{Action, AnimationTime, Detail, Preset, Preview, ProgressPanel, Size};

#[derive(Clone, Copy)]
pub(super) enum DisplayedProgress {
    Empty,
    OneTick,
    Quarter,
    Started,
    ThreeQuarters,
    Full,
    Cancelled,
    Reset,
}

pub(super) struct ProgressDsl<'a, D> {
    panel: &'a mut D,
    detail: Option<Detail>,
    preview: Option<Preview>,
    selection: Option<(Option<bool>, bool)>,
}

impl<'a, D: ProgressPanel> ProgressDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            detail: None,
            preview: None,
            selection: None,
        }
    }

    pub(super) async fn given_the_gallery_starts_at_a_quarter(&mut self) {
        let preview = self.panel.preview().await;
        check_text(preview.linear.as_deref(), "25%", "Gallery bar");
    }

    pub(super) async fn given_the_gallery_is_at_three_quarters(&mut self) {
        self.given_the_gallery_starts_at_a_quarter().await;
        self.panel
            .act(Action::PreviewPreset(Preset::ThreeQuarters))
            .await;
        let preview = self.panel.preview().await;
        check_text(
            preview.linear.as_deref(),
            "75%",
            "Gallery bar before opening detail",
        );
        check_text(
            preview.radial.as_deref(),
            "75%",
            "Gallery circle before opening detail",
        );
    }

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.panel.act(Action::OpenDetail).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Quarter);
    }

    pub(super) async fn given_the_detail_is_empty(&mut self) {
        self.given_the_detail_is_open().await;
        self.panel.act(Action::Preset(Preset::Empty)).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Empty);
    }

    pub(super) async fn given_the_detail_is_full(&mut self) {
        self.given_the_detail_is_open().await;
        self.panel.act(Action::Preset(Preset::Full)).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Full);
    }

    pub(super) async fn given_the_analysis_is_loading(&mut self) {
        self.given_the_detail_is_open().await;
        self.panel.act(Action::ClickLoading).await;
        self.record_detail().await;
        self.then_loading_hides_the_analysis_percentage();
    }

    pub(super) async fn given_the_upload_is_at_three_quarters_and_loading(&mut self) {
        self.given_the_analysis_is_loading().await;
        self.panel.act(Action::Preset(Preset::ThreeQuarters)).await;
        self.record_detail().await;
        self.then_loading_keeps_the_new_upload_value();
    }

    pub(super) async fn given_medium_is_selected(&mut self) {
        self.given_the_detail_is_open().await;
        assert_eq!(
            self.panel.size_selected(Size::Medium).await,
            Some(true),
            "Start with Medium selected"
        );
    }

    pub(super) async fn given_i_changed_the_size_to_large(&mut self) {
        self.given_medium_is_selected().await;
        self.panel.act(Action::PressEnterOnSize(Size::Large)).await;
        self.record_size(Size::Large).await;
        self.then_the_size_is_selected_and_focused(Size::Large);
    }

    pub(super) async fn given_the_upload_has_started(&mut self) {
        self.given_the_detail_is_open().await;
        self.panel.act(Action::Start).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Started);
    }

    pub(super) async fn given_the_upload_is_cancelled(&mut self) {
        self.given_the_upload_has_started().await;
        self.panel.act(Action::Cancel).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Cancelled);
    }

    pub(super) async fn given_i_replayed_after_cancel(&mut self) {
        self.given_the_upload_is_cancelled().await;
        self.panel.act(Action::Play).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Empty);
    }

    pub(super) async fn given_replay_advanced_once(&mut self) {
        self.given_i_replayed_after_cancel().await;
        self.panel.advance(AnimationTime::OneTick).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::OneTick);
    }

    pub(super) async fn given_i_cancelled_during_replay(&mut self) {
        self.given_replay_advanced_once().await;
        self.panel.act(Action::Cancel).await;
    }

    pub(super) async fn given_i_replayed_after_the_second_cancel(&mut self) {
        self.given_i_cancelled_during_replay().await;
        self.panel.advance(AnimationTime::TwoTicks).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Cancelled);
        self.panel.act(Action::Play).await;
    }

    pub(super) async fn given_i_played_again_after_completion(&mut self) {
        self.given_i_replayed_after_the_second_cancel().await;
        self.panel.advance(AnimationTime::FullPlayback).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Full);
        self.panel.act(Action::Play).await;
    }

    pub(super) async fn when_i(&mut self, action: Action) {
        self.panel.act(action).await;
        match action {
            Action::ReturnToPreview => self.preview = Some(self.panel.preview().await),
            Action::PressEnterOnSize(size) => {
                self.record_size(size).await;
                self.record_detail().await;
            }
            _ => self.record_detail().await,
        }
    }

    pub(super) async fn given_i_reset_during_playback(&mut self) {
        self.given_i_played_again_after_completion().await;
        self.panel.act(Action::Reset).await;
        self.record_detail().await;
        self.then_both_displays_show(DisplayedProgress::Reset);
    }

    pub(super) async fn when_time_advances(&mut self, time: AnimationTime) {
        self.panel.advance(time).await;
        self.record_detail().await;
    }

    pub(super) fn then_both_displays_show(&self, expected: DisplayedProgress) {
        let text = match expected {
            DisplayedProgress::Empty => "0%",
            DisplayedProgress::OneTick => "2%",
            DisplayedProgress::Quarter => "25%",
            DisplayedProgress::Started => "60%",
            DisplayedProgress::ThreeQuarters => "75%",
            DisplayedProgress::Full => "100%",
            DisplayedProgress::Cancelled => "Cancelled",
            DisplayedProgress::Reset => "Sample upload",
        };
        check_displays(self.detail(), text, text);
    }

    pub(super) fn then_the_detail_shows_three_quarters_with_upload_and_analysis_labels(&self) {
        let detail = self.detail();
        check_text(
            detail.upload_label.as_deref(),
            "Uploading design-assets.zip",
            "Upload label",
        );
        check_text(detail.transfer.as_deref(), "24.8 MB of 96 MB", "Transfer");
        check_text(
            detail.analysis.as_deref(),
            "Analyzing project",
            "Analysis label",
        );
        check_displays(detail, "75%", "75%");
    }

    pub(super) fn then_only_the_chosen_preset_is_selected(&self, expected: Preset) {
        let flags = self.detail().presets_selected;
        for (option, flag) in Preset::ALL.into_iter().zip(flags) {
            assert_eq!(flag, Some(option == expected), "Selection of {option:?}");
        }
    }

    pub(super) fn then_the_gallery_circle_shows_full_progress(&self) {
        check_text(
            self.preview
                .as_ref()
                .expect("Read the gallery")
                .radial
                .as_deref(),
            "100%",
            "Gallery circle",
        );
    }

    pub(super) fn then_loading_hides_the_analysis_percentage(&self) {
        let detail = self.detail();
        assert_eq!(detail.loading_selected, Some(true), "Select Loading");
        check_text(detail.upload_value.as_deref(), "25%", "Upload value");
        check_displays(detail, "Calculating…", "Preparing analysis…");
    }

    pub(super) fn then_loading_keeps_the_new_upload_value(&self) {
        let detail = self.detail();
        check_text(
            detail.upload_value.as_deref(),
            "75%",
            "Upload value while loading",
        );
        check_text(
            detail.radial.as_deref(),
            "Preparing analysis…",
            "Circle while loading",
        );
    }

    pub(super) fn then_progress_and_the_estimate_return(&self) {
        let detail = self.detail();
        assert_eq!(detail.loading_selected, Some(false), "Clear Loading");
        check_text(detail.estimate.as_deref(), "About 1 min left", "Estimate");
        check_text(
            detail.description.as_deref(),
            "Scanning components and dependencies.",
            "Analysis description",
        );
        check_displays(detail, "75%", "75%");
    }

    pub(super) fn then_the_size_is_selected_and_focused(&self, size: Size) {
        let (selected, focused) = self.selection.expect("Read the chosen size");
        assert_eq!(selected, Some(true), "Select {size:?}");
        assert!(focused, "Keep focus on {size:?}");
    }

    async fn record_detail(&mut self) {
        self.detail = Some(self.panel.detail().await);
    }

    async fn record_size(&mut self, size: Size) {
        self.selection = Some((
            self.panel.size_selected(size).await,
            self.panel.size_focused(size).await,
        ));
    }

    fn detail(&self) -> &Detail {
        self.detail.as_ref().expect("Read Progress detail")
    }
}

fn check_displays(detail: &Detail, linear: &str, radial: &str) {
    check_text(detail.linear.as_deref(), linear, "Progress bar");
    check_text(detail.radial.as_deref(), radial, "Progress circle");
}

fn check_text(actual: Option<&str>, expected: &str, label: &str) {
    assert_eq!(actual, Some(expected), "{label}");
}
