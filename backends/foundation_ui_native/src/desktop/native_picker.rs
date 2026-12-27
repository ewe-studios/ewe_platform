//! Injectable native operating system picker backend for the desktop host.

use std::sync::Arc;

pub use foundation_ui::components::pickers::native_picker::{
    NATIVE_DROPDOWN_CLASS, NATIVE_PICKER_CLASS, NATIVE_PICKER_COLOR_CLASS,
    NATIVE_PICKER_FONT_CLASS, NATIVE_PICKER_OPEN_FILE_CLASS, NATIVE_PICKER_OPEN_FILES_CLASS,
    NATIVE_PICKER_OPEN_FOLDER_CLASS, NATIVE_PICKER_OPEN_IMAGE_CLASS, NATIVE_PICKER_SAVE_FILE_CLASS,
};
use foundation_ui::gpui::NativeMenuCommand;

/// Default image extensions accepted by [`NativePickerBackend::present_open_image`].
pub const IMAGE_FILE_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "heic"];

/// Request data extracted from a desktop popup for native dropdown presentation.
pub struct NativeMenuRequest {
    /// Name of the trigger control that anchors the popup.
    pub anchor: String,
    /// Window-space origin in logical pixels for the menu anchor.
    pub origin: (f32, f32),
    /// Projected menu items for the operating system menu.
    pub items: Vec<gpui::MenuItem>,
    /// Optional action reference to invoke when the user dismisses the menu.
    pub dismiss_action: Option<String>,
}

/// Outcome reported by a native picker backend after presentation.
#[derive(Clone, Debug, PartialEq)]
pub enum NativePickerOutcome {
    /// The platform handled the presentation without a separate command.
    Handled,
    /// The user selected a menu item that maps to a Foundation command.
    Selected(NativeMenuCommand),
    /// The user dismissed the native menu without selecting an item.
    Dismissed,
    /// The platform declined to present the menu and requests the built-in overlay.
    Fallback,
}

