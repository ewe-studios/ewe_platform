//! Connect Gallery view commands to the standard browser action dispatcher.

use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex as SyncMutex, PoisonError,
    },
};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, place, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::{ErrorCode, PlacementKind};
use foundation_wasm_ui::actions::LocalApp;
use futures_util::lock::Mutex;
use web_sys::UrlSearchParams;

use crate::{
    surface::{GalleryCommand, GallerySurface, Slide},
    GalleryConfig, GalleryError, GalleryId, GalleryViewState, ImageOrigin, Theme,
};

use super::{
    browser::{js_error, publish_state, window},
    files, picker, BrowserGallery, BrowserTimer,
};

struct Settings {
    gallery: GalleryId,
    folder_depth: Option<u32>,
}

struct Presented {
    state: GalleryViewState,
    source: Option<String>,
    file_menu: bool,
    importing: bool,
}

struct BrowserSession {
    host: Ctx,
    settings: Settings,
    gallery: Mutex<Option<BrowserGallery>>,
    file_menu: AtomicBool,
    importing: AtomicBool,
    presented: SyncMutex<Option<Presented>>,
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

    // Keep the File button mounted if sync finishes between pointer press and release.
    fn update_status(
        &self,
        ctx: &Context,
        state: &GalleryViewState,
        file_menu: bool,
        importing: bool,
    ) -> Result<bool, ErrorTrace<ActionError>> {
        let mut presented = self
            .presented
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(previous) = presented
            .as_mut()
            .filter(|previous| previous.file_menu == file_menu && previous.importing == importing)
        else {
            return Ok(false);
        };
        if previous.state == *state {
            return Ok(true);
        }
        if previous.state.sync == state.sync && previous.state.message == state.message {
            return Ok(false);
        }
        let mut next = previous.state.clone();
        next.sync = state.sync;
        next.message.clone_from(&state.message);
        if next != *state {
            return Ok(false);
        }

        if previous.state.sync != state.sync {
            place(
                ctx,
                ctx.receiver(),
                PlacementKind::Swap,
                Target::Named("#sync".into()),
                None,
                Some(GallerySurface::sync_button(state.sync)),
                None::<&()>,
            )?;
        }
        if previous.state.message != state.message {
            let (kind, target) = match (&previous.state.message, &state.message) {
                (_, None) => (PlacementKind::Remove, "#toast"),
                (None, Some(_)) => (PlacementKind::Append, "#gallery-toolbar"),
                (Some(_), Some(_)) => (PlacementKind::Swap, "#toast"),
            };
            place(
                ctx,
                ctx.receiver(),
                kind,
                Target::Named(target.into()),
                None,
                state.message.as_ref().map(GallerySurface::notification),
                None::<&()>,
            )?;
        }
        previous.state = next;
        Ok(true)
    }

    async fn render(&self, ctx: &Context, initial: bool) -> ActionResult {
        let device = self.device().await.map_err(gallery_error)?;
        let mut state = device
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let file_menu = self.file_menu.load(Ordering::Acquire);
        let importing = self.importing.load(Ordering::Acquire);
        if !initial && self.update_status(ctx, &state, file_menu, importing)? {
            return Ok(());
        }
        let entries = state.visible.items.iter().chain(state.selection.iter());
        let mut sources = HashMap::new();
        let mut retained = HashSet::new();
        for entry in entries {
            if sources.contains_key(&entry.id) {
                continue;
            }
            let source = files::asset_url(&entry.asset.0)
                .await
                .map_err(gallery_error)?;
            if let Some(source) = source {
                retained.insert(entry.asset.0.clone());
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
        let source = state
            .selection
            .as_ref()
            .and_then(|image| sources.get(&image.id))
            .cloned();
        let mut presented = self
            .presented
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let previous = presented
            .as_ref()
            .and_then(|old| old.state.selection.as_ref().zip(old.source.as_deref()));
        let slide = match (state.selection.as_ref(), previous, state.transition) {
            (Some(selected), Some((image, source)), Some(direction)) if selected.id != image.id => {
                retained.insert(image.asset.0.clone());
                Some(Slide {
                    image,
                    source,
                    direction,
                })
            }
            _ => None,
        };
        files::retain_assets(&retained);
        let html = GallerySurface {
            state: &state,
            assets: &sources,
            file_menu,
            importing,
            slide,
        }
        .render();
        if initial {
            full_view(ctx, ctx.receiver(), &html, None::<&()>)?;
        } else {
            place(
                ctx,
                ctx.receiver(),
                PlacementKind::Swap,
                Target::Named("#gallery".into()),
                None,
                Some(html),
                None::<&()>,
            )?;
        }
        // Transitions apply once.
        state.transition = None;
        *presented = Some(Presented {
            state,
            source,
            file_menu,
            importing,
        });
        Ok(())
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
                publish_state();
                let result = if matches!(command, GalleryCommand::AddImages) {
                    view.add_images(gallery).await
                } else {
                    view.add_folder(gallery).await
                };
                picker::clear();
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
        session.render(ctx, true).await
    }
}

struct Draw;

#[foundation_ui_runtime::view_defaults(name = "gallery_draw")]
impl RenderPlatform for Draw {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let session = session(ctx)?;
        session.render(ctx, false).await
    }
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
            session.render(ctx, false).await?;
        }
        Ok(())
    }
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
    let query = window()
        .and_then(|window| window.location().search())
        .and_then(|search| UrlSearchParams::new_with_str(&search))
        .map_err(|error| js_error(&error))?;
    let settings = Settings {
        gallery: GalleryId(
            query
                .get("gallery")
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "gallery".into()),
        ),
        folder_depth: query
            .get("folder-depth")
            .map(|depth| depth.parse())
            .transpose()?,
    };
    picker::install(query.get("picker").as_deref() == Some("input"))
        .map_err(|error| js_error(&error))?;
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
