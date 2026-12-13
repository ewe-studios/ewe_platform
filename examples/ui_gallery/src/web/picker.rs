//! Open the browser picker on user input and stream selected image references.

use std::cell::RefCell;
use std::sync::Arc;

use foundation_context::env::EntropySource;
use futures_util::{stream, StreamExt};
use js_sys::{Array, AsyncIterator, Function, Promise, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Event, File, FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemHandle,
    FileSystemHandleKind, HtmlInputElement,
};

use super::{
    browser::{document, error_is, js_error, source_error, window},
    files,
};
use crate::{ports::GalleryStream, GalleryError, GalleryId, LocalCandidate};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Images,
    Folder,
}

struct Pending {
    kind: Kind,
    selection: Option<Selection>,
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
    static ACTIVATION: RefCell<Option<Activation>> = const { RefCell::new(None) };
}

struct Activation {
    mount: web_sys::Element,
    click: Closure<dyn FnMut(Event)>,
    pagehide: Closure<dyn FnMut(Event)>,
}

impl Drop for Activation {
    fn drop(&mut self) {
        if let Err(error) = self.mount.remove_event_listener_with_callback_and_bool(
            "click",
            self.click.as_ref().unchecked_ref(),
            true,
        ) {
            tracing::warn!(
                error = js_error(&error),
                "Remove the Gallery activation listener"
            );
        }
        if let Err(error) = window().and_then(|window| {
            window.remove_event_listener_with_callback(
                "pagehide",
                self.pagehide.as_ref().unchecked_ref(),
            )
        }) {
            tracing::warn!(
                error = js_error(&error),
                "Remove the Gallery close listener"
            );
        }
    }
}

/// Start the picker while the click still has the browser's user activation.
pub(super) fn install(use_input: bool) -> Result<(), JsValue> {
    let target = document()?
        .get_element_by_id("application")
        .ok_or_else(|| JsValue::from_str("The Gallery has no application mount"))?;
    let handler = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let Some(control) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let control = match control.closest("#add-images,#add-folder") {
            Ok(Some(control)) => control,
            Ok(None) => return,
            Err(error) => {
                tracing::error!(error = js_error(&error), "Find the Gallery picker control");
                return;
            }
        };
        let kind = if control.id() == "add-folder" {
            Kind::Folder
        } else {
            Kind::Images
        };
        PENDING.with_borrow_mut(|pending| {
            if pending.is_none() {
                *pending = Some(Pending {
                    kind,
                    selection: Some(Selection::open(kind, use_input)),
                });
            }
        });
    });
    let pagehide = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let persisted = Reflect::get(&event, &"persisted".into())
            .ok()
            .and_then(|value| value.as_bool());
        if persisted == Some(true) {
            return;
        }
        clear();
        files::close_origin();
    });
    let activation = Activation {
        mount: target,
        click: handler,
        pagehide,
    };
    activation.mount.add_event_listener_with_callback_and_bool(
        "click",
        activation.click.as_ref().unchecked_ref(),
        true,
    )?;
    window()?.add_event_listener_with_callback(
        "pagehide",
        activation.pagehide.as_ref().unchecked_ref(),
    )?;
    ACTIVATION.with_borrow_mut(|slot| *slot = Some(activation));
    Ok(())
}

pub(super) fn clear() {
    PENDING.with_borrow_mut(|pending| *pending = None);
}

enum Selection {
    Native(Promise),
    Input(InputPicker),
    Failed(JsValue),
}

impl Selection {
    fn open(kind: Kind, use_input: bool) -> Self {
        if !use_input {
            match open_native(kind) {
                Ok(Some(promise)) => return Self::Native(promise),
                Ok(None) => {}
                Err(error) => return Self::Failed(error),
            }
        }
        match InputPicker::open(kind) {
            Ok(picker) => Self::Input(picker),
            Err(error) => Self::Failed(error),
        }
    }

