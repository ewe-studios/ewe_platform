//! Injectable native operating system picker backend for the desktop host.

use std::sync::Arc;

use foundation_ui::gpui::NativeMenuCommand;

/// Semantic class placed on controls that request a native dropdown menu.
pub const NATIVE_DROPDOWN_CLASS: &str = "native-dropdown";

/// Semantic class placed on controls that request a native picker.
pub const NATIVE_PICKER_CLASS: &str = "native-picker";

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

/// Injectable platform backend for native dropdown, date, and color pickers.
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

/// Native macOS `AppKit` picker backend backed by `NSMenu`.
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
}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        cell::Cell,
        ffi::{CString, c_void},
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

    struct PendingDropdown {
        anchor: String,
        origin: (f32, f32),
        items: Vec<ProjectedItem>,
        callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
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
        let pending = Box::new(PendingDropdown {
            anchor: request.anchor,
            origin: request.origin,
            items,
            callback,
        });
        let context = Box::into_raw(pending).cast::<c_void>();
        // SAFETY: _dispatch_main_q is the macOS main Grand Central Dispatch (GCD) queue.
        // The trampoline frees the boxed context exactly once on the main thread.
        unsafe {
            dispatch_async_f(
                ptr::addr_of!(_dispatch_main_q),
                context,
                present_on_main_thread,
            );
        }
        true
    }

    unsafe extern "C" fn present_on_main_thread(context: *mut c_void) {
        if context.is_null() {
            return;
        }
        // SAFETY: present_dropdown allocates PendingDropdown with Box::into_raw.
        let pending = unsafe { Box::from_raw(context.cast::<PendingDropdown>()) };
        let outcome = objc2::rc::autoreleasepool(|_| {
            show_ns_menu(&pending.anchor, pending.origin, &pending.items)
        });
        (pending.callback)(outcome);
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

    fn ns_string(text: &str) -> Option<*mut AnyObject> {
        let cls = AnyClass::get(c"NSString")?;
        let sanitized = text.replace('\0', "");
        let cstr = CString::new(sanitized).ok()?;
        // SAFETY: stringWithUTF8String: takes a valid NUL-terminated UTF-8 string.
        let obj: *mut AnyObject = unsafe { msg_send![cls, stringWithUTF8String: cstr.as_ptr()] };
        (!obj.is_null()).then_some(obj)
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
