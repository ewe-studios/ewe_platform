//! Render the shared Gallery through named Foundation elements.

use std::collections::HashMap;

use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform},
};
use serde::{Deserialize, Serialize};

use crate::{
    Direction, GalleryItem, GalleryMessage, GalleryViewState, ImageId, ImageOrigin, MessageId,
    SyncStatus, Theme,
};

/// An action selected in the Gallery view.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GalleryCommand {
    /// Move one position in this direction.
    Move(Direction),
    /// Select the named image.
    Select(ImageId),
    /// Switch to the other theme.
    ChangeTheme,
    /// Check the Server snapshot.
    Refresh,
    /// Show or hide the File menu.
    FileMenu,
    /// Add the images selected in the host picker.
    AddImages,
    /// Add the images in the folder selected in the host picker.
    AddFolder,
    /// Remove the identified notification.
    Dismiss(MessageId),
}

/// The initial shared view for a Gallery host.
#[derive(Default)]
pub struct GalleryIndex;

#[foundation_ui_runtime::view_defaults(name = "gallery_index")]
impl RenderPlatform for GalleryIndex {
    async fn web(&self, context: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            context,
            GallerySurface {
                state: &GalleryViewState::default(),
                assets: &HashMap::new(),
                file_menu: false,
                importing: false,
                slide: None,
            }
            .render(),
        )
        .await
    }
}

/// A retained image that moves out when the selection changes.
pub struct Slide<'a> {
    /// The prior image.
    pub image: &'a GalleryItem,
    /// Its rendering resource.
    pub source: &'a str,
    /// The direction in which the new image enters.
    pub direction: Direction,
}

/// Render the current state with the rendering resources approved by the host.
pub struct GallerySurface<'a> {
    /// The committed Gallery view state.
    pub state: &'a GalleryViewState,
    /// Rendering resources approved for the current view.
    pub assets: &'a HashMap<ImageId, String>,
    /// Whether the File menu is open.
    pub file_menu: bool,
    /// Whether a file import is in progress.
    pub importing: bool,
    /// A prior image that moves out of the view.
    pub slide: Option<Slide<'a>>,
}

impl GallerySurface<'_> {
    /// Build the named Gallery view.
    #[must_use]
    pub fn render(&self) -> Html {
        let class = match self.state.theme {
            Theme::Dark => "app gallery-dark",
            Theme::Light => "app gallery-light",
        };
        let toolbar = self.toolbar();
        let photos = self.photos();
        html! {
            <Stack id="gallery" class={class}>
                {toolbar}
                <Stack id="gallery-viewport" class="viewport">
                    {photos}
                </Stack>
            </Stack>
        }
    }

    fn toolbar(&self) -> Html {
        let theme_control = match self.state.theme {
            Theme::Dark => "Use light theme",
            Theme::Light => "Use dark theme",
        };
        let file_menu = self.file_menu();
        let notification = self.state.message.as_ref().map(Self::notification);
        let refresh = Self::sync_button(self.state.sync);
        let crescent = button(
            "theme",
            "toolbar-button crescent",
            theme_control,
            "☾",
            &GalleryCommand::ChangeTheme,
            true,
        );
        html! {
            <Stack id="gallery-header" class="chrome">
                <Stack id="gallery-toolbar" class="toolbar" axis="horizontal">
                    <Stack id="gallery-start" class="toolbar-start" axis="horizontal">
                        <Text id="gallery-name" class="gallery-name">Gallery</Text>
                        {file_menu}
                    </Stack>
                    <Stack id="gallery-controls" class="toolbar-end" axis="horizontal">
                        {refresh}
                        {crescent}
                    </Stack>
                    {notification}
                </Stack>
            </Stack>
        }
    }

    pub(crate) fn sync_button(sync: SyncStatus) -> Html {
        let (sync_class, sync_label) = match sync {
            SyncStatus::Offline => ("sync offline", "Offline. Retry sync"),
            SyncStatus::Syncing => ("sync syncing", "Syncing with server"),
            SyncStatus::Synced => ("sync synced", "Synced. Sync now"),
        };
        button(
            "sync",
            sync_class,
            sync_label,
            "○",
            &GalleryCommand::Refresh,
            true,
        )
    }

    pub(crate) fn notification(message: &GalleryMessage) -> Html {
        button(
            "toast",
            "toast",
            &format!("{}. Dismiss notification", message.text),
            &message.text,
            &GalleryCommand::Dismiss(message.id),
            true,
        )
    }

    fn file_menu(&self) -> Html {
        let file_class = if self.importing {
            "file-toggle importing"
        } else {
            "file-toggle"
        };
        let file_button = button(
            "file",
            file_class,
            "File",
            "File",
            &GalleryCommand::FileMenu,
            true,
        );
        let images = button(
            "add-images",
            "menu-action",
            "Add Images",
            "Add Images…",
            &GalleryCommand::AddImages,
            true,
        );
        let folder = button(
            "add-folder",
            "menu-action",
            "Add Folder",
            "Add Folder…",
            &GalleryCommand::AddFolder,
            true,
        );
        html! {
            <Stack id="file-controls" class="file">
                {file_button}
                <Stack id="file-menu" class="file-menu" hidden={!self.file_menu}>
                    {images}
                    {folder}
                </Stack>
            </Stack>
        }
    }

    fn photos(&self) -> Html {
        let state = self.state;
        let selected = state.selection.as_ref().and_then(|image| {
            self.assets
                .get(&image.id)
                .map(|source| (image, source.as_str()))
        });
        let label = selected.map_or("", |(image, _)| image.name.as_str());
        let empty = selected.is_none();
        let position = state.position.map_or_else(String::new, |position| {
            format!("{} of {}", position + 1, state.available_count)
        });
        let current =
            selected.map(|(image, source)| current_slide(image, source, self.slide.as_ref()));
        let outgoing = self.slide.as_ref().map(outgoing_slide);
        let items: Vec<_> = state
            .visible
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, image)| {
                self.assets.get(&image.id).map(|source| {
                    thumbnail(
                        index,
                        image,
                        source,
                        selected.is_some_and(|(current, _)| current.id == image.id),
                    )
                })
            })
            .collect();
        let reveal = self.reveal_selection(selected.map(|(image, _)| image));
        let previous = button(
            "previous",
            "arrow previous",
            "Previous",
            "‹",
            &GalleryCommand::Move(Direction::Previous),
            state.can_go_back,
        );
        let next = button(
            "next",
            "arrow next",
            "Next",
            "›",
            &GalleryCommand::Move(Direction::Next),
            state.can_go_forward,
        );
        let load = button(
            "load",
            "load",
            "Load them",
            "load them",
            &GalleryCommand::FileMenu,
            true,
        );
        html! {
            <Stack id="gallery-content" class="gallery">
                <Stack id="photo-row" class="photo-row" axis="horizontal">
                    {previous}
                    <Stack id="stage" class="stage">
                        {outgoing}
                        {current}
                        <Stack id="empty" class="empty" hidden={!empty}>
                            <Stack id="empty-copy" axis="horizontal">
                                <Text id="empty-message">No images available, </Text>
                                {load}
                            </Stack>
                        </Stack>
                    </Stack>
                    {next}
                </Stack>
                <Stack id="photo-info" class="photo-info" axis="horizontal" hidden={empty}>
                    <Text id="photo-title" class="photo-title">{label}</Text>
                    <Text id="photo-count" class="photo-count">{position}</Text>
                </Stack>
                <Stack id="thumbnails" class="thumbnails ewe-preserve-inline-scroll web-ewe-virtual-values" axis="horizontal" hidden={empty}>
                    {items}
                    {reveal}
                </Stack>
            </Stack>
        }
    }

    fn reveal_selection(&self, image: Option<&GalleryItem>) -> Option<Html> {
        self.slide.as_ref()?;
        let image = image?;
        let index = self
            .state
            .visible
            .items
            .iter()
            .position(|item| item.id == image.id)?;
        let name = format!("thumbnail-{index}");
        Some(html! { <span hidden data-ewe-behaviour="reveal_inline" data-ewe-mode={name} /> })
    }
}

