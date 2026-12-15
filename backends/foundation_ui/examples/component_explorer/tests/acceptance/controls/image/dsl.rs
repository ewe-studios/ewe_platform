use super::protocol::{Control, ImagePanel, Viewport};

#[derive(Clone, Copy)]
pub(super) enum Input {
    Keyboard(Control),
    Pointer(Control),
}

#[derive(Clone, Copy)]
pub(super) enum ChartState {
    Visits,
    VisitsUnavailable,
    Trend,
    TrendUnavailable,
    Shares,
}

impl ChartState {
    fn position(self) -> &'static str {
        match self {
            Self::Visits | Self::VisitsUnavailable => "Image 1 of 3",
            Self::Trend | Self::TrendUnavailable => "Image 2 of 3",
            Self::Shares => "Image 3 of 3",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Visits => "Visits by day. Monday 4, Tuesday 7, Wednesday 5.",
            Self::VisitsUnavailable => {
                "Image unavailable. Visits by day. Monday 4, Tuesday 7, Wednesday 5."
            }
            Self::Trend => "An upward trend across five days.",
            Self::TrendUnavailable => "Image unavailable. An upward trend across five days.",
            Self::Shares => "Three stacked bars compare the two traffic sources.",
        }
    }
}

pub(super) struct ImageDsl<'a, D> {
    panel: &'a mut D,
    accepted: Option<bool>,
}

impl<'a, D: ImagePanel> ImageDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            accepted: None,
        }
    }

    pub(super) async fn given_the_gallery_shows_button(&mut self) {
        assert!(self.panel.gallery().await.button_visible);
    }

    pub(super) async fn given_the_gallery_is_filtered(&mut self) {
        assert!(
            self.panel.filter_for_image().await,
            "Focus the gallery search"
        );
    }

    pub(super) async fn given_i_used(&mut self, inputs: &[Input]) {
        for &input in inputs {
            if let Some(accepted) = self.apply(input).await {
                assert!(accepted, "Accept the setup input");
            }
        }
    }

    pub(super) async fn given_the_detail_is_open(&mut self, inputs: &[Input]) {
        self.given_the_gallery_is_filtered().await;
        self.given_i_used(&[Input::Keyboard(Control::Open)]).await;
        self.given_i_used(inputs).await;
    }

    pub(super) async fn when_i_filter_for_image(&mut self) {
        self.accepted = Some(self.panel.filter_for_image().await);
    }

    pub(super) async fn when_i_use(&mut self, input: Input) {
        self.accepted = self.apply(input).await;
    }

    pub(super) async fn when_i_resize(&mut self, viewport: Viewport) {
        self.panel.resize(viewport).await;
    }

    pub(super) fn then_the_input_is_accepted(&self) {
        assert_eq!(self.accepted, Some(true));
    }

    pub(super) fn then_the_input_is_rejected(&self) {
        assert_eq!(self.accepted, Some(false));
    }

    pub(super) async fn then_the_chart_shows(&mut self, expected: ChartState) {
        let chart = self.panel.chart().await;
        assert_eq!(chart.position.as_deref(), Some(expected.position()));
        assert_eq!(chart.description.as_deref(), Some(expected.description()));
    }

    pub(super) async fn then_the_vector_explains_the_local_example(&mut self) {
        let vector = self.panel.vector().await;
        assert_eq!(vector.title.as_deref(), Some("Remote SVG"));
        assert!(vector
            .help
            .expect("Show help for the vector")
            .contains("local"));
    }

    pub(super) async fn then_the_gallery_shows_image_and_hides_button(&mut self) {
        let gallery = self.panel.gallery().await;
        assert!(gallery.image_visible);
        assert!(!gallery.button_visible);
    }

    pub(super) async fn then_the_preview_describes(&mut self, expected: ChartState) {
        assert_eq!(
            self.panel.gallery().await.description.as_deref(),
            Some(expected.description())
        );
    }

    pub(super) async fn then_the_gallery_restores_focus_and_search(&mut self) {
        let gallery = self.panel.gallery().await;
        assert_eq!(gallery.focus.as_deref(), Some("Image"));
        assert_eq!(gallery.filter.as_deref(), Some("image"));
    }

    async fn apply(&mut self, input: Input) -> Option<bool> {
        match input {
            Input::Keyboard(control) => Some(self.panel.press(control).await),
            Input::Pointer(control) => {
                self.panel.click(control).await;
                None
            }
        }
    }
}