    async fn entries(
        self,
        kind: Kind,
        depth: u32,
    ) -> Result<Option<GalleryStream<Entry>>, GalleryError> {
        let entries: GalleryStream<Entry> = match self {
            Self::Failed(error) => return Err(source_error(&error)),
            Self::Input(picker) => {
                let Some(files) = picker
                    .files
                    .recv()
                    .await
                    .map_err(|error| GalleryError::Source(error.to_string()))?
                else {
                    return Ok(None);
                };
                let entries = files.into_iter().filter_map(move |file| {
                    let location = Reflect::get(&file, &"webkitRelativePath".into())
                        .ok()
                        .and_then(|path| path.as_string())
                        .filter(|path| !path.is_empty())
                        .unwrap_or_else(|| file.name());
                    let included = !location.split('/').any(hidden)
                        && location.split('/').count().saturating_sub(2) <= depth as usize;
                    included.then_some(Ok(Entry::Copy { file, location }))
                });
                Box::pin(stream::iter(entries))
            }
            Self::Native(promise) => {
                let value = match JsFuture::from(promise).await {
                    Ok(value) => value,
                    Err(error) if error_is(&error, &["AbortError"]) => return Ok(None),
                    Err(error) => return Err(source_error(&error)),
                };
                if kind == Kind::Folder {
                    let folder = value
                        .dyn_into::<FileSystemDirectoryHandle>()
                        .map_err(|error| source_error(&error))?;
                    let scanner = Scan::new(folder, depth);
                    Box::pin(stream::try_unfold(scanner, |mut scanner| async move {
                        Ok(scanner.next().await?.map(|entry| (entry, scanner)))
                    }))
                } else {
                    let handles = value
                        .dyn_into::<Array>()
                        .map_err(|error| source_error(&error))?;
                    let entries = handles
                        .iter()
                        .filter_map(|value| match value.dyn_into::<FileSystemFileHandle>() {
                            Ok(handle) if !hidden(&handle.name()) => {
                                let location = handle.name();
                                Some(Ok(Entry::Handle { handle, location }))
                            }
                            Ok(_) => None,
                            Err(error) => Some(Err(source_error(&error))),
                        })
                        .collect::<Vec<_>>();
                    Box::pin(stream::iter(entries))
                }
            }
        };
        Ok(Some(entries))
    }
}

fn open_native(kind: Kind) -> Result<Option<Promise>, JsValue> {
    let window = window()?;
    let method = match kind {
        Kind::Images => "showOpenFilePicker",
        Kind::Folder => "showDirectoryPicker",
    };
    let function = Reflect::get(&window, &method.into())?;
    let Some(function) = function.dyn_ref::<Function>() else {
        return Ok(None);
    };
    let options = match kind {
        Kind::Images => js_sys::JSON::parse(
            r#"{"multiple":true,"types":[{"description":"Images","accept":{"image/*":[".avif",".bmp",".gif",".jpeg",".jpg",".png",".svg",".webp"]}}]}"#,
        )?,
        Kind::Folder => js_sys::JSON::parse(r#"{"mode":"read"}"#)?,
    };
    function.call1(&window, &options)?.dyn_into().map(Some)
}

struct InputPicker {
    input: HtmlInputElement,
    receive: Closure<dyn FnMut(Event)>,
    files: async_channel::Receiver<Option<Vec<File>>>,
}

impl InputPicker {
    fn open(kind: Kind) -> Result<Self, JsValue> {
        let document = document()?;
        let id = if kind == Kind::Folder {
            "folder-picker"
        } else {
            "file-picker"
        };
        let input = if let Some(input) = document.get_element_by_id(id) {
            input.dyn_into::<HtmlInputElement>()?
        } else {
            let input = document
                .create_element("input")?
                .dyn_into::<HtmlInputElement>()?;
            input.set_id(id);
            input.set_type("file");
            input.set_hidden(true);
            input.set_accept("image/*");
            input.set_multiple(true);
            input.set_webkitdirectory(kind == Kind::Folder);
            document
                .body()
                .ok_or_else(|| JsValue::from_str("The Gallery document has no body"))?
                .append_child(&input)?;
            input
        };
        let (send, files) = async_channel::bounded(1);
        let selected = input.clone();
        let receive = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let result = if event.type_() == "change" {
                selected.files().map(|files| {
                    (0..files.length())
                        .filter_map(|index| files.item(index))
                        .collect()
                })
            } else {
                None
            };
            selected.set_value("");
            if let Err(error) = send.try_send(result) {
                tracing::trace!(%error, "The Gallery file chooser is no longer in use");
            }
        });
        let picker = Self {
            input,
            receive,
            files,
        };
        for name in ["change", "cancel"] {
            picker
                .input
                .add_event_listener_with_callback(name, picker.receive.as_ref().unchecked_ref())?;
        }
        picker.input.click();
        Ok(picker)
    }
}

impl Drop for InputPicker {
    fn drop(&mut self) {
        for name in ["change", "cancel"] {
            if let Err(error) = self
                .input
                .remove_event_listener_with_callback(name, self.receive.as_ref().unchecked_ref())
            {
                tracing::debug!(
                    error = js_error(&error),
                    "Remove the Gallery file chooser listener"
                );
            }
        }
    }
}

