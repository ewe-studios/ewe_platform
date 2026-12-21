//! Gallery actions and observations in the language of the feature.

use std::time::Duration;

use ewe_specs::{Alias, AliasGenerator, CachedAlias};
use foundation_compact::rng::SysRng;
use ui_gallery::RefreshTrigger;

use crate::protocol::{
    BrowseObservation, BrowseRequest, Control, EmptyGallery, FolderBrowse, FolderLink,
    FolderNavigation, FolderObservation, GalleryProtocol, ImportBrowse, ImportObservation,
    LocalChangeObservation, MissingServerObservation, NamedImage, Navigation, NoticeAction,
    NoticeObservation, NoticeSource, OutageObservation, RefreshBrowse, RefreshObservation,
    RestoreBrowse, SeparateGalleries, ServerChange, ServerUpdate, SourceBadge, SourceBrowse,
    SourceFrame, SourceStep, UpdateObservation,
};

static GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

pub(crate) struct GalleryDsl<'a, D> {
    driver: &'a mut D,
    gallery: Alias,
    aliases: CachedAlias<SysRng>,
    images: [Alias; 3],
}

impl<'a, D: GalleryProtocol> GalleryDsl<'a, D> {
    pub(crate) fn new(driver: &'a mut D) -> Self {
        let aliases = CachedAlias::with_generator(GENERATOR.clone());
        Self {
            driver,
            gallery: aliases.identity("gallery"),
            images: ["coast", "forest", "dunes"].map(|role| aliases.identity(role)),
            aliases,
        }
    }

    pub(crate) async fn when_i_open_a_gallery_without_images(&mut self) -> EmptyGallery {
        self.driver.open_without_images(self.gallery.name()).await
    }

    pub(crate) async fn when_i_check_the_server(
        &mut self,
        trigger: RefreshTrigger,
        browse_during_check: bool,
    ) -> RefreshObservation {
        self.driver
            .refresh(RefreshBrowse {
                gallery: self.gallery.name().into(),
                trigger,
                images: vec!["Coast".into(), "Forest".into()],
                browse_during_check,
            })
            .await
    }

    pub(crate) async fn when_the_server_updates(
        &mut self,
        server: &[&str],
        local: &[&str],
        selection: NamedImage,
        change: ServerChange,
    ) -> UpdateObservation {
        self.driver
            .server_update(ServerUpdate {
                gallery: self.gallery.name().into(),
                server: server.iter().map(ToString::to_string).collect(),
                local: local.iter().map(ToString::to_string).collect(),
                selection,
                change,
            })
            .await
    }

    pub(crate) async fn when_the_gallery_cannot_sync(
        &mut self,
        recover: bool,
    ) -> OutageObservation {
        self.driver
            .server_outage(self.gallery.name(), recover)
            .await
    }

    pub(crate) async fn when_a_server_image_cannot_load(
        &mut self,
        reopen: bool,
    ) -> MissingServerObservation {
        self.driver
            .missing_server_image(self.gallery.name(), reopen)
            .await
    }

    pub(crate) async fn when_i_see_a_message(
        &mut self,
        source: NoticeSource,
        action: NoticeAction,
    ) -> NoticeObservation {
        self.driver
            .message(self.gallery.name(), source, action)
            .await
    }

    pub(crate) async fn when_i_return_to_a_changed_file(&mut self) -> LocalChangeObservation {
        self.driver.changed_local_picture(self.gallery.name()).await
    }

    pub(crate) async fn when_i_reopen_after_deleting_a_file(&mut self) -> [SourceFrame; 2] {
        self.driver.deleted_local_picture(self.gallery.name()).await
    }

    pub(crate) async fn when_i_open_a_gallery_with(&mut self, count: usize) -> BrowseObservation {
        self.browse(count, 0, None).await
    }

    pub(crate) async fn when_i_browse_from(
        &mut self,
        start: usize,
        control: Control,
        destination: usize,
    ) -> BrowseObservation {
        let action = Navigation {
            control,
            destination: self.images[destination].name().to_owned(),
        };
        self.browse(self.images.len(), start, Some(action)).await
    }

