use super::protocol::{
    Command, Input, Key, Movement, Readout, SliderPanel, Track, TrackLayout, ViewportSize,
};

#[derive(Clone, Copy)]
pub(super) struct Change {
    track: Track,
    input: Input,
    readout: Readout,
    before: &'static str,
    after: &'static str,
}

impl Change {
    const fn key(
        track: Track,
        key: Key,
        readout: Readout,
        before: &'static str,
        after: &'static str,
    ) -> Self {
        Self {
            track,
            input: Input::Key(key),
            readout,
            before,
            after,
        }
    }

    const fn click(
        track: Track,
        across: f32,
        down: f32,
        readout: Readout,
        before: &'static str,
        after: &'static str,
    ) -> Self {
        Self {
            track,
            input: Input::Pointer { across, down },
            readout,
            before,
            after,
        }
    }
}

pub(super) mod changes {
    use super::{Change, Key, Readout, Track};

    pub(in super::super) const VOLUME_STEP: Change =
        Change::key(Track::Volume, Key::Right, Readout::Volume, "75", "90");
    pub(in super::super) const VOLUME_MINIMUM: Change =
        Change::key(Track::Volume, Key::Home, Readout::Volume, "90", "-255");
    pub(in super::super) const VOLUME_STAYS_AT_MINIMUM: Change =
        Change::key(Track::Volume, Key::Left, Readout::Volume, "-255", "-255");
    pub(in super::super) const VOLUME_MAXIMUM: Change =
        Change::key(Track::Volume, Key::End, Readout::Volume, "-255", "255");
    pub(in super::super) const VOLUME_MIDPOINT: Change =
        Change::click(Track::Volume, 0.5, 0.5, Readout::Volume, "255", "0");
    pub(in super::super) const LOWER_PRICE_MEETS_UPPER: Change = Change::key(
        Track::LowerPrice,
        Key::End,
        Readout::Price,
        "$12 – $45",
        "$45 – $45",
    );
    pub(in super::super) const UPPER_PRICE_STAYS_AT_LOWER: Change = Change::key(
        Track::UpperPrice,
        Key::Left,
        Readout::Price,
        "$45 – $45",
        "$45 – $45",
    );
    pub(in super::super) const UPPER_PRICE_MAXIMUM: Change = Change::key(
        Track::UpperPrice,
        Key::End,
        Readout::Price,
        "$45 – $45",
        "$45 – $100",
    );
    pub(in super::super) const LOWER_PRICE_STEP: Change = Change::key(
        Track::LowerPrice,
        Key::Right,
        Readout::Price,
        "$45 – $100",
        "$46 – $100",
    );
    pub(in super::super) const CAPACITY_STEP: Change = Change::key(
        Track::Capacity,
        Key::Right,
        Readout::Capacity,
        "5 GB",
        "6 GB",
    );
    pub(in super::super) const CAPACITY_POSITION: Change =
        Change::click(Track::Capacity, 0.2, 0.5, Readout::Capacity, "6 GB", "2 GB");
    pub(in super::super) const DURATION_MAXIMUM: Change =
        Change::key(Track::Duration, Key::End, Readout::Duration, "5", "12");
    pub(in super::super) const TEMPERATURE_STEP: Change = Change::key(
        Track::Temperature,
        Key::Up,
        Readout::Temperature,
        "3600 K",
        "3700 K",
    );
    pub(in super::super) const TEMPERATURE_MINIMUM: Change = Change::key(
        Track::Temperature,
        Key::Home,
        Readout::Temperature,
        "3700 K",
        "2000 K",
    );
    pub(in super::super) const TEMPERATURE_MAXIMUM: Change = Change::key(
        Track::Temperature,
        Key::End,
        Readout::Temperature,
        "2000 K",
        "6500 K",
    );
    pub(in super::super) const SPEED_STEP: Change =
        Change::key(Track::Speed, Key::Right, Readout::Speed, "1.00×", "1.05×");
    pub(in super::super) const SPEED_QUARTER: Change =
        Change::click(Track::Speed, 0.25, 0.5, Readout::Speed, "1.05×", "0.50×");
    pub(in super::super) const SPEED_MIDPOINT: Change =
        Change::click(Track::Speed, 0.5, 0.5, Readout::Speed, "0.50×", "1.00×");
    pub(in super::super) const SPEED_THREE_QUARTERS: Change =
        Change::click(Track::Speed, 0.75, 0.5, Readout::Speed, "1.00×", "2.00×");
    pub(in super::super) const SPEED_MINIMUM: Change =
        Change::key(Track::Speed, Key::Home, Readout::Speed, "2.00×", "0.25×");
    pub(in super::super) const SPEED_MAXIMUM: Change =
        Change::key(Track::Speed, Key::End, Readout::Speed, "0.25×", "4.00×");
    pub(in super::super) const LEVEL_LOW_POSITION: Change =
        Change::click(Track::Level, 0.4, 0.5, Readout::Level, "0.0 dB", "-15.0 dB");
    pub(in super::super) const LEVEL_UNITY_POSITION: Change =
        Change::click(Track::Level, 0.8, 0.5, Readout::Level, "-15.0 dB", "0.0 dB");
    pub(in super::super) const LEVEL_HIGH_POSITION: Change =
        Change::click(Track::Level, 0.9, 0.5, Readout::Level, "0.0 dB", "3.0 dB");
    pub(in super::super) const LEVEL_MINIMUM: Change =
        Change::key(Track::Level, Key::Home, Readout::Level, "3.0 dB", "-∞ dB");
    pub(in super::super) const LEVEL_MAXIMUM: Change =
        Change::key(Track::Level, Key::End, Readout::Level, "-∞ dB", "6.0 dB");
    pub(in super::super) const HUE_POSITION: Change =
        Change::click(Track::Hue, 0.5, 0.75, Readout::Hue, "137", "90");
    pub(in super::super) const ALPHA_MAXIMUM: Change =
        Change::key(Track::Alpha, Key::End, Readout::Alpha, "50", "100");
    pub(in super::super) const LIGHTNESS_MAXIMUM: Change =
        Change::key(Track::Lightness, Key::End, Readout::Lightness, "50", "100");
    pub(in super::super) const LOCKED_VOLUME_POSITION: Change =
        Change::click(Track::Volume, 0.1, 0.5, Readout::Volume, "90", "90");
    pub(in super::super) const PREVIEW_SPEED_STEP: Change = Change::key(
        Track::PreviewSpeed,
        Key::Right,
        Readout::PreviewSpeed,
        "1.00×",
        "1.05×",
    );
    pub(in super::super) const NEXT_DETAIL_SPEED_STEP: Change =
        Change::key(Track::Speed, Key::Right, Readout::Speed, "1.05×", "1.10×");
}

