use super::protocol::{Control, ImagePanel, Viewport};

#[derive(Clone, Copy)]
pub(super) enum Input {
    Keyboard(Control),
    Pointer(Control),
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

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.given_the_gallery_is_filtered().await;
        self.when_i_use(Input::Keyboard(Control::Open)).await;
        self.then_the_input_is_accepted();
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

    pub(super) async fn then_the_vector_explains_the_remote_svg(&mut self) {
        let vector = self.panel.vector().await;
        assert_eq!(vector.title.as_deref(), Some("Remote SVG"));
        assert_eq!(
            vector.help.as_deref(),
            Some("Loads and renders an SVG from a remote URL.")
        );
        assert_eq!(vector.source.as_deref(), Some("/explorer-media/sdk.svg"));
    }

    pub(super) async fn then_the_gallery_shows_image_and_hides_button(&mut self) {
        let gallery = self.panel.gallery().await;
        assert!(gallery.image_visible);
        assert!(!gallery.button_visible);
    }

    pub(super) async fn then_the_preview_shows_the_remote_svg(&mut self) {
        assert_eq!(
            self.panel.gallery().await.source.as_deref(),
            Some("/explorer-media/sdk.svg")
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
