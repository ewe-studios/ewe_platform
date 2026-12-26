use super::{
    dsl::{
        ImageDsl,
        Input::{Keyboard, Pointer},
    },
    protocol::{
        Control::{Back, Open},
        ImagePanel, Viewport,
    },
};

pub(super) struct ImageSpec<'a, D> {
    image: ImageDsl<'a, D>,
}

impl<'a, D: ImagePanel> ImageSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            image: ImageDsl::new(panel),
        }
    }

    pub(super) async fn filtering_components_keeps_the_image_card_and_hides_button(&mut self) {
        self.image.given_the_gallery_shows_button().await;
        self.image.when_i_filter_for_image().await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_gallery_shows_image_and_hides_button()
            .await;
    }

    pub(super) async fn gallery_preview_displays_the_remote_svg_asset(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image.then_the_preview_shows_the_remote_svg().await;
    }

    pub(super) async fn wide_detail_explains_the_remote_svg_example(&mut self) {
        self.image.given_the_detail_is_open().await;
        self.image.when_i_resize(Viewport::Wide).await;
        self.image.then_the_vector_explains_the_remote_svg().await;
    }

    pub(super) async fn narrow_detail_explains_the_remote_svg_example(&mut self) {
        self.image.given_the_detail_is_open().await;
        self.image.when_i_resize(Viewport::Narrow).await;
        self.image.then_the_vector_explains_the_remote_svg().await;
    }

    pub(super) async fn pointer_open_displays_the_remote_svg_example(&mut self) {
        self.image.given_the_gallery_is_filtered().await;
        self.image.when_i_use(Pointer(Open)).await;
        self.image.then_the_vector_explains_the_remote_svg().await;
    }

    pub(super) async fn back_restores_search_focus_and_the_preview_asset(&mut self) {
        self.image.given_the_detail_is_open().await;
        self.image.when_i_use(Keyboard(Back)).await;
        self.image.then_the_input_is_accepted();
        self.image
            .then_the_gallery_restores_focus_and_search()
            .await;
        self.image.then_the_preview_shows_the_remote_svg().await;
    }
}
