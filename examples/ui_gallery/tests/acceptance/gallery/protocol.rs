//! The observable Gallery state that a host driver returns.

use serde::Deserialize;

pub(crate) struct EmptyGallery {
    pub(crate) message: String,
    pub(crate) images: usize,
}

#[derive(Clone, Copy)]
pub(crate) enum Control {
    Next,
    Previous,
    Thumbnail(usize),
}

pub(crate) struct Navigation {
    pub(crate) control: Control,
    pub(crate) destination: String,
}

pub(crate) struct BrowseRequest {
    pub(crate) gallery: String,
    pub(crate) images: Vec<String>,
    pub(crate) start: usize,
    pub(crate) action: Option<Navigation>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Layout {
    pub(crate) current: String,
    pub(crate) main_images: usize,
    pub(crate) main_width: f64,
    pub(crate) main_top: f64,
    pub(crate) main_bottom: f64,
    pub(crate) previous_center: f64,
    pub(crate) next_center: f64,
    pub(crate) main_center: f64,
    pub(crate) thumbnail_count: usize,
    pub(crate) thumbnail_top: f64,
    pub(crate) thumbnail_width: f64,
    pub(crate) other_thumbnail_opacity: f64,
    pub(crate) previous_disabled: bool,
    pub(crate) next_disabled: bool,
    pub(crate) previous_opacity: f64,
    pub(crate) next_opacity: f64,
    pub(crate) selected_thumbnail: String,
    pub(crate) toolbar_top: f64,
    pub(crate) sync_left: f64,
    pub(crate) theme_left: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MotionFrame {
    pub(crate) incoming_x: f64,
    pub(crate) outgoing_x: f64,
}

pub(crate) struct BrowseObservation {
    pub(crate) layout: Layout,
    pub(crate) motion: Vec<MotionFrame>,
}

pub(crate) trait GalleryProtocol {
    async fn open_without_images(&mut self, gallery: &str) -> EmptyGallery;
    async fn browse(&mut self, request: BrowseRequest) -> BrowseObservation;
}
