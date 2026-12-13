//! Connect Gallery view commands to the standard browser action dispatcher.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex as SyncMutex, PoisonError,
    },
};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::{ErrorCode, PlacementKind};
use foundation_wasm_ui::actions::LocalApp;
use futures_util::lock::Mutex;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::{
    surface::{GalleryCommand, GallerySurface, Slide},
    GalleryConfig, GalleryError, GalleryId, GalleryItem, ImageOrigin, Theme,
};

use super::{js_error, BrowserGallery, BrowserTimer};

#[wasm_bindgen(raw_module = "./platform.js")]
extern "C" {
    #[wasm_bindgen(js_name = gallerySettings)]
    fn gallery_settings() -> String;
    #[wasm_bindgen(catch, js_name = assetUrl)]
    async fn asset_url(asset: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = retainAssets)]
    fn retain_assets(assets: js_sys::Array);
    #[wasm_bindgen(js_name = preparePicker)]
    fn prepare_picker(kind: &str, use_input: bool) -> bool;
    #[wasm_bindgen(js_name = clearPicker)]
    fn clear_picker();
}

#[derive(Deserialize)]
struct Settings {
    gallery: GalleryId,
    folder_depth: Option<u32>,
}

struct BrowserSession {
    host: Ctx,
    settings: Settings,
    gallery: Mutex<Option<BrowserGallery>>,
    file_menu: AtomicBool,
    importing: AtomicBool,
    presented: SyncMutex<Option<(GalleryItem, String)>>,
}

impl BrowserSession {
    async fn start(&self) -> Result<(), ErrorTrace<ActionError>> {
        let mut gallery = self.gallery.lock().await;
        if gallery.is_none() {
            let mut config = GalleryConfig::default();
            if let Some(depth) = self.settings.folder_depth {
                config = config.with_folder_depth(depth);
            }
            *gallery = Some(
                BrowserGallery::open_in(self.host.clone(), self.settings.gallery.clone(), config)
                    .await
                    .map_err(|error| action_error(ErrorCode::ActionFailed, js_error(&error)))?,
            );
        }
        Ok(())
    }

    async fn render(&self) -> Result<Html, ErrorTrace<ActionError>> {
        let device = self.device().await.map_err(gallery_error)?;
        let state = device
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let entries = state.visible.items.iter().chain(state.selection.iter());
        let mut sources = HashMap::new();
        let retained = js_sys::Array::new();
        for entry in entries {
            if sources.contains_key(&entry.id) {
                continue;
            }
            let source = asset_url(&entry.asset.0)
                .await
                .map_err(|error| action_error(ErrorCode::ActionFailed, js_error(&error)))?;
            if let Some(source) = source.as_string().filter(|source| !source.is_empty()) {
                retained.push(&JsValue::from_str(&entry.asset.0));
                sources.insert(entry.id.clone(), source);
            } else if entry.id.origin == ImageOrigin::Local {
                device
                    .view
                    .report_unavailable_local(
                        device.gallery.clone(),
                        entry.id.clone(),
                        entry.asset.clone(),
                    )
                    .await
                    .map_err(gallery_error)?;
            }
        }
        let selected = state.selection.as_ref().and_then(|image| {
            sources
                .get(&image.id)
                .map(|source| (image.clone(), source.clone()))
        });
        let mut presented = self
            .presented
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let previous = std::mem::replace(&mut *presented, selected.clone());
        let slide = match (selected.as_ref(), previous.as_ref(), state.transition) {
            (Some((selected, _)), Some((image, source)), Some(direction))
                if selected.id != image.id =>
            {
                retained.push(&JsValue::from_str(&image.asset.0));
                Some(Slide {
                    image,
                    source,
                    direction,
                })
            }
            _ => None,
        };
        retain_assets(retained);
        Ok(GallerySurface {
            state: &state,
            assets: &sources,
            file_menu: self.file_menu.load(Ordering::Acquire),
            importing: self.importing.load(Ordering::Acquire),
            slide,
        }
        .render())
    }