    async fn browse(
        &mut self,
        count: usize,
        start: usize,
        action: Option<Navigation>,
    ) -> BrowseObservation {
        self.driver
            .browse(BrowseRequest {
                gallery: self.gallery.name().to_owned(),
                images: self.images[..count]
                    .iter()
                    .map(|image| image.name().to_owned())
                    .collect(),
                start,
                action,
            })
            .await
    }

    pub(crate) fn then_image_is_current(&self, observation: &BrowseObservation, image: usize) {
        let name = self.images[image].name();
        assert_eq!(observation.layout.current, name);
        assert_eq!(observation.layout.selected_thumbnail, name);
    }

    pub(crate) async fn when_i_select_a_distant_thumbnail(&mut self) -> BrowseObservation {
        let images: Vec<_> = (0..12).map(|index| format!("photo-{index}")).collect();
        let destination = images.last().expect("a distant thumbnail").clone();
        self.driver
            .browse(BrowseRequest {
                gallery: self.gallery.name().to_owned(),
                start: 0,
                action: Some(Navigation {
                    control: Control::Thumbnail(images.len() - 1),
                    destination,
                }),
                images,
            })
            .await
    }

    pub(crate) async fn when_i_browse_both_sources(
        &mut self,
        server: &[&str],
        local: &[&str],
        reopen: bool,
        steps: Vec<SourceStep>,
    ) -> Vec<SourceFrame> {
        self.driver
            .browse_sources(SourceBrowse {
                gallery: self.gallery.name().to_owned(),
                server: server.iter().map(ToString::to_string).collect(),
                local: local.iter().map(ToString::to_string).collect(),
                reopen,
                steps,
            })
            .await
    }

    pub(crate) async fn when_i_return_after_a_server_update(
        &mut self,
        before: &[&str],
        after: &[&str],
        selection: &str,
        dark: bool,
    ) -> [SourceFrame; 2] {
        self.driver
            .reopen(RestoreBrowse {
                gallery: self.gallery.name().to_owned(),
                before: before.iter().map(ToString::to_string).collect(),
                after: after.iter().map(ToString::to_string).collect(),
                selection: NamedImage::server(selection),
                dark,
            })
            .await
    }

    pub(crate) async fn when_i_return_to_two_galleries(&mut self) -> [SourceFrame; 2] {
        self.driver
            .reopen_each(SeparateGalleries {
                first: self.gallery.name().to_owned(),
                second: self.aliases.identity("other-gallery").name().to_owned(),
                server: vec!["Coast".into(), "Forest".into()],
                first_selection: NamedImage::server("Forest"),
                second_selection: NamedImage::local("Dunes"),
            })
            .await
    }

    pub(crate) async fn when_i_pick_local_images(
        &mut self,
        existing: &[&str],
        offered: &[&str],
        invalid: &[&str],
        batches: &[&[&str]],
    ) -> ImportObservation {
        let names = |names: &[&str]| names.iter().map(ToString::to_string).collect();
        self.driver
            .import_files(ImportBrowse {
                gallery: self.gallery.name().to_owned(),
                existing: names(existing),
                offered: names(offered),
                invalid: names(invalid),
                batches: batches.iter().map(|batch| names(batch)).collect(),
            })
            .await
    }

    pub(crate) async fn when_i_add_a_folder(
        &mut self,
        depth: Option<u32>,
        existing: &[&str],
        files: Vec<String>,
        links: Vec<FolderLink>,
        during: Option<FolderNavigation>,
    ) -> FolderObservation {
        self.driver
            .scan_folder(FolderBrowse {
                gallery: self.gallery.name().to_owned(),
                depth,
                existing: existing.iter().map(ToString::to_string).collect(),
                files,
                links,
                during,
            })
            .await
    }
}

pub(crate) fn then_local_images_remain_in_order(observed: &ImportObservation, names: &[&str]) {
    let expected: Vec<_> = names.iter().map(|name| NamedImage::local(name)).collect();
    assert_eq!(observed.after.thumbnails, expected);
    assert_eq!(observed.after.current, observed.after.selected);
    if let Some(before) = &observed.before {
        assert_eq!(observed.after.current, before.current);
    }
}

pub(crate) fn image_at_folder_level(level: usize, filename: &str) -> String {
    format!("{}{filename}", "nested/".repeat(level))
}