/// Injectable platform backend for native operating system dialogs, panels, and menus.
pub trait NativePickerBackend: Send + Sync {
    /// Present a native dropdown menu for the given request.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback`.
    /// Return `false` to fall back to the built-in Graphics Processing Unit Interface (GPUI) overlay.
    fn present_dropdown(
        &self,
        request: NativeMenuRequest,
        callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool;

    /// Present a native single-file chooser dialog with optional extension filters.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback` with
    /// the selected file path or `None` on cancellation.
    fn present_open_file(
        &self,
        _anchor: &str,
        _extensions: &[String],
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native multi-file chooser dialog with optional extension filters.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback` with
    /// all selected file paths, or an empty vector on cancellation.
    fn present_open_files(
        &self,
        _anchor: &str,
        _extensions: &[String],
        _callback: Box<dyn FnOnce(Vec<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native folder chooser dialog.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback` with
    /// the selected directory path or `None` on cancellation.
    fn present_open_folder(
        &self,
        _anchor: &str,
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native save-file dialog with an optional default filename.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback` with
    /// the chosen destination path or `None` on cancellation.
    fn present_save_file(
        &self,
        _anchor: &str,
        _default_name: Option<&str>,
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native image chooser dialog filtered to common image extensions.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback` with
    /// the selected image path or `None` on cancellation.
    fn present_open_image(
        &self,
        _anchor: &str,
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native operating system color panel and return a `#RRGGBB` hex string.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback`.
    fn present_color_panel(
        &self,
        _anchor: &str,
        _initial_hex: Option<&str>,
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native operating system font panel and return the selected family and size.
    ///
    /// Return `true` when the backend claims presentation and invokes `callback`.
    fn present_font_panel(
        &self,
        _anchor: &str,
        _initial_font: Option<&str>,
        _callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        false
    }

    /// Present a native date picker at the given window-space origin.
    fn present_date_picker(&self, _anchor: &str, _origin: (f32, f32)) -> bool {
        false
    }

    /// Present a native color picker at the given window-space origin.
    fn present_color_picker(&self, _anchor: &str, _origin: (f32, f32)) -> bool {
        false
    }
}

/// Default picker backend that declines native presentation so built-in overlays render.
#[derive(Clone, Copy, Debug, Default)]
pub struct FallbackNativePickerBackend;

impl NativePickerBackend for FallbackNativePickerBackend {
    fn present_dropdown(
        &self,
        request: NativeMenuRequest,
        _callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool {
        tracing::debug!(
            anchor = %request.anchor,
            item_count = request.items.len(),
            "Fallback native picker backend declined dropdown presentation"
        );
        false
    }
}

/// Build the default picker backend for interactive desktop windows on this operating system.
#[must_use]
pub fn platform_default_backend() -> Arc<dyn NativePickerBackend> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(AppKitNativePickerBackend)
    }
    #[cfg(not(target_os = "macos"))]
    {
        Arc::new(FallbackNativePickerBackend)
    }
}

/// Native macOS `AppKit` picker backend backed by `NSMenu`, `NSOpenPanel`, `NSSavePanel`,
/// `NSColorPanel`, and `NSFontPanel`.
#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, Default)]
pub struct AppKitNativePickerBackend;

#[cfg(target_os = "macos")]
impl NativePickerBackend for AppKitNativePickerBackend {
    fn present_dropdown(
        &self,
        request: NativeMenuRequest,
        callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool {
        macos::present_dropdown(request, callback)
    }

    fn present_open_file(
        &self,
        anchor: &str,
        extensions: &[String],
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        macos::present_open_file(anchor, extensions, callback)
    }

    fn present_open_files(
        &self,
        anchor: &str,
        extensions: &[String],
        callback: Box<dyn FnOnce(Vec<String>) + Send>,
    ) -> bool {
        macos::present_open_files(anchor, extensions, callback)
    }

    fn present_open_folder(
        &self,
        anchor: &str,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        macos::present_open_folder(anchor, callback)
    }

    fn present_save_file(
        &self,
        anchor: &str,
        default_name: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        macos::present_save_file(anchor, default_name, callback)
    }

    fn present_open_image(
        &self,
        anchor: &str,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        let extensions: Vec<String> = IMAGE_FILE_EXTENSIONS
            .iter()
            .map(|ext| (*ext).to_owned())
            .collect();
        macos::present_open_file(anchor, &extensions, callback)
    }

    fn present_color_panel(
        &self,
        anchor: &str,
        initial_hex: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        macos::present_color_panel(anchor, initial_hex, callback)
    }

    fn present_font_panel(
        &self,
        anchor: &str,
        initial_font: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        macos::present_font_panel(anchor, initial_font, callback)
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        cell::Cell,
        ffi::{CStr, CString, c_char, c_void},
        ptr,
        sync::OnceLock,
    };

    use foundation_ui::gpui::NativeMenuCommand;
    use objc2::{
        Encode, Encoding, msg_send,
        runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel},
        sel,
    };

    use super::{NativeMenuRequest, NativePickerOutcome};

    /// `NSModalResponseOK` constant value in macOS `AppKit`.
    const NS_MODAL_RESPONSE_OK: isize = 1;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    // SAFETY: CGPoint matches the macOS Application Binary Interface (ABI) struct layout.
    unsafe impl Encode for CGPoint {
        const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
    }

    // SAFETY: CGSize matches the macOS Application Binary Interface (ABI) struct layout.
    unsafe impl Encode for CGSize {
        const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
    }

    // SAFETY: CGRect matches the macOS Application Binary Interface (ABI) struct layout.
    unsafe impl Encode for CGRect {
        const ENCODING: Encoding =
            Encoding::Struct("CGRect", &[CGPoint::ENCODING, CGSize::ENCODING]);
    }

    unsafe extern "C" {
        static _dispatch_main_q: c_void;
        fn dispatch_async_f(
            queue: *const c_void,
            context: *mut c_void,
            work: unsafe extern "C" fn(*mut c_void),
        );
    }

    thread_local! {
        static SELECTED_TAG: Cell<Option<isize>> = const { Cell::new(None) };
    }

    struct MainThreadWork {
        work: Box<dyn FnOnce() + Send>,
    }

    fn dispatch_on_main_thread(work: impl FnOnce() + Send + 'static) {
        let boxed = Box::new(MainThreadWork {
            work: Box::new(work),
        });
        let context = Box::into_raw(boxed).cast::<c_void>();
        // SAFETY: _dispatch_main_q is the macOS main Grand Central Dispatch (GCD) queue.
        // run_main_thread_work frees the boxed context exactly once on the main thread.
        unsafe {
            dispatch_async_f(
                ptr::addr_of!(_dispatch_main_q),
                context,
                run_main_thread_work,
            );
        }
    }

    unsafe extern "C" fn run_main_thread_work(context: *mut c_void) {
        if context.is_null() {
            return;
        }
        // SAFETY: dispatch_on_main_thread allocates MainThreadWork with Box::into_raw.
        let boxed = unsafe { Box::from_raw(context.cast::<MainThreadWork>()) };
        objc2::rc::autoreleasepool(|_| {
            (boxed.work)();
        });
    }

    enum ProjectedItem {
        Separator,
        Action {
            title: String,
            command: Option<NativeMenuCommand>,
            checked: bool,
            disabled: bool,
        },
        Submenu {
            title: String,
            disabled: bool,
            items: Vec<ProjectedItem>,
        },
    }

    fn project_items(items: &[gpui::MenuItem]) -> Vec<ProjectedItem> {
        items
            .iter()
            .filter_map(|item| match item {
                gpui::MenuItem::Separator => Some(ProjectedItem::Separator),
                gpui::MenuItem::Action {
                    name,
                    action,
                    checked,
                    disabled,
                    ..
                } => Some(ProjectedItem::Action {
                    title: name.to_string(),
                    command: action.as_any().downcast_ref::<NativeMenuCommand>().cloned(),
                    checked: *checked,
                    disabled: *disabled,
                }),
                gpui::MenuItem::Submenu(submenu) => Some(ProjectedItem::Submenu {
                    title: submenu.name.to_string(),
                    disabled: submenu.disabled,
                    items: project_items(&submenu.items),
                }),
                gpui::MenuItem::SystemMenu(_) => None,
            })
            .collect()
    }

    fn has_active_window() -> bool {
        let Some(app_cls) = AnyClass::get(c"NSApplication") else {
            return false;
        };
        // SAFETY: sharedApplication returns the process NSApplication singleton or nil.
        let app: *mut AnyObject = unsafe { msg_send![app_cls, sharedApplication] };
        if app.is_null() {
            return false;
        }
        // SAFETY: keyWindow and mainWindow return an NSWindow pointer or nil.
        let key: *mut AnyObject = unsafe { msg_send![app, keyWindow] };
        let main: *mut AnyObject = unsafe { msg_send![app, mainWindow] };
        !key.is_null() || !main.is_null()
    }

    pub(super) fn present_dropdown(
        request: NativeMenuRequest,
        callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool {
        if request.items.is_empty() {
            tracing::debug!(
                anchor = %request.anchor,
                "AppKit native picker skipped empty dropdown request"
            );
            return false;
        }
        if !has_active_window() {
            tracing::debug!(
                anchor = %request.anchor,
                "AppKit native picker fell back because no active macOS window exists"
            );
            return false;
        }
        let items = project_items(&request.items);
        if items.is_empty() {
            return false;
        }

        tracing::info!(
            anchor = %request.anchor,
            item_count = items.len(),
            "Scheduling AppKit NSMenu dropdown presentation"
        );
        let anchor = request.anchor;
        let origin = request.origin;
        dispatch_on_main_thread(move || {
            let outcome = show_ns_menu(&anchor, origin, &items);
            callback(outcome);
        });
        true
    }

    pub(super) fn present_open_file(
        anchor: &str,
        extensions: &[String],
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit open file dialog fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        let exts = extensions.to_vec();
        tracing::info!(
            anchor = %anchor_owned,
            extension_count = exts.len(),
            "Scheduling AppKit NSOpenPanel single-file dialog"
        );
        dispatch_on_main_thread(move || {
            let result = show_open_panel(&anchor_owned, &exts, false, false)
                .into_iter()
                .next();
            callback(result);
        });
        true
    }

    pub(super) fn present_open_files(
        anchor: &str,
        extensions: &[String],
        callback: Box<dyn FnOnce(Vec<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit multi-file dialog fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        let exts = extensions.to_vec();
        tracing::info!(
            anchor = %anchor_owned,
            extension_count = exts.len(),
            "Scheduling AppKit NSOpenPanel multi-file dialog"
        );
        dispatch_on_main_thread(move || {
            let result = show_open_panel(&anchor_owned, &exts, true, false);
            callback(result);
        });
        true
    }

    pub(super) fn present_open_folder(
        anchor: &str,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit folder dialog fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        tracing::info!(
            anchor = %anchor_owned,
            "Scheduling AppKit NSOpenPanel folder dialog"
        );
        dispatch_on_main_thread(move || {
            let result = show_open_panel(&anchor_owned, &[], false, true)
                .into_iter()
                .next();
            callback(result);
        });
        true
    }

    pub(super) fn present_save_file(
        anchor: &str,
        default_name: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit save dialog fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        let suggested = default_name.map(str::to_owned);
        tracing::info!(
            anchor = %anchor_owned,
            default_name = ?suggested,
            "Scheduling AppKit NSSavePanel dialog"
        );
        dispatch_on_main_thread(move || {
            let result = show_save_panel(&anchor_owned, suggested.as_deref());
            callback(result);
        });
        true
    }

    pub(super) fn present_color_panel(
        anchor: &str,
        initial_hex: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit color panel fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        let initial = initial_hex.map(str::to_owned);
        tracing::info!(
            anchor = %anchor_owned,
            initial_hex = ?initial,
            "Scheduling AppKit NSColorPanel presentation"
        );
        dispatch_on_main_thread(move || {
            let result = show_color_panel(&anchor_owned, initial.as_deref());
            callback(result);
        });
        true
    }

    pub(super) fn present_font_panel(
        anchor: &str,
        initial_font: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        if !has_active_window() {
            tracing::debug!(
                anchor = %anchor,
                "AppKit font panel fell back because no active macOS window exists"
            );
            return false;
        }
        let anchor_owned = anchor.to_owned();
        let initial = initial_font.map(str::to_owned);
        tracing::info!(
            anchor = %anchor_owned,
            initial_font = ?initial,
            "Scheduling AppKit NSFontPanel presentation"
        );
        dispatch_on_main_thread(move || {
            let result = show_font_panel(&anchor_owned, initial.as_deref());
            callback(result);
        });
        true
    }

    unsafe extern "C" fn handle_menu_action(
        _this: *mut AnyObject,
        _cmd: Sel,
        sender: *mut AnyObject,
    ) {
        if sender.is_null() {
            return;
        }
        // SAFETY: sender is an NSMenuItem whose tag stores the command index.
        let tag: isize = unsafe { msg_send![sender, tag] };
        SELECTED_TAG.with(|slot| slot.set(Some(tag)));
    }

    unsafe extern "C" fn handle_modal_panel_close(
        _this: *mut AnyObject,
        _cmd: Sel,
        _notification: *mut AnyObject,
    ) {
        if let Some(app_cls) = AnyClass::get(c"NSApplication") {
            // SAFETY: sharedApplication and stopModal run on the macOS main thread.
            let app: *mut AnyObject = unsafe { msg_send![app_cls, sharedApplication] };
            if !app.is_null() {
                unsafe {
                    let (): () = msg_send![app, stopModal];
                }
            }
        }
    }

    fn target_class() -> Option<&'static AnyClass> {
        static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
        *CLASS.get_or_init(|| {
            if let Some(existing) = AnyClass::get(c"FoundationNativePickerTarget") {
                return Some(existing);
            }
            let superclass = AnyClass::get(c"NSObject")?;
            let mut builder = ClassBuilder::new(c"FoundationNativePickerTarget", superclass)?;
            // SAFETY: handle_menu_action matches Objective-C action signature -(void)selectItem:(id).
            unsafe {
                builder.add_method(
                    sel!(selectItem:),
                    handle_menu_action as unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject),
                );
            }
            Some(builder.register())
        })
    }

    fn modal_panel_delegate_class() -> Option<&'static AnyClass> {
        static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
        *CLASS.get_or_init(|| {
            if let Some(existing) = AnyClass::get(c"FoundationModalPanelDelegate") {
                return Some(existing);
            }
            let superclass = AnyClass::get(c"NSObject")?;
            let mut builder = ClassBuilder::new(c"FoundationModalPanelDelegate", superclass)?;
            // SAFETY: handle_modal_panel_close matches -(void)windowWillClose:(NSNotification *).
            unsafe {
                builder.add_method(
                    sel!(windowWillClose:),
                    handle_modal_panel_close
                        as unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject),
                );
            }
            Some(builder.register())
        })
    }

    fn ns_string(text: &str) -> Option<*mut AnyObject> {
        let cls = AnyClass::get(c"NSString")?;
        let sanitized = text.replace('\0', "");
        let cstr = CString::new(sanitized).ok()?;
        // SAFETY: stringWithUTF8String: takes a valid NUL-terminated UTF-8 string.
        let obj: *mut AnyObject = unsafe { msg_send![cls, stringWithUTF8String: cstr.as_ptr()] };
        (!obj.is_null()).then_some(obj)
    }

    fn ns_string_to_rust(obj: *mut AnyObject) -> Option<String> {
        if obj.is_null() {
            return None;
        }
        // SAFETY: UTF8String returns a NUL-terminated UTF-8 C string or null on NSString.
        let ptr: *const c_char = unsafe { msg_send![obj, UTF8String] };
        if ptr.is_null() {
            return None;
        }
        // SAFETY: ptr is a valid NUL-terminated C string returned by NSString.
        Some(
            unsafe { CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned(),
        )
    }

    fn apply_allowed_extensions(panel: *mut AnyObject, extensions: &[String]) {
        if extensions.is_empty() {
            return;
        }
        let Some(array_cls) = AnyClass::get(c"NSMutableArray") else {
            return;
        };
        if let Some(uttype_cls) = AnyClass::get(c"UTType") {
            // SAFETY: NSMutableArray array returns an autoreleased mutable array.
            let types: *mut AnyObject = unsafe { msg_send![array_cls, array] };
            if !types.is_null() {
                let mut added = 0usize;
                for ext in extensions {
                    let trimmed = ext.trim().trim_start_matches('.');
                    if let Some(ns_ext) = ns_string(trimmed) {
                        // SAFETY: typeWithFilenameExtension: returns a UTType or nil.
                        let uttype: *mut AnyObject =
                            unsafe { msg_send![uttype_cls, typeWithFilenameExtension: ns_ext] };
                        if !uttype.is_null() {
                            unsafe {
                                let (): () = msg_send![types, addObject: uttype];
                            }
                            added += 1;
                        }
                    }
                }
                if added > 0 {
                    // SAFETY: NSSavePanel setAllowedContentTypes: accepts an NSArray of UTType.
                    unsafe {
                        let (): () = msg_send![panel, setAllowedContentTypes: types];
                    }
                    return;
                }
            }
        }
        // SAFETY: Fallback for environments without UniformTypeIdentifiers.
        let types: *mut AnyObject = unsafe { msg_send![array_cls, array] };
        if !types.is_null() {
            for ext in extensions {
                let trimmed = ext.trim().trim_start_matches('.');
                if let Some(ns_ext) = ns_string(trimmed) {
                    unsafe {
                        let (): () = msg_send![types, addObject: ns_ext];
                    }
                }
            }
            unsafe {
                let (): () = msg_send![panel, setAllowedFileTypes: types];
            }
        }
    }

    fn show_open_panel(
        anchor: &str,
        extensions: &[String],
        allow_multiple: bool,
        folders_only: bool,
    ) -> Vec<String> {
        let Some(panel_cls) = AnyClass::get(c"NSOpenPanel") else {
            tracing::warn!(anchor = %anchor, "NSOpenPanel class is unavailable");
            return Vec::new();
        };
        // SAFETY: +[NSOpenPanel openPanel] returns an autoreleased NSOpenPanel on the main thread.
        let panel: *mut AnyObject = unsafe { msg_send![panel_cls, openPanel] };
        if panel.is_null() {
            return Vec::new();
        }
        // SAFETY: Standard NSOpenPanel configuration methods on the main thread.
        unsafe {
            let (): () = msg_send![panel, setCanChooseFiles: Bool::new(!folders_only)];
            let (): () = msg_send![panel, setCanChooseDirectories: Bool::new(folders_only)];
            let (): () = msg_send![panel, setAllowsMultipleSelection: Bool::new(allow_multiple)];
            let (): () = msg_send![panel, setCanCreateDirectories: Bool::new(folders_only)];
        }
        if !folders_only {
            apply_allowed_extensions(panel, extensions);
        }
        // SAFETY: runModal runs the modal file chooser and returns NSModalResponseOK (1) on OK.
        let response: isize = unsafe { msg_send![panel, runModal] };
        if response != NS_MODAL_RESPONSE_OK {
            return Vec::new();
        }
        if allow_multiple {
            // SAFETY: URLs returns an NSArray of NSURL objects.
            let urls: *mut AnyObject = unsafe { msg_send![panel, URLs] };
            if urls.is_null() {
                return Vec::new();
            }
            let count: usize = unsafe { msg_send![urls, count] };
            let mut paths = Vec::with_capacity(count);
            for index in 0..count {
                let url: *mut AnyObject = unsafe { msg_send![urls, objectAtIndex: index] };
                if !url.is_null() {
                    let path: *mut AnyObject = unsafe { msg_send![url, path] };
                    if let Some(text) = ns_string_to_rust(path) {
                        paths.push(text);
                    }
                }
            }
            paths
        } else {
            // SAFETY: URL returns the selected NSURL or nil.
            let url: *mut AnyObject = unsafe { msg_send![panel, URL] };
            if url.is_null() {
                return Vec::new();
            }
            let path: *mut AnyObject = unsafe { msg_send![url, path] };
            ns_string_to_rust(path).into_iter().collect()
        }
    }

    fn show_save_panel(anchor: &str, default_name: Option<&str>) -> Option<String> {
        let Some(panel_cls) = AnyClass::get(c"NSSavePanel") else {
            tracing::warn!(anchor = %anchor, "NSSavePanel class is unavailable");
            return None;
        };
        // SAFETY: +[NSSavePanel savePanel] returns an autoreleased NSSavePanel on the main thread.
        let panel: *mut AnyObject = unsafe { msg_send![panel_cls, savePanel] };
        if panel.is_null() {
            return None;
        }
        // SAFETY: Standard NSSavePanel configuration methods on the main thread.
        unsafe {
            let (): () = msg_send![panel, setCanCreateDirectories: Bool::YES];
        }
        if let Some(name) = default_name.filter(|name| !name.is_empty()) {
            if let Some(ns_name) = ns_string(name) {
                unsafe {
                    let (): () = msg_send![panel, setNameFieldStringValue: ns_name];
                }
            }
        }
        // SAFETY: runModal runs the modal save chooser and returns NSModalResponseOK (1) on OK.
        let response: isize = unsafe { msg_send![panel, runModal] };
        if response != NS_MODAL_RESPONSE_OK {
            return None;
        }
        let url: *mut AnyObject = unsafe { msg_send![panel, URL] };
        if url.is_null() {
            return None;
        }
        let path: *mut AnyObject = unsafe { msg_send![url, path] };
        ns_string_to_rust(path)
    }

    fn parse_hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
        let stripped = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if stripped.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&stripped[0..2], 16).ok()?;
        let g = u8::from_str_radix(&stripped[2..4], 16).ok()?;
        let b = u8::from_str_radix(&stripped[4..6], 16).ok()?;
        Some((
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        ))
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Normalized color channels clamped to 0.0..=1.0 fit in u8"
    )]
    fn channel_to_byte(channel: f64) -> u8 {
        (channel.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    fn show_color_panel(anchor: &str, initial_hex: Option<&str>) -> Option<String> {
        let app_cls = AnyClass::get(c"NSApplication")?;
        let panel_cls = AnyClass::get(c"NSColorPanel")?;
        let color_cls = AnyClass::get(c"NSColor")?;
        let space_cls = AnyClass::get(c"NSColorSpace")?;
        let delegate_cls = modal_panel_delegate_class()?;

        // SAFETY: sharedApplication and sharedColorPanel run on the macOS main thread.
        let app: *mut AnyObject = unsafe { msg_send![app_cls, sharedApplication] };
        let panel: *mut AnyObject = unsafe { msg_send![panel_cls, sharedColorPanel] };
        if app.is_null() || panel.is_null() {
            tracing::warn!(anchor = %anchor, "NSColorPanel is unavailable");
            return None;
        }

        if let Some((r, g, b)) = initial_hex.and_then(parse_hex_rgb) {
            // SAFETY: colorWithSRGBRed:green:blue:alpha: returns an autoreleased NSColor.
            let initial_color: *mut AnyObject = unsafe {
                msg_send![color_cls, colorWithSRGBRed: r, green: g, blue: b, alpha: 1.0f64]
            };
            if !initial_color.is_null() {
                unsafe {
                    let (): () = msg_send![panel, setColor: initial_color];
                }
            }
        }

        let delegate: *mut AnyObject = unsafe { msg_send![delegate_cls, new] };
        if delegate.is_null() {
            return None;
        }
        // SAFETY: Attach a temporary close delegate so closing the panel stops the modal loop.
        let previous_delegate: *mut AnyObject = unsafe { msg_send![panel, delegate] };
        unsafe {
            let (): () = msg_send![panel, setDelegate: delegate];
            let (): () = msg_send![panel, makeKeyAndOrderFront: ptr::null_mut::<AnyObject>()];
            let _: isize = msg_send![app, runModalForWindow: panel];
            let (): () = msg_send![panel, setDelegate: previous_delegate];
            let (): () = msg_send![delegate, release];
        }

        let selected: *mut AnyObject = unsafe { msg_send![panel, color] };
        if selected.is_null() {
            return None;
        }
        let srgb_space: *mut AnyObject = unsafe { msg_send![space_cls, sRGBColorSpace] };
        let converted: *mut AnyObject = if srgb_space.is_null() {
            selected
        } else {
            let converted: *mut AnyObject =
                unsafe { msg_send![selected, colorUsingColorSpace: srgb_space] };
            if converted.is_null() {
                selected
            } else {
                converted
            }
        };
        let r: f64 = unsafe { msg_send![converted, redComponent] };
        let g: f64 = unsafe { msg_send![converted, greenComponent] };
        let b: f64 = unsafe { msg_send![converted, blueComponent] };
        Some(format!(
            "#{:02X}{:02X}{:02X}",
            channel_to_byte(r),
            channel_to_byte(g),
            channel_to_byte(b)
        ))
    }

    fn show_font_panel(anchor: &str, initial_font: Option<&str>) -> Option<String> {
        let app_cls = AnyClass::get(c"NSApplication")?;
        let manager_cls = AnyClass::get(c"NSFontManager")?;
        let panel_cls = AnyClass::get(c"NSFontPanel")?;
        let font_cls = AnyClass::get(c"NSFont")?;
        let delegate_cls = modal_panel_delegate_class()?;

        // SAFETY: sharedApplication, sharedFontManager, and sharedFontPanel run on the main thread.
        let app: *mut AnyObject = unsafe { msg_send![app_cls, sharedApplication] };
        let manager: *mut AnyObject = unsafe { msg_send![manager_cls, sharedFontManager] };
        let panel: *mut AnyObject = unsafe { msg_send![panel_cls, sharedFontPanel] };
        if app.is_null() || manager.is_null() || panel.is_null() {
            tracing::warn!(anchor = %anchor, "NSFontPanel is unavailable");
            return None;
        }

        if let Some(initial) = initial_font.filter(|text| !text.is_empty()) {
            let mut parts = initial.rsplitn(2, ' ');
            let size_part = parts.next().unwrap_or("14");
            let family_part = parts.next().unwrap_or(initial);
            let point_size = size_part
                .trim_end_matches("pt")
                .parse::<f64>()
                .unwrap_or(14.0);
            if let Some(ns_name) = ns_string(family_part.trim()) {
                let font: *mut AnyObject =
                    unsafe { msg_send![font_cls, fontWithName: ns_name, size: point_size] };
                if !font.is_null() {
                    unsafe {
                        let (): () =
                            msg_send![manager, setSelectedFont: font, isMultiple: Bool::NO];
                    }
                }
            }
        }

        let delegate: *mut AnyObject = unsafe { msg_send![delegate_cls, new] };
        if delegate.is_null() {
            return None;
        }
        // SAFETY: Attach a temporary close delegate so closing the panel stops the modal loop.
        let previous_delegate: *mut AnyObject = unsafe { msg_send![panel, delegate] };
        unsafe {
            let (): () = msg_send![panel, setDelegate: delegate];
            let (): () = msg_send![panel, makeKeyAndOrderFront: ptr::null_mut::<AnyObject>()];
            let _: isize = msg_send![app, runModalForWindow: panel];
            let (): () = msg_send![panel, setDelegate: previous_delegate];
            let (): () = msg_send![delegate, release];
        }

        let mut selected: *mut AnyObject = unsafe { msg_send![manager, selectedFont] };
        if selected.is_null() {
            selected = unsafe { msg_send![font_cls, systemFontOfSize: 14.0f64] };
        }
        if selected.is_null() {
            return None;
        }
        let family_obj: *mut AnyObject = unsafe { msg_send![selected, familyName] };
        let family = ns_string_to_rust(family_obj).or_else(|| {
            let name_obj: *mut AnyObject = unsafe { msg_send![selected, fontName] };
            ns_string_to_rust(name_obj)
        })?;
        let point_size: f64 = unsafe { msg_send![selected, pointSize] };
        Some(format!("{family} {point_size:.0}pt"))
    }

    fn build_ns_menu(
        items: &[ProjectedItem],
        target: *mut AnyObject,
        commands: &mut Vec<NativeMenuCommand>,
    ) -> Option<*mut AnyObject> {
        let menu_cls = AnyClass::get(c"NSMenu")?;
        let item_cls = AnyClass::get(c"NSMenuItem")?;
        let empty = ns_string("")?;

        // SAFETY: Standard NSMenu allocation and initialization.
        let menu: *mut AnyObject = unsafe { msg_send![menu_cls, alloc] };
        let menu: *mut AnyObject = unsafe { msg_send![menu, initWithTitle: empty] };
        if menu.is_null() {
            return None;
        }
        // SAFETY: Disable automatic enabling so per-item enabled flags stay exact.
        unsafe {
            let (): () = msg_send![menu, setAutoenablesItems: Bool::NO];
        }

        for item in items {
            match item {
                ProjectedItem::Separator => {
                    // SAFETY: separatorItem returns an autoreleased NSMenuItem separator.
                    let sep: *mut AnyObject = unsafe { msg_send![item_cls, separatorItem] };
                    if !sep.is_null() {
                        unsafe {
                            let (): () = msg_send![menu, addItem: sep];
                        }
                    }
                }
                ProjectedItem::Action {
                    title,
                    command,
                    checked,
                    disabled,
                } => {
                    let Some(ns_title) = ns_string(title) else {
                        continue;
                    };
                    let action_sel = if command.is_some() && !*disabled {
                        Some(sel!(selectItem:))
                    } else {
                        None
                    };
                    // SAFETY: Standard NSMenuItem allocation and initialization.
                    let entry: *mut AnyObject = unsafe { msg_send![item_cls, alloc] };
                    let entry: *mut AnyObject = unsafe {
                        msg_send![
                            entry,
                            initWithTitle: ns_title,
                            action: action_sel,
                            keyEquivalent: empty
                        ]
                    };
                    if entry.is_null() {
                        continue;
                    }
                    if let Some(cmd) = command.as_ref().filter(|_| !*disabled) {
                        let tag = isize::try_from(commands.len()).unwrap_or(-1);
                        commands.push(cmd.clone());
                        // SAFETY: Attach target and command index tag to NSMenuItem.
                        unsafe {
                            let (): () = msg_send![entry, setTarget: target];
                            let (): () = msg_send![entry, setTag: tag];
                        }
                    }
                    let state: isize = i32::from(*checked) as isize;
                    // SAFETY: Set checked state and enabled flag on NSMenuItem.
                    unsafe {
                        let (): () = msg_send![entry, setState: state];
                        let (): () = msg_send![entry, setEnabled: Bool::new(!disabled)];
                        let (): () = msg_send![menu, addItem: entry];
                        let (): () = msg_send![entry, release];
                    }
                }
                ProjectedItem::Submenu {
                    title,
                    disabled,
                    items: child_items,
                } => {
                    let Some(ns_title) = ns_string(title) else {
                        continue;
                    };
                    let Some(child_menu) = build_ns_menu(child_items, target, commands) else {
                        continue;
                    };
                    // SAFETY: Standard NSMenuItem allocation for a submenu host item.
                    let entry: *mut AnyObject = unsafe { msg_send![item_cls, alloc] };
                    let entry: *mut AnyObject = unsafe {
                        msg_send![
                            entry,
                            initWithTitle: ns_title,
                            action: Option::<Sel>::None,
                            keyEquivalent: empty
                        ]
                    };
                    if !entry.is_null() {
                        unsafe {
                            let (): () = msg_send![entry, setEnabled: Bool::new(!disabled)];
                            let (): () = msg_send![entry, setSubmenu: child_menu];
                            let (): () = msg_send![menu, addItem: entry];
                            let (): () = msg_send![entry, release];
                        }
                    }
                    // SAFETY: The submenu item retains child_menu, so release our ownership.
                    unsafe {
                        let (): () = msg_send![child_menu, release];
                    }
                }
            }
        }
        Some(menu)
    }

    fn cursor_location_in_view(
        window: *mut AnyObject,
        content_view: *mut AnyObject,
    ) -> Option<CGPoint> {
        let event_cls = AnyClass::get(c"NSEvent")?;
        // SAFETY: +[NSEvent mouseLocation] returns the cursor position in screen coordinates.
        let screen_pt: CGPoint = unsafe { msg_send![event_cls, mouseLocation] };
        // SAFETY: -[NSWindow convertPointFromScreen:] converts screen coordinates to window space.
        let window_pt: CGPoint = unsafe { msg_send![window, convertPointFromScreen: screen_pt] };
        // SAFETY: -[NSView convertPoint:fromView:] with nil converts window coordinates to view space.
        let view_pt: CGPoint = unsafe {
            msg_send![
                content_view,
                convertPoint: window_pt,
                fromView: ptr::null_mut::<AnyObject>()
            ]
        };
        Some(view_pt)
    }

    fn resolve_menu_location(
        window: *mut AnyObject,
        content_view: *mut AnyObject,
        origin: (f32, f32),
    ) -> CGPoint {
        // When no explicit window origin was captured (such as a left-click dropdown trigger),
        // pop the native menu at the current cursor position in the content view.
        if origin.0 == 0.0 && origin.1 == 0.0 {
            if let Some(cursor) = cursor_location_in_view(window, content_view) {
                return CGPoint {
                    x: cursor.x + 2.0,
                    y: cursor.y,
                };
            }
        }
        // SAFETY: Read NSView coordinate orientation and bounds.
        let is_flipped: Bool = unsafe { msg_send![content_view, isFlipped] };
        let bounds: CGRect = unsafe { msg_send![content_view, bounds] };
        // Nudge x slightly right so the cursor does not land on the first menu item.
        let x = f64::from(origin.0) + 4.0;
        if is_flipped.as_bool() {
            CGPoint {
                x,
                y: f64::from(origin.1),
            }
        } else {
            CGPoint {
                x,
                y: (bounds.size.height - f64::from(origin.1)).max(0.0),
            }
        }
    }

    fn show_ns_menu(
        anchor: &str,
        origin: (f32, f32),
        items: &[ProjectedItem],
    ) -> NativePickerOutcome {
        let Some(app_cls) = AnyClass::get(c"NSApplication") else {
            return NativePickerOutcome::Fallback;
        };
        // SAFETY: sharedApplication returns the process NSApplication singleton.
        let app: *mut AnyObject = unsafe { msg_send![app_cls, sharedApplication] };
        if app.is_null() {
            return NativePickerOutcome::Fallback;
        }
        // SAFETY: Read keyWindow or fall back to mainWindow.
        let mut window: *mut AnyObject = unsafe { msg_send![app, keyWindow] };
        if window.is_null() {
            window = unsafe { msg_send![app, mainWindow] };
        }
        if window.is_null() {
            tracing::warn!(
                anchor = %anchor,
                "AppKit native picker lost active window before menu presentation"
            );
            return NativePickerOutcome::Fallback;
        }
        // SAFETY: contentView returns the window's root NSView or nil.
        let content_view: *mut AnyObject = unsafe { msg_send![window, contentView] };
        if content_view.is_null() {
            return NativePickerOutcome::Fallback;
        }
        let Some(target_cls) = target_class() else {
            return NativePickerOutcome::Fallback;
        };
        // SAFETY: Allocate one target instance for this popup session.
        let target: *mut AnyObject = unsafe { msg_send![target_cls, new] };
        if target.is_null() {
            return NativePickerOutcome::Fallback;
        }

        let mut commands = Vec::new();
        let Some(menu) = build_ns_menu(items, target, &mut commands) else {
            // SAFETY: Release target on early return.
            unsafe {
                let (): () = msg_send![target, release];
            }
            return NativePickerOutcome::Fallback;
        };

        let location = resolve_menu_location(window, content_view, origin);

        SELECTED_TAG.with(|slot| slot.set(None));
        // SAFETY: popUpMenuPositioningItem:atLocation:inView: runs on the main thread
        // and returns after the user selects an item or dismisses the menu.
        let selected: Bool = unsafe {
            msg_send![
                menu,
                popUpMenuPositioningItem: ptr::null_mut::<AnyObject>(),
                atLocation: location,
                inView: content_view
            ]
        };
        let selected_tag = SELECTED_TAG.with(Cell::take);

        // SAFETY: Release owned Objective-C objects after menu tracking finishes.
        unsafe {
            let (): () = msg_send![menu, release];
            let (): () = msg_send![target, release];
        }

        if let Some(index) = selected_tag.and_then(|tag| usize::try_from(tag).ok()) {
            if let Some(command) = commands.get(index).cloned() {
                return NativePickerOutcome::Selected(command);
            }
        }
        if selected.as_bool() {
            return NativePickerOutcome::Handled;
        }
        NativePickerOutcome::Dismissed
    }
}