#[derive(Clone, Copy)]
pub(super) enum Window {
    Narrow,
    Wide,
}

impl Window {
    fn viewport(self) -> ViewportSize {
        ViewportSize {
            width: match self {
                Self::Narrow => 640,
                Self::Wide => 1320,
            },
            height: 760,
        }
    }
}

const COLOR_TRACKS: [Track; 4] = [
    Track::Hue,
    Track::Saturation,
    Track::Lightness,
    Track::Alpha,
];

const LOCKABLE_TRACKS: [Track; 12] = [
    Track::Volume,
    Track::LowerPrice,
    Track::UpperPrice,
    Track::Capacity,
    Track::Duration,
    Track::Temperature,
    Track::Hue,
    Track::Saturation,
    Track::Lightness,
    Track::Alpha,
    Track::Speed,
    Track::Level,
];

const MONTHS: [u8; 7] = [0, 2, 4, 6, 8, 10, 12];
const WHITE: &str = "#FFFFFF";

pub(super) struct SliderDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: SliderPanel> SliderDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.given_command_works(Command::OpenDetail).await;
        let title = self.panel.title().await;
        self.then_the_slider_detail_opens(title);
    }

    pub(super) async fn given_changes(&mut self, changes: &[Change]) {
        for &change in changes {
            self.given_the_thumb_is_ready(change).await;
            let result = self.when_i_move_the_thumb(change).await;
            self.then_the_readout_matches(change, &result);
        }
    }

    pub(super) async fn given_the_thumb_is_ready(&mut self, change: Change) {
        self.given_starting_value(change).await;
        if let Input::Key(_) = change.input {
            assert!(
                self.panel.try_focus(change.track).await,
                "Focus {:?}",
                change.track
            );
        }
    }

    async fn given_starting_value(&mut self, change: Change) {
        let actual = self.panel.read(change.readout).await;
        assert_eq!(
            actual.as_deref(),
            Some(change.before),
            "Start with the expected {:?} value",
            change.readout
        );
    }

    pub(super) async fn when_i_move_the_thumb(&mut self, change: Change) -> Movement {
        self.panel
            .move_thumb(change.track, change.input, change.readout)
            .await
    }

    pub(super) fn then_the_readout_matches(&self, change: Change, result: &Movement) {
        assert_eq!(result.surface_error, None, "Move {:?}", change.track);
        assert_eq!(
            result.value.as_deref(),
            Some(change.after),
            "Show the expected {:?} value",
            change.readout
        );
    }

    pub(super) async fn given_the_color_tracks_are_visible(&mut self) {
        self.given_the_detail_is_open().await;
        for track in COLOR_TRACKS {
            assert!(
                self.panel.track_layout(track).await.is_some(),
                "Show {track:?}"
            );
        }
    }

    pub(super) async fn given_the_color_tracks_are_visible_at_narrow_width(&mut self) {
        self.given_the_color_tracks_are_visible().await;
        let layouts = self.when_i_resize_the_window(Window::Narrow).await;
        for (track, layout) in COLOR_TRACKS.into_iter().zip(layouts) {
            assert!(layout.is_some(), "Show {track:?} at narrow width");
        }
    }

    pub(super) async fn when_i_resize_the_window(
        &mut self,
        window: Window,
    ) -> [Option<TrackLayout>; 4] {
        self.panel.resize(window.viewport()).await;
        let [hue, saturation, lightness, alpha] = COLOR_TRACKS;
        [
            self.panel.track_layout(hue).await,
            self.panel.track_layout(saturation).await,
            self.panel.track_layout(lightness).await,
            self.panel.track_layout(alpha).await,
        ]
    }

    pub(super) fn then_the_color_tracks_are_vertical(&self, layouts: &[Option<TrackLayout>; 4]) {
        for (track, layout) in COLOR_TRACKS.into_iter().zip(layouts) {
            let layout = layout.as_ref().unwrap_or_else(|| panic!("Show {track:?}"));
            assert!(layout.vertical, "Show {track:?} as a vertical track");
        }
    }

    pub(super) fn then_the_color_tracks_fit_inside_the_panel(
        &self,
        layouts: &[Option<TrackLayout>; 4],
    ) {
        for (track, layout) in COLOR_TRACKS.into_iter().zip(layouts) {
            let layout = layout.as_ref().unwrap_or_else(|| panic!("Show {track:?}"));
            assert!(
                layout.within_panel,
                "Keep {track:?} inside both panel edges"
            );
        }
    }

    pub(super) async fn when_i_read_duration_ticks(&mut self) -> Vec<Option<String>> {
        let mut labels = Vec::with_capacity(MONTHS.len());
        for month in MONTHS {
            labels.push(self.panel.read(Readout::Month(month)).await);
        }
        labels
    }

    pub(super) fn then_each_even_month_is_labeled(&self, labels: &[Option<String>]) {
        assert_eq!(labels.len(), MONTHS.len(), "Read all even month labels");
        for (month, label) in MONTHS.into_iter().zip(labels) {
            assert_eq!(
                label.as_deref(),
                Some(month.to_string().as_str()),
                "Label month {month}"
            );
        }
    }

    pub(super) async fn when_i_set_the_maximum_temperature(
        &mut self,
    ) -> (Movement, Option<String>) {
        let temperature = self
            .when_i_move_the_thumb(changes::TEMPERATURE_MAXIMUM)
            .await;
        (temperature, self.panel.read(Readout::Duration).await)
    }

    pub(super) fn then_duration_stays_at_the_maximum(&self, result: &(Movement, Option<String>)) {
        self.then_the_readout_matches(changes::TEMPERATURE_MAXIMUM, &result.0);
        assert_eq!(
            result.1.as_deref(),
            Some(changes::DURATION_MAXIMUM.after),
            "Keep the duration at its maximum"
        );
    }

    pub(super) async fn when_i_set_the_maximum_lightness(&mut self) -> (Movement, Option<String>) {
        let lightness = self.when_i_move_the_thumb(changes::LIGHTNESS_MAXIMUM).await;
        (lightness, self.panel.read(Readout::Hex).await)
    }

    pub(super) fn then_the_color_readout_is_white(&self, result: &(Movement, Option<String>)) {
        self.then_the_readout_matches(changes::LIGHTNESS_MAXIMUM, &result.0);
        assert_eq!(
            result.1.as_deref(),
            Some(WHITE),
            "Show white in the color readout"
        );
    }

    pub(super) async fn given_the_latest_color_is_white(&mut self) {
        self.given_changes(&[changes::HUE_POSITION, changes::ALPHA_MAXIMUM])
            .await;
        self.given_the_thumb_is_ready(changes::LIGHTNESS_MAXIMUM)
            .await;
        let result = self.when_i_set_the_maximum_lightness().await;
        self.then_the_color_readout_is_white(&result);
    }

    pub(super) async fn when_i_copy_the_color(&mut self) -> (bool, Option<String>, Option<String>) {
        let activated = self.panel.activate(Command::CopyColor).await;
        (
            activated,
            self.panel.clipboard().await,
            self.panel.copy_confirmation().await,
        )
    }

    pub(super) fn then_the_clipboard_contains_white(
        &self,
        result: &(bool, Option<String>, Option<String>),
    ) {
        assert!(result.0, "Activate Copy color");
        assert_eq!(result.1.as_deref(), Some(WHITE), "Copy the latest color");
    }

    pub(super) fn then_i_see_a_copy_confirmation(
        &self,
        result: &(bool, Option<String>, Option<String>),
    ) {
        assert!(result.0, "Activate Copy color");
        assert_eq!(
            result.2.as_deref(),
            Some("Color copied to clipboard."),
            "Confirm the copy"
        );
    }

    pub(super) async fn given_the_tracks_are_locked(&mut self) {
        self.given_changes(&[changes::VOLUME_STEP]).await;
        self.given_command_works(Command::Options).await;
        assert_eq!(
            self.panel.options_are_open().await,
            Some(true),
            "Show the lock option"
        );
        self.given_command_works(Command::Disable).await;
        assert_eq!(
            self.panel.options_are_open().await,
            Some(false),
            "Close Options after locking"
        );
        self.given_starting_value(changes::LOCKED_VOLUME_POSITION)
            .await;
    }

    pub(super) async fn given_the_locked_tracks_rejected_focus(&mut self) {
        self.given_the_tracks_are_locked().await;
        for track in LOCKABLE_TRACKS {
            let focused = self.when_i_try_to_focus(track).await;
            self.then_the_track_rejects_focus(track, focused);
        }
    }

    pub(super) async fn given_locked_volume_rejected_pointer_input(&mut self) {
        self.given_the_locked_tracks_rejected_focus().await;
        let result = self
            .when_i_move_the_thumb(changes::LOCKED_VOLUME_POSITION)
            .await;
        self.then_the_readout_matches(changes::LOCKED_VOLUME_POSITION, &result);
    }

    pub(super) async fn when_i_try_to_focus(&mut self, track: Track) -> bool {
        self.panel.try_focus(track).await
    }

    pub(super) fn then_the_track_rejects_focus(&self, track: Track, focused: bool) {
        assert!(!focused, "Reject focus on the locked {track:?} track");
    }

    pub(super) async fn when_i_reset_the_example(&mut self) -> (bool, Option<String>) {
        let activated = self.panel.activate(Command::Reset).await;
        (activated, self.panel.read(Readout::Volume).await)
    }

    pub(super) fn then_the_default_volume_returns(&self, result: &(bool, Option<String>)) {
        assert!(result.0, "Activate Reset");
        assert_eq!(
            result.1.as_deref(),
            Some(changes::VOLUME_STEP.before),
            "Restore the default volume"
        );
    }

    pub(super) async fn given_the_speed_preview_is_visible(&mut self) {
        self.panel.show_speed_preview().await;
        self.given_starting_value(changes::PREVIEW_SPEED_STEP).await;
    }

    pub(super) async fn given_i_changed_the_preview_speed(&mut self) {
        self.given_the_speed_preview_is_visible().await;
        self.given_changes(&[changes::PREVIEW_SPEED_STEP]).await;
    }

    pub(super) async fn when_i_open_the_changed_speed_detail(
        &mut self,
    ) -> (bool, Option<String>, Option<String>) {
        let opened = self.panel.activate(Command::OpenDetail).await;
        (
            opened,
            self.panel.title().await,
            self.panel.read(Readout::Speed).await,
        )
    }

    pub(super) fn then_the_detail_shows_the_preview_speed(
        &self,
        result: (bool, Option<String>, Option<String>),
    ) {
        assert!(result.0, "Open Slider detail");
        self.then_the_slider_detail_opens(result.1);
        assert_eq!(
            result.2.as_deref(),
            Some(changes::PREVIEW_SPEED_STEP.after),
            "Keep the preview speed in detail"
        );
    }

    pub(super) async fn given_i_changed_the_detail_speed(&mut self) {
        self.given_i_changed_the_preview_speed().await;
        let result = self.when_i_open_the_changed_speed_detail().await;
        self.then_the_detail_shows_the_preview_speed(result);
        self.given_changes(&[changes::NEXT_DETAIL_SPEED_STEP]).await;
    }

    pub(super) async fn when_i_go_back_to_the_catalog(&mut self) -> (bool, Option<String>, bool) {
        let activated = self.panel.activate(Command::Back).await;
        (
            activated,
            self.panel.read(Readout::PreviewSpeed).await,
            self.panel.slider_card_has_focus().await,
        )
    }

    pub(super) fn then_the_preview_shows_the_detail_speed(
        &self,
        result: &(bool, Option<String>, bool),
    ) {
        assert!(result.0, "Return to the catalog");
        assert_eq!(
            result.1.as_deref(),
            Some(changes::NEXT_DETAIL_SPEED_STEP.after),
            "Keep the detail speed in the preview"
        );
    }

    pub(super) fn then_focus_returns_to_the_slider_card(
        &self,
        result: &(bool, Option<String>, bool),
    ) {
        assert!(result.0, "Return to the catalog");
        assert!(result.2, "Restore focus to the Slider card");
    }

    async fn given_command_works(&mut self, command: Command) {
        assert!(self.panel.activate(command).await, "Activate {command:?}");
        assert_eq!(
            self.panel.surface_error().await,
            None,
            "Complete {command:?}"
        );
    }

    fn then_the_slider_detail_opens(&self, title: Option<String>) {
        assert_eq!(title.as_deref(), Some("Slider"), "Show the Slider detail");
    }
}
