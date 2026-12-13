//! Gallery actions and observations in the language of the feature.

use ewe_specs::Alias;

use crate::protocol::{
    BrowseObservation, BrowseRequest, Control, EmptyGallery, GalleryProtocol, Navigation,
};

pub(crate) struct GalleryDsl<'a, D> {
    driver: &'a mut D,
    gallery: Alias,
    images: [Alias; 3],
}

impl<'a, D: GalleryProtocol> GalleryDsl<'a, D> {
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            gallery: Alias::new("gallery"),
            images: ["coast", "forest", "dunes"].map(Alias::new),
        }
    }

    pub(crate) async fn when_i_open_a_gallery_without_images(&mut self) -> EmptyGallery {
        self.driver.open_without_images(self.gallery.name()).await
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

pub(crate) fn then_previous_is_disabled(observation: &BrowseObservation) {
    assert!(observation.layout.previous_disabled);
    assert!(observation.layout.previous_opacity < 1.0);
}

pub(crate) fn then_next_is_disabled(observation: &BrowseObservation) {
    assert!(observation.layout.next_disabled);
    assert!(observation.layout.next_opacity < 1.0);
}