fn current_slide(image: &GalleryItem, source: &str, slide: Option<&Slide<'_>>) -> Html {
    let badge = source_badge("current-source", image.id.origin);
    let origin = source_class(image.id.origin);
    let motion = slide.map_or("", |slide| match slide.direction {
        Direction::Next => " enter-next",
        Direction::Previous => " enter-previous",
    });
    let class = format!("slide {origin}{motion}");
    html! {
        <Stack id="current-slide" class={class}>
            <Image id="current-photo" class="photo" a11y_label={image.name.as_str()} source={source} />
            {badge}
        </Stack>
    }
}

fn outgoing_slide(slide: &Slide<'_>) -> Html {
    let label = slide.image.name.as_str();
    let class = match slide.direction {
        Direction::Next => "slide exit-next",
        Direction::Previous => "slide exit-previous",
    };
    html! {
        <Stack id="outgoing-slide" class={class}>
            <Image id="outgoing-photo" class="photo" a11y_label={label} source={slide.source} />
        </Stack>
    }
}

fn thumbnail(index: usize, image: &GalleryItem, source: &str, selected: bool) -> Html {
    let id = format!("thumbnail-{index}");
    let photo_id = format!("{id}-photo");
    let badge_id = format!("{id}-source");
    let select_id = format!("{id}-select");
    let marker = if selected { " is-current" } else { "" };
    let class = format!("thumbnail {}{marker}", source_class(image.id.origin));
    let badge = source_badge(&badge_id, image.id.origin);
    let control = button(
        &select_id,
        "thumbnail-select web-ewe-latest-value",
        &format!("Show {}", image.name),
        "",
        &GalleryCommand::Select(image.id.clone()),
        true,
    );
    html! {
        <Stack id={id} class={class}>
            <Image id={photo_id} class="photo" source={source} />
            {badge}
            {control}
        </Stack>
    }
}

fn source_class(origin: ImageOrigin) -> &'static str {
    match origin {
        ImageOrigin::Server => "server",
        ImageOrigin::Local => "local",
    }
}

fn source_badge(id: &str, origin: ImageOrigin) -> Html {
    let (class, label, symbol) = match origin {
        ImageOrigin::Server => ("source-tag cloud", "Server image", "☁"),
        ImageOrigin::Local => ("source-tag folder", "Local image", "📁"),
    };
    html! {<Text id={id} class={class} a11y_label={label}>{symbol}</Text>}
}

fn button(
    id: &str,
    class: &str,
    label: &str,
    content: &str,
    command: &GalleryCommand,
    enabled: bool,
) -> Html {
    let value = serde_json::to_string(command).expect("serialize the Gallery command");
    html! {
        <Button id={id} class={class} a11y_label={label} value={value} enabled={enabled}
                on:tap="host:gallery_command">{content}</Button>
    }
}
