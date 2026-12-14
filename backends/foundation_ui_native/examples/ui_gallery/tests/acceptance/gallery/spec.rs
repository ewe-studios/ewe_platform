//! The shared executable Gallery scenarios.

use ewe_specs::{scenario, specification, AsyncFixture};
use ui_gallery::{RefreshTrigger, Theme};

use crate::{
    dsl::{self, GalleryDsl},
    protocol::{
        Control, FolderLink, FolderNavigation, GalleryProtocol, NamedImage, NoticeAction,
        NoticeSource, ServerChange, SourceAction, SourceStep,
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
    pub async fn rapid_thumbnail_clicks_keep_the_last_image_after_reload(&mut self) {
        self.fixture
            .protocol_driver()
            .select_rapidly_and_reopen()
            .await;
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
    pub async fn arrows_reveal_the_selected_thumbnail_in_a_narrow_window(&mut self) {
        self.fixture
            .protocol_driver()
            .follow_selection_with_arrows(420, 760)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn arrows_reveal_the_selected_thumbnail_in_a_wide_window(&mut self) {
        self.fixture
            .protocol_driver()
            .follow_selection_with_arrows(1440, 960)
            .await;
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
        dsl::then_i_see_the_source_badge(&observed[0].badge, "Server image", "cloud");
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "folder");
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
        dsl::then_i_see_the_source_badge(&observed[0].badge, "Server image", "cloud");
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "folder");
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
        dsl::then_i_see_the_source_badge(&observed[1].badge, "Local image", "folder");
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
    pub async fn refresh_when_the_gallery_opens(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_check_the_server(RefreshTrigger::Open, true)
            .await;
        assert_eq!(observed.snapshot_checks, 1);
        assert!(observed.pulsed && observed.steady_after);
        assert_eq!(observed.during.current, NamedImage::server("Forest"));
        assert_eq!(observed.after.current, observed.during.current);
    }

    #[scenario]
    #[valtron::test]
    pub async fn refresh_every_fifteen_minutes(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_check_the_server(RefreshTrigger::Scheduled, false)
            .await;
        assert_eq!(observed.snapshot_checks, 1);
        assert!(observed.pulsed);
    }

    #[scenario]
    #[valtron::test]
    pub async fn request_a_refresh_from_the_sync_ring(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_check_the_server(RefreshTrigger::Manual, true)
            .await;
        assert_eq!(observed.snapshot_checks, 1);
        assert!(observed.pulsed);
        assert_eq!(observed.during.current, NamedImage::server("Forest"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn replace_the_server_image_group(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_the_server_updates(
                &["Coast", "Forest"],
                &["Dunes"],
                NamedImage::server("Forest"),
                ServerChange::Order {
                    names: vec!["Forest".into(), "Canyon".into()],
                    held_image: "Canyon".into(),
                },
            )
            .await;
        assert_eq!(observed.before.thumbnails, observed.during.thumbnails);
        assert_eq!(
            observed.after.thumbnails,
            [
                NamedImage::server("Forest"),
                NamedImage::server("Canyon"),
                NamedImage::local("Dunes")
            ],
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_the_selected_thumbnail_when_the_server_group_grows(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let dunes = NamedImage::local("Dunes");
        let observed = gallery
            .when_the_server_updates(
                &["Coast"],
                &["Dunes"],
                NamedImage::local("Dunes"),
                ServerChange::Order {
                    names: vec!["Coast".into(), "Forest".into()],
                    held_image: "Forest".into(),
                },
            )
            .await;
        assert_eq!(observed.before.position, "2 of 2");
        assert_eq!(observed.after.position, "3 of 3");
        assert_eq!(observed.after.current, dunes);
        assert_eq!(observed.after.selected, dunes);
        assert_eq!(observed.pixels[0], observed.pixels[2]);
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_a_server_copy_visible_while_its_replacement_arrives(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_the_server_updates(
                &["Coast", "Forest"],
                &[],
                NamedImage::server("Coast"),
                ServerChange::Picture {
                    name: "Coast".into(),
                },
            )
            .await;
        assert_eq!(observed.during.current, NamedImage::server("Coast"));
        assert_eq!(observed.after.current, observed.during.current);
        assert_eq!(observed.pixels[0], observed.pixels[1]);
        assert_ne!(observed.pixels[1], observed.pixels[2]);
        assert_eq!(observed.image_downloads, 1);
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_an_unchanged_server_copy_visible(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_the_server_updates(
                &["Coast", "Forest"],
                &[],
                NamedImage::server("Coast"),
                ServerChange::Unchanged,
            )
            .await;
        assert_eq!(observed.during.current, NamedImage::server("Coast"));
        assert_eq!(observed.after.current, observed.during.current);
        assert_eq!(observed.pixels[0], observed.pixels[1]);
        assert_eq!(observed.pixels[1], observed.pixels[2]);
        assert_eq!(observed.image_downloads, 0);
    }

    #[scenario]
    #[valtron::test]
    pub async fn see_that_new_server_images_are_available(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let seen = gallery
            .when_i_see_a_message(NoticeSource::NewImages, NoticeAction::Browse)
            .await;
        assert_eq!(seen.text, "New Server images are available");
        assert!(seen.visible_after);
        assert_eq!(seen.before, NamedImage::server("Coast"));
        assert_eq!(seen.after, NamedImage::server("Forest"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn continue_browsing_during_a_server_outage(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_the_gallery_cannot_sync(false).await;
        assert_eq!(observed.message, "unable to sync with server, retry later");
        assert!(observed.ring_unlit);
        assert!(!observed.recovered);
        assert_eq!(observed.during.current, NamedImage::local("Dunes"));
        assert_eq!(
            observed.during.thumbnails,
            [
                NamedImage::server("Coast"),
                NamedImage::server("Forest"),
                NamedImage::local("Dunes")
            ],
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn recover_through_an_automatic_retry(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_the_gallery_cannot_sync(true).await;
        assert!(observed.recovered);
        assert_eq!(observed.snapshot_checks, 2);
        assert_eq!(observed.after.current, NamedImage::local("Dunes"));
        assert_eq!(observed.during.thumbnails, observed.after.thumbnails);
    }

    #[scenario]
    #[valtron::test]
    pub async fn hide_a_server_image_that_still_cannot_load(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_a_server_image_cannot_load(false).await;
        assert_eq!(observed.failed_attempts, 3);
        assert_eq!(observed.new_attempts, 0);
        assert_eq!(observed.after.current, NamedImage::local("Dunes"));
        assert_eq!(
            observed.after.thumbnails,
            [
                NamedImage::server("Coast"),
                NamedImage::server("Canyon"),
                NamedImage::local("Dunes")
            ],
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn try_a_hidden_server_image_again_on_reopen(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_a_server_image_cannot_load(true).await;
        assert!(!observed
            .before
            .thumbnails
            .contains(&NamedImage::server("Forest")));
        assert_eq!(observed.new_attempts, 1);
        assert_eq!(
            observed.after.thumbnails,
            [
                NamedImage::server("Coast"),
                NamedImage::server("Forest"),
                NamedImage::server("Canyon"),
                NamedImage::local("Dunes")
            ],
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn dismiss_a_message_by_selecting_it(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_see_a_message(NoticeSource::NewImages, NoticeAction::Dismiss)
            .await;
        dsl::then_the_message_disappears(&observed, "New Server images are available");
    }

    #[scenario]
    #[valtron::test]
    pub async fn dismiss_a_sync_failure_message_by_selecting_it(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_see_a_message(NoticeSource::Outage, NoticeAction::Dismiss)
            .await;
        dsl::then_the_message_disappears(&observed, "unable to sync with server, retry later");
    }

    #[scenario]
    #[valtron::test]
    pub async fn let_a_message_disappear_on_its_own(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_see_a_message(NoticeSource::NewImages, NoticeAction::Wait)
            .await;
        dsl::then_the_message_disappears_after_two_to_three_seconds(
            &observed,
            "New Server images are available",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn let_a_sync_failure_message_disappear(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery
            .when_i_see_a_message(NoticeSource::Outage, NoticeAction::Wait)
            .await;
        dsl::then_the_message_disappears_after_two_to_three_seconds(
            &observed,
            "unable to sync with server, retry later",
        );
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
        dsl::then_i_see_the_source_badge(&observed.after.badge, "Local image", "folder");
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
    #[scenario]
    #[valtron::test]
    pub async fn show_a_changed_local_picture_when_i_return_to_it(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let observed = gallery.when_i_return_to_a_changed_file().await;
        assert_eq!(observed.before.current, NamedImage::local("Dunes"));
        assert_eq!(observed.after.current, observed.before.current);
        assert_eq!(observed.after.selected, observed.before.selected);
        assert_eq!(observed.after.position, observed.before.position);
        assert!(observed.same_thumbnail);
        assert_ne!(observed.before_pixels, observed.after_pixels);
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_gallery_after_deleting_its_selected_local_file(&mut self) {
        let mut gallery = GalleryDsl::new(self.fixture.protocol_driver());
        let [before, after] = gallery.when_i_reopen_after_deleting_a_file().await;
        assert_eq!(before.current, NamedImage::local("Dunes"));
        assert_eq!(after.current, NamedImage::local("Cliff"));
        assert_eq!(before.position, "2 of 3");
        assert_eq!(after.position, "2 of 2");
        assert_eq!(
            after.thumbnails,
            [NamedImage::server("Coast"), NamedImage::local("Cliff")]
        );
    }
}

pub(crate) use gallery_cases as registered_gallery_cases;
