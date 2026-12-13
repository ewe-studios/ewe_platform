//! The shared executable Gallery scenarios.

use ewe_specs::{scenario, specification, AsyncFixture};

use crate::{
    dsl::{self, GalleryDsl},
    protocol::{Control, GalleryProtocol},
};

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) struct GallerySpec<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = gallery_cases, async_fixture)]
impl<'a, F> GallerySpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: GalleryProtocol,
{
    pub(crate) fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_a_gallery_without_images(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_open_a_gallery_without_images().await;
        dsl::then_i_see_the_empty_gallery(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_gallery(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_open_a_gallery_with(3).await;
        dsl::then_i_see_the_gallery_layout(&observed);
        gallery.then_image_is_current(&observed, 0);
    }

    #[scenario]
    #[valtron::test]
    pub async fn move_to_the_next_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_browse_from(0, Control::Next, 1).await;
        gallery.then_image_is_current(&observed, 1);
        dsl::then_i_see_a_forward_slide(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn move_to_the_previous_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_browse_from(1, Control::Previous, 0).await;
        gallery.then_image_is_current(&observed, 0);
        dsl::then_i_see_a_backward_slide(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn select_an_image_by_its_thumbnail(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_from(0, Control::Thumbnail(2), 2)
            .await;
        gallery.then_image_is_current(&observed, 2);
        dsl::then_i_see_a_forward_slide(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn select_an_earlier_image_by_its_thumbnail(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_from(2, Control::Thumbnail(0), 0)
            .await;
        gallery.then_image_is_current(&observed, 0);
        dsl::then_i_see_a_backward_slide(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn select_the_current_thumbnail_again(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_from(1, Control::Thumbnail(1), 1)
            .await;
        gallery.then_image_is_current(&observed, 1);
        dsl::then_i_see_no_slide(&observed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn previous_is_unavailable_at_the_first_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_browse_from(0, Control::Previous, 0).await;
        dsl::then_previous_is_disabled(&observed);
        gallery.then_image_is_current(&observed, 0);
    }

    #[scenario]
    #[valtron::test]
    pub async fn next_is_unavailable_at_the_last_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_browse_from(2, Control::Next, 2).await;
        dsl::then_next_is_disabled(&observed);
        gallery.then_image_is_current(&observed, 2);
    }

    #[scenario]
    #[valtron::test]
    pub async fn both_arrows_are_unavailable_for_a_single_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_open_a_gallery_with(1).await;
        dsl::then_previous_is_disabled(&observed);
        dsl::then_next_is_disabled(&observed);
        gallery.then_image_is_current(&observed, 0);
    }
}

pub(crate) use gallery_cases as registered_gallery_cases;
