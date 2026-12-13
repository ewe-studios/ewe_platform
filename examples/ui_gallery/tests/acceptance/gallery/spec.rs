//! The shared executable Gallery scenarios.

use ewe_specs::{scenario, specification, AsyncFixture};
use ui_gallery::Theme;

use crate::{
    dsl::{self, GalleryDsl},
    protocol::{
        Control, FolderLink, FolderNavigation, GalleryProtocol, NamedImage, SourceAction,
        SourceStep,
    },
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

    #[scenario]
    #[valtron::test]
    pub async fn change_the_theme_with_the_crescent(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_browse_both_sources(
                &["Coast", "Forest"],
                &[],
                false,
                vec![SourceStep::new(
                    SourceAction::ChangeTheme,
                    NamedImage::server("Coast"),
                )],
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Coast"), NamedImage::server("Coast")],
        );
        assert_eq!(observed[0].theme, Theme::Light);
        assert_eq!(observed[1].theme, Theme::Dark);
    }

    #[scenario]
    #[valtron::test]
    pub async fn restore_the_same_image_after_its_position_changes(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_return_after_a_server_update(
                &["Coast", "Forest", "Dunes"],
                &["Forest", "Dunes", "Coast"],
                "Forest",
                true,
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Forest"), NamedImage::server("Forest")],
        );
        assert_eq!(observed[0].position, "2 of 3");
        assert_eq!(observed[1].position, "1 of 3");
        assert_eq!(observed[1].theme, Theme::Dark);
    }

    #[scenario]
    #[valtron::test]
    pub async fn restore_the_previous_position_when_the_image_is_gone(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_return_after_a_server_update(
                &["Coast", "Forest", "Dunes"],
                &["Coast", "Dunes"],
                "Forest",
                false,
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Forest"), NamedImage::server("Dunes")],
        );
        assert_eq!(observed[0].position, "2 of 3");
        assert_eq!(observed[1].position, "2 of 2");
    }

    #[scenario]
    #[valtron::test]
    pub async fn restore_the_first_image_when_the_previous_position_is_gone(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_return_after_a_server_update(
                &["Coast", "Forest", "Dunes"],
                &["Coast", "Forest"],
                "Dunes",
                false,
            )
            .await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Dunes"), NamedImage::server("Coast")],
        );
        assert_eq!(observed[0].position, "3 of 3");
        assert_eq!(observed[1].position, "1 of 2");
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_my_place_in_each_gallery(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_return_to_two_galleries().await;
        dsl::then_i_see_the_images_in_order(
            &observed,
            &[NamedImage::server("Forest"), NamedImage::local("Dunes")],
        );
        assert_eq!(observed[0].position, "2 of 2");
        assert_eq!(observed[1].position, "3 of 3");
    }

    #[scenario]
    #[valtron::test]
    pub async fn add_several_selected_images(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_pick_local_images(
                &["Dunes"],
                &["Cliff", "Beach", "Canyon"],
                &[],
                &[&["Cliff", "Beach"]],
            )
            .await;
        dsl::then_local_images_remain_in_order(&observed, &["Dunes", "Cliff", "Beach"]);
        assert_eq!(observed.after.current, NamedImage::local("Dunes"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn exclude_a_selected_local_file_that_cannot_load(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_pick_local_images(
                &[],
                &["Cliff", "Damaged"],
                &["Damaged"],
                &[&["Cliff", "Damaged"]],
            )
            .await;
        dsl::then_local_images_remain_in_order(&observed, &["Cliff"]);
        assert_eq!(observed.message.as_deref(), Some("Unable to load Damaged"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn select_the_same_local_file_again(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_pick_local_images(&["Dunes"], &[], &[], &[&["Dunes"]])
            .await;
        dsl::then_local_images_remain_in_order(&observed, &["Dunes"]);
        assert_eq!(observed.after.current, NamedImage::local("Dunes"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn add_the_first_image_to_an_empty_gallery(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_pick_local_images(&[], &["Dunes"], &[], &[&["Dunes"]])
            .await;
        dsl::then_i_see_the_empty_gallery(observed.empty.as_ref().expect("the Gallery was empty"));
        dsl::then_local_images_remain_in_order(&observed, &["Dunes"]);
        assert_eq!(observed.after.current, NamedImage::local("Dunes"));
        dsl::then_i_see_the_source_badge(&observed.after.badge, "Local image", "#folder-icon");
    }

    #[scenario]
    #[valtron::test]
    pub async fn append_each_local_batch_in_the_order_received(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_pick_local_images(
                &["Dunes"],
                &["Cliff", "Beach", "Lake"],
                &[],
                &[&["Cliff", "Beach"], &["Lake"]],
            )
            .await;
        dsl::then_local_images_remain_in_order(&observed, &["Dunes", "Cliff", "Beach", "Lake"]);
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_browsing_during_a_folder_scan(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_add_a_folder(
                None,
                &["Dunes", "Lake"],
                vec!["Dunes.jpg".into(), "Lake.jpg".into(), "Cliff.jpg".into()],
                vec![],
                Some(FolderNavigation {
                    delayed_file: "Cliff.jpg".into(),
                    selection: NamedImage::local("Lake"),
                }),
            )
            .await;
        let during = observed
            .during
            .expect("the scan is active during navigation");
        assert_eq!(
            during.thumbnails,
            [NamedImage::local("Dunes"), NamedImage::local("Lake")]
        );
        assert_eq!(during.current, NamedImage::local("Lake"));
        assert_eq!(
            observed.after.thumbnails,
            [
                NamedImage::local("Dunes"),
                NamedImage::local("Lake"),
                NamedImage::local("Cliff"),
            ],
        );
        assert_eq!(observed.after.current, during.current);
        assert_eq!(observed.after.selected, during.current);
    }

    #[scenario]
    #[valtron::test]
    pub async fn apply_the_default_depth_limit_for_a_folder_scan(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_add_a_folder(
                None,
                &[],
                vec![
                    dsl::image_at_folder_level(15, "Cliff.jpg"),
                    dsl::image_at_folder_level(16, "Beach.jpg"),
                ],
                vec![],
                None,
            )
            .await;
        assert_eq!(observed.after.thumbnails, [NamedImage::local("Cliff")]);
    }

    #[scenario]
    #[valtron::test]
    pub async fn apply_a_different_depth_limit_for_a_folder_scan(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_add_a_folder(
                Some(2),
                &[],
                vec![
                    dsl::image_at_folder_level(2, "Cliff.jpg"),
                    dsl::image_at_folder_level(3, "Beach.jpg"),
                ],
                vec![],
                None,
            )
            .await;
        assert_eq!(observed.after.thumbnails, [NamedImage::local("Cliff")]);
    }

    #[scenario]
    #[valtron::test]
    pub async fn skip_symbolic_links_hidden_names_and_existing_images(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_add_a_folder(
                None,
                &["Dunes"],
                vec![
                    "Dunes.jpg".into(),
                    "Cliff.jpg".into(),
                    ".Secret.jpg".into(),
                    ".private/Hidden.jpg".into(),
                ],
                vec![
                    FolderLink {
                        name: "Linked.jpg",
                        target: "Cliff.jpg",
                    },
                    FolderLink {
                        name: "loop",
                        target: ".",
                    },
                ],
                None,
            )
            .await;
        assert_eq!(
            observed.after.thumbnails,
            [NamedImage::local("Dunes"), NamedImage::local("Cliff")],
        );
    }
}

pub(crate) use gallery_cases as registered_gallery_cases;