    async fn perform(&self, command: GalleryCommand) -> Result<(), GalleryError> {
        let device = self.device().await?;
        let gallery = device.gallery.clone();
        let view = &device.view;
        match command {
            GalleryCommand::Move(direction) => {
                view.move_selection(gallery, direction).await?;
            }
            GalleryCommand::Select(image) => {
                view.select_image(gallery, image).await?;
            }
            GalleryCommand::ChangeTheme => {
                let theme = match view.state(gallery.clone()).await?.theme {
                    Theme::Dark => Theme::Light,
                    Theme::Light => Theme::Dark,
                };
                view.set_theme(gallery, theme).await?;
            }
            GalleryCommand::Refresh => view.refresh(gallery).await?,
            GalleryCommand::FileMenu => {
                self.file_menu.fetch_xor(true, Ordering::AcqRel);
            }
            GalleryCommand::AddImages | GalleryCommand::AddFolder => {
                self.file_menu.store(false, Ordering::Release);
                self.importing.store(true, Ordering::Release);
                super::publish_state("{}");
                let result = if matches!(command, GalleryCommand::AddImages) {
                    view.add_images(gallery).await
                } else {
                    view.add_folder(gallery).await
                };
                clear_picker();
                self.importing.store(false, Ordering::Release);
                result?;
            }
            GalleryCommand::Dismiss(message) => view.dismiss_message(gallery, message).await?,
        }
        Ok(())
    }

    async fn device(&self) -> Result<BrowserGallery, GalleryError> {
        self.gallery
            .lock()
            .await
            .clone()
            .ok_or(GalleryError::NotOpen)
    }
}

fn session(ctx: &Context) -> Result<Arc<BrowserSession>, ErrorTrace<ActionError>> {
    ctx.get::<BrowserSession>()
        .ok_or_else(|| gallery_error(GalleryError::MissingEnvironment))
}

fn gallery_error(error: GalleryError) -> ErrorTrace<ActionError> {
    let message = error.to_string();
    ErrorTrace::new(error).change_context(ActionError::new(ErrorCode::ActionFailed, message))
}

fn action_error(code: ErrorCode, message: impl Into<String>) -> ErrorTrace<ActionError> {
    ErrorTrace::new(ActionError::new(code, message))
}

struct Open;

#[foundation_ui_runtime::view_defaults(name = "gallery_open")]
impl RenderPlatform for Open {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let session = session(ctx)?;
        session.start().await?;
        full_view(ctx, ctx.receiver(), &session.render().await?, None::<&()>)
    }
}

struct Draw;

#[foundation_ui_runtime::view_defaults(name = "gallery_draw")]
impl RenderPlatform for Draw {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let session = session(ctx)?;
        draw(ctx, &session).await
    }
}

async fn draw(ctx: &Context, session: &BrowserSession) -> ActionResult {
    place(
        ctx,
        ctx.receiver(),
        PlacementKind::Swap,
        Target::Named("#gallery".into()),
        None,
        Some(session.render().await?),
        None::<&()>,
    )
}

struct Command;

#[foundation_ui_runtime::view_defaults(name = "gallery_command")]
impl RenderPlatform for Command {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let command = serde_json::from_str(&event.input_value)
            .map_err(|error| action_error(ErrorCode::InvalidInput, error.to_string()))?;
        let session = session(ctx)?;
        let menu = matches!(
            command,
            GalleryCommand::FileMenu | GalleryCommand::AddImages | GalleryCommand::AddFolder
        );
        session.perform(command).await.map_err(gallery_error)?;
        if menu {
            draw(ctx, &session).await?;
        }
        Ok(())
    }
}

/// Open the platform picker within the browser's current user action.
#[wasm_bindgen]
pub fn begin_gallery_picker(folder: bool, use_input: bool) -> bool {
    prepare_picker(if folder { "folder" } else { "images" }, use_input)
}

/// Install the Gallery action registry for the shared browser runtime.
#[unsafe(no_mangle)]
pub extern "C" fn init_gallery_host() -> u32 {
    match install() {
        Ok(()) => 0,
        Err(error) => {
            tracing::error!(%error, "Install the Gallery browser host");
            1
        }
    }
}

fn install() -> Result<(), Box<dyn std::error::Error>> {
    let settings = serde_json::from_str(&gallery_settings())?;
    let ctx = foundation_context::env::try_host(Arc::new(BrowserTimer))?;
    ctx.store(ViewIds::range(1, u32::MAX));
    ctx.store(BrowserSession {
        host: ctx.with_empty_map(),
        settings,
        gallery: Mutex::new(None),
        file_menu: AtomicBool::new(false),
        importing: AtomicBool::new(false),
        presented: SyncMutex::new(None),
    });
    let mut registry = ActionRegistry::new();
    registry.register(Open)?;
    registry.register(Draw)?;
    registry.register(Command)?;
    LocalApp::builder(ctx, registry).install();
    Ok(())
}