pub(crate) fn then_i_see_the_images_in_order(frames: &[SourceFrame], expected: &[NamedImage]) {
    assert_eq!(frames.len(), expected.len(), "{frames:?}");
    for (frame, image) in frames.iter().zip(expected) {
        assert_eq!(&frame.current, image, "{frame:?}");
        assert_eq!(&frame.selected, image, "{frame:?}");
    }
}

pub(crate) fn then_i_see_the_source_badge(badge: &SourceBadge, label: &str, icon: &str) {
    assert_eq!(badge.label, label, "{badge:?}");
    assert_eq!(badge.icon, icon, "{badge:?}");
    assert!(badge.visible && badge.lower_right, "{badge:?}");
    let alpha = badge
        .background
        .strip_prefix("rgba(")
        .and_then(|color| color.strip_suffix(')'))
        .and_then(|color| color.rsplit_once(','))
        .and_then(|(_, alpha)| alpha.trim().parse::<f64>().ok());
    assert!(
        alpha.is_some_and(|alpha| alpha > 0.0 && alpha < 1.0),
        "{badge:?}"
    );
}

pub(crate) fn then_i_see_the_empty_gallery(observation: &EmptyGallery) {
    assert_eq!(observation.message, "No images available, load them");
    assert_eq!(
        observation.images, 0,
        "An empty gallery has no current image"
    );
}

pub(crate) fn then_i_see_the_gallery_layout(observation: &BrowseObservation) {
    let layout = &observation.layout;
    assert_eq!(layout.main_images, 1, "{layout:?}");
    assert_eq!(layout.thumbnail_count, 3, "{layout:?}");
    assert!(layout.main_width > layout.thumbnail_width, "{layout:?}");
    assert!(layout.previous_center < layout.main_center, "{layout:?}");
    assert!(layout.next_center > layout.main_center, "{layout:?}");
    assert!(layout.thumbnail_top >= layout.main_bottom, "{layout:?}");
    assert!(
        (0.0..1.0).contains(&layout.other_thumbnail_opacity),
        "{layout:?}"
    );
    assert!(layout.toolbar_top < layout.main_top, "{layout:?}");
    assert!(layout.sync_left < layout.theme_left, "{layout:?}");
    assert!(
        layout
            .control_size_difference
            .iter()
            .all(|difference| *difference < 1.0),
        "{layout:?}"
    );
}

pub(crate) fn then_i_see_a_forward_slide(observation: &BrowseObservation) {
    assert!(
        observation
            .motion
            .iter()
            .any(|frame| { frame.incoming_x > 1.0 && frame.outgoing_x < -1.0 }),
        "{:?}",
        observation.motion
    );
}

pub(crate) fn then_i_see_a_backward_slide(observation: &BrowseObservation) {
    assert!(
        observation
            .motion
            .iter()
            .any(|frame| { frame.incoming_x < -1.0 && frame.outgoing_x > 1.0 }),
        "{:?}",
        observation.motion
    );
}

pub(crate) fn then_i_see_no_slide(observation: &BrowseObservation) {
    assert!(observation.motion.is_empty(), "{:?}", observation.motion);
}

pub(crate) fn then_the_message_disappears(observed: &NoticeObservation, expected: &str) {
    assert_eq!(observed.text, expected);
    assert!(!observed.visible_after);
    assert_eq!(observed.after, observed.before);
}

pub(crate) fn then_the_message_disappears_after_two_to_three_seconds(
    observed: &NoticeObservation,
    expected: &str,
) {
    then_the_message_disappears(observed, expected);
    assert!(
        (Duration::from_secs(2)..=Duration::from_secs(3)).contains(&observed.elapsed),
        "The message remained visible for {:?}",
        observed.elapsed,
    );
}

pub(crate) fn then_previous_is_disabled(observation: &BrowseObservation) {
    assert!(observation.layout.previous_disabled);
    assert!(observation.layout.previous_opacity < 1.0);
}

pub(crate) fn then_next_is_disabled(observation: &BrowseObservation) {
    assert!(observation.layout.next_disabled);
    assert!(observation.layout.next_opacity < 1.0);
}