enum Entry {
    Copy {
        file: File,
        location: String,
    },
    Handle {
        handle: FileSystemFileHandle,
        location: String,
    },
}

fn hidden(part: &str) -> bool {
    part.starts_with('.')
}

struct Folder {
    children: AsyncIterator,
    path: String,
    depth: u32,
}

struct Scan {
    folders: Vec<Folder>,
    visited: Vec<FileSystemDirectoryHandle>,
    limit: u32,
}

impl Scan {
    fn new(root: FileSystemDirectoryHandle, limit: u32) -> Self {
        let mut scan = Self {
            folders: Vec::new(),
            visited: Vec::new(),
            limit,
        };
        let path = root.name();
        if !hidden(&path) {
            scan.push(root, path, 0);
        }
        scan
    }

    fn push(&mut self, folder: FileSystemDirectoryHandle, path: String, depth: u32) {
        self.folders.push(Folder {
            children: folder.values(),
            path,
            depth,
        });
        self.visited.push(folder);
    }

    async fn next(&mut self) -> Result<Option<Entry>, GalleryError> {
        while let Some(folder) = self.folders.last() {
            let next = folder
                .children
                .next()
                .map_err(|error| source_error(&error))?;
            let entry = JsFuture::from(next)
                .await
                .map_err(|error| source_error(&error))?;
            if Reflect::get(&entry, &"done".into())
                .map_err(|error| source_error(&error))?
                .as_bool()
                == Some(true)
            {
                self.folders.pop();
                continue;
            }
            let handle = Reflect::get(&entry, &"value".into())
                .map_err(|error| source_error(&error))?
                .dyn_into::<FileSystemHandle>()
                .map_err(|error| source_error(&error))?;
            let name = handle.name();
            if hidden(&name) {
                continue;
            }
            let location = format!("{}/{}", folder.path, name);
            if handle.kind() == FileSystemHandleKind::File {
                return Ok(Some(Entry::Handle {
                    handle: handle
                        .dyn_into()
                        .map_err(|handle| source_error(handle.as_ref()))?,
                    location,
                }));
            }
            if folder.depth < self.limit {
                let depth = folder.depth + 1;
                let child = handle
                    .dyn_into::<FileSystemDirectoryHandle>()
                    .map_err(|handle| source_error(handle.as_ref()))?;
                if !self.has_visited(&child).await? {
                    self.push(child, location, depth);
                }
            }
        }
        Ok(None)
    }

    async fn has_visited(
        &self,
        candidate: &FileSystemDirectoryHandle,
    ) -> Result<bool, GalleryError> {
        for folder in &self.visited {
            if JsFuture::from(candidate.is_same_entry(folder))
                .await
                .map_err(|error| source_error(&error))?
                .as_bool()
                == Some(true)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub(super) async fn candidates(
    gallery: GalleryId,
    kind: Kind,
    depth: u32,
    entropy: Arc<dyn EntropySource>,
) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
    let selection = PENDING.with_borrow_mut(|pending| {
        pending
            .as_mut()
            .filter(|pending| pending.kind == kind)
            .and_then(|pending| pending.selection.take())
    });
    let Some(selection) = selection else {
        return Ok(None);
    };
    let Some(entries) = selection.entries(kind, depth).await? else {
        return Ok(None);
    };
    let candidates = stream::try_unfold(
        (entries, gallery, entropy),
        |(mut entries, gallery, entropy)| async move {
            while let Some(entry) = entries.next().await {
                let (file, handle, location) = match entry? {
                    Entry::Copy { file, location } => (file, None, location),
                    Entry::Handle { handle, location } => match files::read_file(&handle).await {
                        Ok(file) => (file, Some(handle), location),
                        Err(error) if error_is(&error, &["NotAllowedError", "NotFoundError"]) => {
                            continue
                        }
                        Err(error) => return Err(source_error(&error)),
                    },
                };
                if !file.type_().starts_with("image/") {
                    continue;
                }
                let file_name = file.name();
                let name = file_name
                    .rsplit_once('.')
                    .filter(|(_, extension)| !extension.is_empty())
                    .map_or(file_name.as_str(), |(name, _)| name)
                    .to_owned();
                let token =
                    files::register_local(&gallery, handle, file, location, Arc::clone(&entropy))
                        .await?;
                let candidate = LocalCandidate {
                    id: token.clone(),
                    token,
                    name,
                };
                return Ok(Some((candidate, (entries, gallery, entropy))));
            }
            Ok(None)
        },
    );
    Ok(Some(Box::pin(candidates)))
}
