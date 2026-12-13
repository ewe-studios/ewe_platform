//! The shared executable Gallery scenarios.

use ewe_specs::{scenario, specification, AsyncFixture};
use ui_gallery::Theme;

use crate::{
    dsl::{self, GalleryDsl},
    protocol::{Control, GalleryProtocol, NamedImage, SourceAction, SourceStep},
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

    #[scenario]
    #[valtron::test]
    pub async fn select_an_image_beyond_the_first_visible_thumbnails(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_select_a_distant_thumbnail().await;
        assert!(observed.scrolled_to_thumbnail);
        assert_eq!(observed.layout.current, "photo-11");
        assert_eq!(observed.layout.selected_thumbnail, "photo-11");
    }

    #[scenario]
    #[valtron::test]
    pub async fn browse_server_images_before_local_images(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &["Coast", "Forest"],
                &["Dunes", "Lake"],
                false,
                vec![
                    SourceStep::new(SourceAction::Next, NamedImage::server("Forest")),
                    SourceStep::new(SourceAction::Next, NamedImage::local("Dunes")),
                    SourceStep::new(SourceAction::Next, NamedImage::local("Lake")),
                ],
            )
            .await;
        let expected = [
            NamedImage::server("Coast"),
            NamedImage::server("Forest"),
            NamedImage::local("Dunes"),
            NamedImage::local("Lake"),
        ];
        dsl::then_i_see_the_images_in_order(&observed, &expected);
        assert_eq!(observed[0].thumbnails, expected);
    }

    #[scenario]
    #[valtron::test]
    pub async fn cross_the_server_and_local_boundary_in_both_directions(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &["Forest"],
                &["Dunes"],
                false,
                vec![
                    SourceStep::new(SourceAction::Next, NamedImage::local("Dunes")),
                    SourceStep::new(SourceAction::Previous, NamedImage::server("Forest")),
                ],
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[
                NamedImage::server("Forest"),
                NamedImage::local("Dunes"),
                NamedImage::server("Forest"),
            ],
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_server_and_local_images_with_the_same_filename(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &["Coast"],
                &["Coast"],
                false,
                vec![SourceStep::new(
                    SourceAction::Next,
                    NamedImage::local("Coast"),
                )],
            )
            .await;
        let expected = [NamedImage::server("Coast"), NamedImage::local("Coast")];
        dsl::then_i_see_the_images_in_order(&observed, &expected);
        assert_eq!(observed[0].thumbnails, expected);
        dsl::then_i_see_the_source_badge(&observed[0].badge, "Server image", "#cloud-icon");
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "#folder-icon");
    }

    #[scenario]
    #[valtron::test]
    pub async fn recognise_the_source_of_an_image(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &["Coast"],
                &["Dunes"],
                true,
                vec![SourceStep::new(
                    SourceAction::Select(NamedImage::local("Dunes")),
                    NamedImage::local("Dunes"),
                )],
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Coast"), NamedImage::local("Dunes")],
        );
        dsl::then_i_see_the_source_badge(&observed[0].badge, "Server image", "#cloud-icon");
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "#folder-icon");
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_source_badge_after_a_theme_change(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &[],
                &["Dunes"],
                false,
                vec![SourceStep::new(
                    SourceAction::ChangeTheme,
                    NamedImage::local("Dunes"),
                )],
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::local("Dunes"), NamedImage::local("Dunes")],
        );
        assert_eq!(observed[0].theme, Theme::Light);
        assert_eq!(observed[1].theme, Theme::Dark);
        assert_eq!(observed[1].badge.background, "rgba(26, 19, 31, 0.76)");
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "#folder-icon");
    }
}

pub(crate) use gallery_cases as registered_gallery_cases;
