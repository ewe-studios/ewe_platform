//! The observable Gallery state that a host driver returns.

use serde::Deserialize;
use ui_gallery::{ImageOrigin, Theme};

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
    pub(crate) scrolled_to_thumbnail: bool,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct NamedImage {
    pub(crate) name: String,
    pub(crate) origin: ImageOrigin,
}

impl NamedImage {
    pub(crate) fn server(name: &str) -> Self {
        Self {
            name: name.into(),
            origin: ImageOrigin::Server,
        }
    }

    pub(crate) fn local(name: &str) -> Self {
        Self {
            name: name.into(),
            origin: ImageOrigin::Local,
        }
    }
}

pub(crate) enum SourceAction {
    Next,
    Previous,
    Select(NamedImage),
    ChangeTheme,
}

pub(crate) struct SourceStep {
    pub(crate) action: SourceAction,
    pub(crate) destination: NamedImage,
}

impl SourceStep {
    pub(crate) fn new(action: SourceAction, destination: NamedImage) -> Self {
        Self {
            action,
            destination,
        }
    }
}

pub(crate) struct SourceBrowse {
    pub(crate) gallery: String,
    pub(crate) server: Vec<String>,
    pub(crate) local: Vec<String>,
    pub(crate) reopen: bool,
    pub(crate) steps: Vec<SourceStep>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SourceBadge {
    pub(crate) label: String,
    pub(crate) icon: String,
    pub(crate) background: String,
    pub(crate) lower_right: bool,
    pub(crate) visible: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SourceFrame {
    pub(crate) current: NamedImage,
    pub(crate) selected: NamedImage,
    pub(crate) thumbnails: Vec<NamedImage>,
    pub(crate) badge: SourceBadge,
    pub(crate) theme: Theme,
}

pub(crate) trait GalleryProtocol {
    async fn open_without_images(&mut self, gallery: &str) -> EmptyGallery;
    async fn browse(&mut self, request: BrowseRequest) -> BrowseObservation;
    async fn browse_sources(&mut self, request: SourceBrowse) -> Vec<SourceFrame>;
}
