//! Native operating system notification permission and delivery for the desktop host.

use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
    time::Duration,
};

use derive_more::{Display, Error};

use super::DesktopNode;
use crate::desktop::keyboard::has_class;

/// Semantic class placed on hidden nodes that request a native system notification.
pub const SYSTEM_NOTIFICATION_REQUEST_CLASS: &str = "system-notification-request";

/// Semantic class placed on the child text node that carries the notification title.
pub const SYSTEM_NOTIFICATION_TITLE_CLASS: &str = "system-notification-title";

/// Semantic class placed on the child text node that carries the notification body.
pub const SYSTEM_NOTIFICATION_BODY_CLASS: &str = "system-notification-body";

/// Semantic class placed on buttons that request operating system notification permission.
pub const SYSTEM_NOTIFICATION_PERMISSION_BUTTON_CLASS: &str =
    "system-notification-request-permission";

/// Semantic class placed on buttons that send a live operating system notification.
pub const SYSTEM_NOTIFICATION_SEND_BUTTON_CLASS: &str = "system-notification-send";

/// Default timeout for waiting on an asynchronous operating system permission callback.
///
/// Thirty seconds gives the user time to respond to a system permission dialog without
/// stalling a background worker indefinitely.
const DEFAULT_PERMISSION_TIMEOUT: Duration = Duration::from_secs(30);

/// Configuration limits for native system notification operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SystemNotificationConfig {
    /// Maximum wait time for an asynchronous operating system permission callback.
    pub permission_timeout: Duration,
}

impl Default for SystemNotificationConfig {
    fn default() -> Self {
        Self {
            permission_timeout: DEFAULT_PERMISSION_TIMEOUT,
        }
    }
}

impl SystemNotificationConfig {
    /// Override the wait time for an operating system permission callback.
    #[must_use]
    pub const fn with_permission_timeout(mut self, timeout: Duration) -> Self {
        self.permission_timeout = timeout;
        self
    }
}

/// A native operating system notification request extracted from a desktop view.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemNotificationRequest {
    /// Stable identifier used to prevent duplicate delivery across view updates.
    pub id: String,
    /// Short notification title shown by the operating system.
    pub title: String,
    /// Supporting notification body text.
    pub body: String,
}

/// Operating system authorization state for native notifications.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotificationAuthorization {
    /// The operating system has not asked the user for permission yet.
    NotDetermined,
    /// The user or system policy denied notification delivery.
    Denied,
    /// The operating system allows notification delivery.
    Authorized,
}

/// Result of processing one system notification request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotificationDeliveryOutcome {
    /// The backend delivered the notification to the operating system.
    Delivered,
    /// Notification permission is denied, so no notification was delivered.
    Denied,
}

/// Error returned by a system notification backend.
#[derive(Clone, Debug, Display, Error, Eq, PartialEq)]
pub enum SystemNotificationError {
    /// Querying or requesting operating system permission failed.
    #[display("System notification permission check failed: {detail}")]
    Authorization { detail: String },
    /// Delivering the notification to the operating system failed.
    #[display("System notification delivery failed: {detail}")]
    Delivery { detail: String },
}

/// Injectable platform backend for operating system notification permission and delivery.
pub trait SystemNotificationBackend: Send + Sync {
    /// Read the current operating system notification authorization status.
    ///
    /// # Errors
    ///
    /// Returns an error if the operating system status cannot be queried.
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError>;

    /// Request notification authorization from the operating system.
    ///
    /// # Errors
    ///
    /// Returns an error if the operating system permission prompt fails.
    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError>;

    /// Deliver one notification to the operating system notification center.
    ///
    /// # Errors
    ///
    /// Returns an error if the operating system cannot deliver the notification.
    fn deliver(&self, request: &SystemNotificationRequest) -> Result<(), SystemNotificationError>;
}

#[derive(Debug)]
struct RecordingState {
    authorization: NotificationAuthorization,
    prompt_result: NotificationAuthorization,
    status_checks: usize,
    permission_requests: usize,
    delivered: Vec<SystemNotificationRequest>,
}

/// In-memory notification backend for headless hosts and tests.
///
/// Records every status check, permission prompt, and delivery without touching the
/// operating system.
#[derive(Debug)]
pub struct RecordingNotificationBackend {
    state: Mutex<RecordingState>,
}

impl RecordingNotificationBackend {
    /// Create a recording backend with an initial status and prompt result.
    #[must_use]
    pub fn new(
        initial: NotificationAuthorization,
        prompt_result: NotificationAuthorization,
    ) -> Self {
        Self {
            state: Mutex::new(RecordingState {
                authorization: initial,
                prompt_result,
                status_checks: 0,
                permission_requests: 0,
                delivered: Vec::new(),
            }),
        }
    }

    /// Create a pre-authorized recording backend for headless desktop surfaces.
    #[must_use]
    pub fn authorized() -> Self {
        Self::new(
            NotificationAuthorization::Authorized,
            NotificationAuthorization::Authorized,
        )
    }

    /// Return how many times `authorization_status` ran.
    #[must_use]
    pub fn status_checks(&self) -> usize {
        self.state.lock().map_or(0, |guard| guard.status_checks)
    }

    /// Return how many times `request_authorization` ran.
    #[must_use]
    pub fn permission_requests(&self) -> usize {
        self.state
            .lock()
            .map_or(0, |guard| guard.permission_requests)
    }

    /// Return the current authorization state stored by the mock backend.
    #[must_use]
    pub fn authorization(&self) -> NotificationAuthorization {
        self.state
            .lock()
            .map_or(NotificationAuthorization::Denied, |guard| {
                guard.authorization
            })
    }

    /// Return every delivered notification in order.
    #[must_use]
    pub fn delivered(&self) -> Vec<SystemNotificationRequest> {
        self.state
            .lock()
            .map_or_else(|_| Vec::new(), |guard| guard.delivered.clone())
    }
}

impl SystemNotificationBackend for RecordingNotificationBackend {
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| SystemNotificationError::Authorization {
                detail: "Recording backend lock is poisoned".into(),
            })?;
        guard.status_checks += 1;
        Ok(guard.authorization)
    }

    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| SystemNotificationError::Authorization {
                detail: "Recording backend lock is poisoned".into(),
            })?;
        guard.permission_requests += 1;
        guard.authorization = guard.prompt_result;
        Ok(guard.authorization)
    }

    fn deliver(&self, request: &SystemNotificationRequest) -> Result<(), SystemNotificationError> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| SystemNotificationError::Delivery {
                detail: "Recording backend lock is poisoned".into(),
            })?;
        guard.delivered.push(request.clone());
        Ok(())
    }
}

/// Coordinates permission checks, prompting, deduplication, and delivery.
pub struct SystemNotificationController {
    backend: Arc<dyn SystemNotificationBackend>,
    cached_authorization: Option<NotificationAuthorization>,
    dispatched_ids: BTreeSet<String>,
}

impl SystemNotificationController {
    /// Build a controller backed by the supplied platform or mock implementation.
    #[must_use]
    pub fn new(backend: Arc<dyn SystemNotificationBackend>) -> Self {
        Self {
            backend,
            cached_authorization: None,
            dispatched_ids: BTreeSet::new(),
        }
    }

    /// Build a controller wired to the current operating system backend.
    #[must_use]
    pub fn platform_default() -> Self {
        Self::new(Arc::new(PlatformNotificationBackend::default()))
    }

    /// Build a controller backed by an in-memory recorder for headless hosts.
    #[must_use]
    pub fn headless_default() -> Self {
        Self::new(Arc::new(RecordingNotificationBackend::authorized()))
    }

    /// Extract all system notification requests present in a desktop view tree.
    #[must_use]
    pub fn collect_requests(root: &DesktopNode) -> Vec<SystemNotificationRequest> {
        let mut requests = Vec::new();
        collect_request_nodes(root, &mut requests);
        requests
    }

    /// Collect requests that have not been dispatched yet and mark their identifiers as seen.
    pub fn collect_pending(&mut self, root: &DesktopNode) -> Vec<SystemNotificationRequest> {
        Self::collect_requests(root)
            .into_iter()
            .filter(|request| self.dispatched_ids.insert(request.id.clone()))
            .collect()
    }

    /// Collect every new request in the view tree and dispatch each one in order.
    pub fn reconcile(
        &mut self,
        root: &DesktopNode,
    ) -> Vec<(
        SystemNotificationRequest,
        Result<NotificationDeliveryOutcome, SystemNotificationError>,
    )> {
        let pending = self.collect_pending(root);
        pending
            .into_iter()
            .map(|request| {
                let outcome = self.dispatch(&request);
                (request, outcome)
            })
            .collect()
    }

    /// Request operating system notification authorization directly and cache the outcome.
    ///
    /// # Errors
    ///
    /// Returns an error if the operating system permission prompt fails.
    pub fn request_permission(
        &mut self,
    ) -> Result<NotificationAuthorization, SystemNotificationError> {
        let status = self.backend.request_authorization()?;
        self.cached_authorization = Some(status);
        Ok(status)
    }

    /// Check permission, prompt once if undetermined, and deliver one notification.
    ///
    /// # Errors
    ///
    /// Returns an error if the backend fails during permission lookup, prompting, or delivery.
    pub fn dispatch(
        &mut self,
        request: &SystemNotificationRequest,
    ) -> Result<NotificationDeliveryOutcome, SystemNotificationError> {
        let authorization = match self.cached_authorization {
            Some(NotificationAuthorization::Authorized) => NotificationAuthorization::Authorized,
            _ => match self.backend.authorization_status()? {
                NotificationAuthorization::Authorized => {
                    self.cached_authorization = Some(NotificationAuthorization::Authorized);
                    NotificationAuthorization::Authorized
                }
                NotificationAuthorization::NotDetermined => {
                    let granted = self.backend.request_authorization()?;
                    self.cached_authorization = Some(granted);
                    granted
                }
                NotificationAuthorization::Denied => {
                    self.cached_authorization = Some(NotificationAuthorization::Denied);
                    NotificationAuthorization::Denied
                }
            },
        };

        if authorization != NotificationAuthorization::Authorized {
            return Ok(NotificationDeliveryOutcome::Denied);
        }

        self.backend.deliver(request)?;
        Ok(NotificationDeliveryOutcome::Delivered)
    }
}

fn collect_request_nodes(node: &DesktopNode, out: &mut Vec<SystemNotificationRequest>) {
    if has_class(node, SYSTEM_NOTIFICATION_REQUEST_CLASS) {
        if let Some(id) = node.name() {
            let title = node
                .children()
                .iter()
                .find(|child| has_class(child, SYSTEM_NOTIFICATION_TITLE_CLASS))
                .and_then(DesktopNode::text)
                .unwrap_or_default()
                .to_owned();
            let body = node
                .children()
                .iter()
                .find(|child| has_class(child, SYSTEM_NOTIFICATION_BODY_CLASS))
                .and_then(DesktopNode::text)
                .unwrap_or_default()
                .to_owned();
            out.push(SystemNotificationRequest {
                id: id.to_owned(),
                title,
                body,
            });
            return;
        }
    }
    for child in node.children() {
        collect_request_nodes(child, out);
    }
}

/// Native operating system notification backend for macOS, Linux, and Windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlatformNotificationBackend {
    config: SystemNotificationConfig,
}

impl PlatformNotificationBackend {
    /// Build a platform backend with custom limits.
    #[must_use]
    pub const fn with_config(config: SystemNotificationConfig) -> Self {
        Self { config }
    }

    /// Read the active configuration limits.
    #[must_use]
    pub const fn config(&self) -> SystemNotificationConfig {
        self.config
    }
}

#[cfg(target_os = "macos")]
impl SystemNotificationBackend for PlatformNotificationBackend {
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        macos::authorization_status(self.config.permission_timeout)
    }

    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        macos::request_authorization(self.config.permission_timeout)
    }

    fn deliver(&self, request: &SystemNotificationRequest) -> Result<(), SystemNotificationError> {
        macos::deliver(request, self.config.permission_timeout)
    }
}

#[cfg(target_os = "linux")]
impl SystemNotificationBackend for PlatformNotificationBackend {
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Authorized)
    }

    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Authorized)
    }

    fn deliver(&self, request: &SystemNotificationRequest) -> Result<(), SystemNotificationError> {
        let output = std::process::Command::new("notify-send")
            .arg("--")
            .arg(&request.title)
            .arg(&request.body)
            .output()
            .map_err(|error| SystemNotificationError::Delivery {
                detail: format!("Cannot run notify-send: {error}"),
            })?;
        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(SystemNotificationError::Delivery {
                detail: format!(
                    "notify-send exited with {}: {}",
                    output.status,
                    stderr.trim()
                ),
            })
        }
    }
}

#[cfg(target_os = "windows")]
impl SystemNotificationBackend for PlatformNotificationBackend {
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Authorized)
    }

    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Authorized)
    }

    fn deliver(&self, request: &SystemNotificationRequest) -> Result<(), SystemNotificationError> {
        let script = concat!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; ",
            "[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null; ",
            "$title = [System.Security.SecurityElement]::Escape($env:EWE_NOTIF_TITLE); ",
            "$body = [System.Security.SecurityElement]::Escape($env:EWE_NOTIF_BODY); ",
            "$xml = New-Object Windows.Data.Xml.Dom.XmlDocument; ",
            "$xml.LoadXml(\"<toast><visual><binding template='ToastText02'><text id='1'>$title</text><text id='2'>$body</text></binding></visual></toast>\"); ",
            "$toast = New-Object Windows.UI.Notifications.ToastNotification $xml; ",
            "[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('FoundationUI').Show($toast)"
        );
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("EWE_NOTIF_TITLE", &request.title)
            .env("EWE_NOTIF_BODY", &request.body)
            .output()
            .map_err(|error| SystemNotificationError::Delivery {
                detail: format!("Cannot run PowerShell toast notifier: {error}"),
            })?;
        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(SystemNotificationError::Delivery {
                detail: format!(
                    "PowerShell toast notifier exited with {}: {}",
                    output.status,
                    stderr.trim()
                ),
            })
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
impl SystemNotificationBackend for PlatformNotificationBackend {
    fn authorization_status(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Denied)
    }

    fn request_authorization(&self) -> Result<NotificationAuthorization, SystemNotificationError> {
        Ok(NotificationAuthorization::Denied)
    }

    fn deliver(&self, _request: &SystemNotificationRequest) -> Result<(), SystemNotificationError> {
        Err(SystemNotificationError::Delivery {
            detail: "Native system notifications are not supported on this platform".into(),
        })
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        ffi::{CStr, CString, c_char, c_void},
        process::Command,
        ptr,
        sync::{Arc, Mutex, mpsc},
        time::Duration,
    };

    use objc2::{
        msg_send,
        runtime::{AnyClass, AnyObject, Bool},
    };

    use super::{NotificationAuthorization, SystemNotificationError, SystemNotificationRequest};

    const BLOCK_HAS_COPY_DISPOSE: i32 = 1 << 25;
    const UN_AUTH_OPTION_BADGE: usize = 1 << 0;
    const UN_AUTH_OPTION_SOUND: usize = 1 << 1;
    const UN_AUTH_OPTION_ALERT: usize = 1 << 2;
    const UN_AUTH_OPTIONS: usize =
        UN_AUTH_OPTION_BADGE | UN_AUTH_OPTION_SOUND | UN_AUTH_OPTION_ALERT;

    unsafe extern "C" {
        static _NSConcreteStackBlock: c_void;
    }

    #[repr(C)]
    struct BlockDescriptor {
        reserved: usize,
        size: usize,
        copy: unsafe extern "C" fn(*mut c_void, *const c_void),
        dispose: unsafe extern "C" fn(*mut c_void),
    }

    #[repr(C)]
    struct BlockLiteral<Invoke, State> {
        isa: *const c_void,
        flags: i32,
        reserved: i32,
        invoke: Invoke,
        descriptor: *const BlockDescriptor,
        state: *const State,
    }

    unsafe extern "C" fn copy_arc_state<Invoke, State>(dst: *mut c_void, src: *const c_void) {
        // SAFETY: Objective-C copies BlockLiteral<Invoke, State> into dst before calling copy.
        let src_block = unsafe { &*(src.cast::<BlockLiteral<Invoke, State>>()) };
        let dst_block = unsafe { &mut *(dst.cast::<BlockLiteral<Invoke, State>>()) };
        dst_block.state = src_block.state;
        if !src_block.state.is_null() {
            // SAFETY: state points to an Arc<State> kept alive by the source block.
            unsafe { Arc::increment_strong_count(src_block.state) };
        }
    }

    unsafe extern "C" fn dispose_arc_state<Invoke, State>(block: *mut c_void) {
        // SAFETY: Objective-C passes the heap-copied BlockLiteral<Invoke, State> on release.
        let block = unsafe { &*(block.cast::<BlockLiteral<Invoke, State>>()) };
        if !block.state.is_null() {
            // SAFETY: Matches the increment performed in copy_arc_state.
            unsafe { Arc::decrement_strong_count(block.state) };
        }
    }

    type StatusSender = Mutex<Option<mpsc::Sender<NotificationAuthorization>>>;
    type GrantSender = Mutex<Option<mpsc::Sender<Result<NotificationAuthorization, String>>>>;
    type DeliverySender = Mutex<Option<mpsc::Sender<Result<(), String>>>>;

    type StatusInvoke = unsafe extern "C" fn(*mut c_void, *mut AnyObject);
    type GrantInvoke = unsafe extern "C" fn(*mut c_void, Bool, *mut AnyObject);
    type DeliveryInvoke = unsafe extern "C" fn(*mut c_void, *mut AnyObject);

    unsafe extern "C" fn invoke_status(block: *mut c_void, settings: *mut AnyObject) {
        // SAFETY: Objective-C passes the block pointer and a UNNotificationSettings object.
        let block = unsafe { &*(block.cast::<BlockLiteral<StatusInvoke, StatusSender>>()) };
        let status = if settings.is_null() {
            NotificationAuthorization::NotDetermined
        } else {
            // SAFETY: authorizationStatus returns NSInteger (isize) on UNNotificationSettings.
            let raw: isize = unsafe { msg_send![settings, authorizationStatus] };
            match raw {
                1 => NotificationAuthorization::Denied,
                2..=4 => NotificationAuthorization::Authorized,
                _ => NotificationAuthorization::NotDetermined,
            }
        };
        if !block.state.is_null() {
            // SAFETY: state is a valid Arc<StatusSender> while the block executes.
            let sender = unsafe { &*block.state };
            if let Ok(mut guard) = sender.lock() {
                if let Some(tx) = guard.take() {
                    let _ = tx.send(status);
                }
            }
        }
    }

    unsafe extern "C" fn invoke_grant(block: *mut c_void, granted: Bool, error: *mut AnyObject) {
        // SAFETY: Objective-C passes the block pointer, a BOOL, and an optional NSError.
        let block = unsafe { &*(block.cast::<BlockLiteral<GrantInvoke, GrantSender>>()) };
        let outcome = if !error.is_null() {
            Err(ns_error_description(error))
        } else if granted.as_bool() {
            Ok(NotificationAuthorization::Authorized)
        } else {
            Ok(NotificationAuthorization::Denied)
        };
        if !block.state.is_null() {
            // SAFETY: state is a valid Arc<GrantSender> while the block executes.
            let sender = unsafe { &*block.state };
            if let Ok(mut guard) = sender.lock() {
                if let Some(tx) = guard.take() {
                    let _ = tx.send(outcome);
                }
            }
        }
    }

    unsafe extern "C" fn invoke_delivery(block: *mut c_void, error: *mut AnyObject) {
        // SAFETY: Objective-C passes the block pointer and an optional NSError.
        let block = unsafe { &*(block.cast::<BlockLiteral<DeliveryInvoke, DeliverySender>>()) };
        let outcome = if error.is_null() {
            Ok(())
        } else {
            Err(ns_error_description(error))
        };
        if !block.state.is_null() {
            // SAFETY: state is a valid Arc<DeliverySender> while the block executes.
            let sender = unsafe { &*block.state };
            if let Ok(mut guard) = sender.lock() {
                if let Some(tx) = guard.take() {
                    let _ = tx.send(outcome);
                }
            }
        }
    }

    fn ns_string(text: &str) -> Option<*mut AnyObject> {
        let cls = AnyClass::get(c"NSString")?;
        let sanitized = text.replace('\0', "");
        let cstr = CString::new(sanitized).ok()?;
        // SAFETY: NSString stringWithUTF8String: accepts a valid NUL-terminated UTF-8 pointer.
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

    fn ns_error_description(error: *mut AnyObject) -> String {
        if error.is_null() {
            return "Unknown macOS notification error".into();
        }
        // SAFETY: localizedDescription returns an NSString on NSError.
        let desc: *mut AnyObject = unsafe { msg_send![error, localizedDescription] };
        ns_string_to_rust(desc).unwrap_or_else(|| "Unknown macOS notification error".into())
    }

    fn bundled_notification_center() -> Option<*mut AnyObject> {
        let bundle_cls = AnyClass::get(c"NSBundle")?;
        // SAFETY: mainBundle is a standard class method on NSBundle.
        let main_bundle: *mut AnyObject = unsafe { msg_send![bundle_cls, mainBundle] };
        if main_bundle.is_null() {
            return None;
        }
        // SAFETY: bundleIdentifier and bundlePath return NSString or nil on NSBundle.
        let bundle_id: *mut AnyObject = unsafe { msg_send![main_bundle, bundleIdentifier] };
        let bundle_path: *mut AnyObject = unsafe { msg_send![main_bundle, bundlePath] };
        let has_bundle_id = ns_string_to_rust(bundle_id).is_some_and(|id| !id.is_empty());
        let is_app_bundle = ns_string_to_rust(bundle_path).is_some_and(|path| {
            std::path::Path::new(&path)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        });
        if !has_bundle_id || !is_app_bundle {
            return None;
        }

        if AnyClass::get(c"UNUserNotificationCenter").is_none() {
            let framework_path =
                ns_string("/System/Library/Frameworks/UserNotifications.framework")?;
            // SAFETY: bundleWithPath: and load are standard NSBundle methods.
            let framework: *mut AnyObject =
                unsafe { msg_send![bundle_cls, bundleWithPath: framework_path] };
            if !framework.is_null() {
                let _loaded: Bool = unsafe { msg_send![framework, load] };
            }
        }

        let center_cls = AnyClass::get(c"UNUserNotificationCenter")?;
        // SAFETY: Only called inside a verified .app bundle with a non-empty bundle identifier.
        let center: *mut AnyObject = unsafe { msg_send![center_cls, currentNotificationCenter] };
        (!center.is_null()).then_some(center)
    }

    pub(super) fn authorization_status(
        timeout: Duration,
    ) -> Result<NotificationAuthorization, SystemNotificationError> {
        let Some(center) = bundled_notification_center() else {
            // Unbundled binaries fall back to osascript, which manages its own permission.
            return Ok(NotificationAuthorization::Authorized);
        };

        let (tx, rx) = mpsc::channel::<NotificationAuthorization>();
        let state: Arc<StatusSender> = Arc::new(Mutex::new(Some(tx)));
        let descriptor = BlockDescriptor {
            reserved: 0,
            size: std::mem::size_of::<BlockLiteral<StatusInvoke, StatusSender>>(),
            copy: copy_arc_state::<StatusInvoke, StatusSender>,
            dispose: dispose_arc_state::<StatusInvoke, StatusSender>,
        };
        let mut block = BlockLiteral {
            isa: ptr::addr_of!(_NSConcreteStackBlock),
            flags: BLOCK_HAS_COPY_DISPOSE,
            reserved: 0,
            invoke: invoke_status as StatusInvoke,
            descriptor: ptr::addr_of!(descriptor),
            state: Arc::as_ptr(&state),
        };
        let block_ptr: *mut c_void = ptr::addr_of_mut!(block).cast();
        // SAFETY: block_ptr points to a valid Objective-C stack block with copy/dispose helpers.
        unsafe {
            let (): () = msg_send![center, getNotificationSettingsWithCompletionHandler: block_ptr];
        }

        rx.recv_timeout(timeout)
            .map_err(|error| SystemNotificationError::Authorization {
                detail: format!("Timed out waiting for macOS notification settings: {error}"),
            })
    }

    pub(super) fn request_authorization(
        timeout: Duration,
    ) -> Result<NotificationAuthorization, SystemNotificationError> {
        let Some(center) = bundled_notification_center() else {
            return Ok(NotificationAuthorization::Authorized);
        };

        let (tx, rx) = mpsc::channel::<Result<NotificationAuthorization, String>>();
        let state: Arc<GrantSender> = Arc::new(Mutex::new(Some(tx)));
        let descriptor = BlockDescriptor {
            reserved: 0,
            size: std::mem::size_of::<BlockLiteral<GrantInvoke, GrantSender>>(),
            copy: copy_arc_state::<GrantInvoke, GrantSender>,
            dispose: dispose_arc_state::<GrantInvoke, GrantSender>,
        };
        let mut block = BlockLiteral {
            isa: ptr::addr_of!(_NSConcreteStackBlock),
            flags: BLOCK_HAS_COPY_DISPOSE,
            reserved: 0,
            invoke: invoke_grant as GrantInvoke,
            descriptor: ptr::addr_of!(descriptor),
            state: Arc::as_ptr(&state),
        };
        let block_ptr: *mut c_void = ptr::addr_of_mut!(block).cast();
        // SAFETY: block_ptr points to a valid Objective-C stack block with copy/dispose helpers.
        unsafe {
            let (): () = msg_send![
                center,
                requestAuthorizationWithOptions: UN_AUTH_OPTIONS,
                completionHandler: block_ptr
            ];
        }

        rx.recv_timeout(timeout)
            .map_err(|error| SystemNotificationError::Authorization {
                detail: format!("Timed out waiting for macOS permission prompt: {error}"),
            })?
            .map_err(|detail| SystemNotificationError::Authorization { detail })
    }

    pub(super) fn deliver(
        request: &SystemNotificationRequest,
        timeout: Duration,
    ) -> Result<(), SystemNotificationError> {
        if let Some(center) = bundled_notification_center() {
            return deliver_via_user_notifications(center, request, timeout);
        }
        deliver_via_osascript(request)
    }

    fn deliver_via_user_notifications(
        center: *mut AnyObject,
        request: &SystemNotificationRequest,
        timeout: Duration,
    ) -> Result<(), SystemNotificationError> {
        let content_cls = AnyClass::get(c"UNMutableNotificationContent").ok_or_else(|| {
            SystemNotificationError::Delivery {
                detail: "UNMutableNotificationContent class is unavailable".into(),
            }
        })?;
        let request_cls = AnyClass::get(c"UNNotificationRequest").ok_or_else(|| {
            SystemNotificationError::Delivery {
                detail: "UNNotificationRequest class is unavailable".into(),
            }
        })?;
        let ns_id = ns_string(&request.id).ok_or_else(|| SystemNotificationError::Delivery {
            detail: "Cannot allocate NSString for notification identifier".into(),
        })?;
        let ns_title =
            ns_string(&request.title).ok_or_else(|| SystemNotificationError::Delivery {
                detail: "Cannot allocate NSString for notification title".into(),
            })?;
        let ns_body =
            ns_string(&request.body).ok_or_else(|| SystemNotificationError::Delivery {
                detail: "Cannot allocate NSString for notification body".into(),
            })?;

        // SAFETY: Standard alloc/init/setTitle:/setBody: sequence on UNMutableNotificationContent.
        let content: *mut AnyObject = unsafe {
            let allocated: *mut AnyObject = msg_send![content_cls, alloc];
            let initialized: *mut AnyObject = msg_send![allocated, init];
            let _: () = msg_send![initialized, setTitle: ns_title];
            let _: () = msg_send![initialized, setBody: ns_body];
            initialized
        };
        let nil_trigger: *mut AnyObject = ptr::null_mut();
        // SAFETY: requestWithIdentifier:content:trigger: accepts a nil trigger for immediate display.
        let un_request: *mut AnyObject = unsafe {
            msg_send![
                request_cls,
                requestWithIdentifier: ns_id,
                content: content,
                trigger: nil_trigger
            ]
        };
        // SAFETY: Balance the alloc/init ownership of content after UNNotificationRequest retains it.
        let _: () = unsafe { msg_send![content, release] };
        if un_request.is_null() {
            return Err(SystemNotificationError::Delivery {
                detail: "UNNotificationRequest creation returned nil".into(),
            });
        }

        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        let state: Arc<DeliverySender> = Arc::new(Mutex::new(Some(tx)));
        let descriptor = BlockDescriptor {
            reserved: 0,
            size: std::mem::size_of::<BlockLiteral<DeliveryInvoke, DeliverySender>>(),
            copy: copy_arc_state::<DeliveryInvoke, DeliverySender>,
            dispose: dispose_arc_state::<DeliveryInvoke, DeliverySender>,
        };
        let mut block = BlockLiteral {
            isa: ptr::addr_of!(_NSConcreteStackBlock),
            flags: BLOCK_HAS_COPY_DISPOSE,
            reserved: 0,
            invoke: invoke_delivery as DeliveryInvoke,
            descriptor: ptr::addr_of!(descriptor),
            state: Arc::as_ptr(&state),
        };
        let block_ptr: *mut c_void = ptr::addr_of_mut!(block).cast();
        // SAFETY: block_ptr points to a valid Objective-C stack block with copy/dispose helpers.
        unsafe {
            let (): () = msg_send![
                center,
                addNotificationRequest: un_request,
                withCompletionHandler: block_ptr
            ];
        }

        rx.recv_timeout(timeout)
            .map_err(|error| SystemNotificationError::Delivery {
                detail: format!("Timed out waiting for macOS notification delivery: {error}"),
            })?
            .map_err(|detail| SystemNotificationError::Delivery { detail })
    }

    fn deliver_via_osascript(
        request: &SystemNotificationRequest,
    ) -> Result<(), SystemNotificationError> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg("on run argv\n display notification (item 2 of argv) with title (item 1 of argv)\nend run")
            .arg("--")
            .arg(&request.title)
            .arg(&request.body)
            .output()
            .map_err(|error| SystemNotificationError::Delivery {
                detail: format!("Cannot run osascript: {error}"),
            })?;
        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(SystemNotificationError::Delivery {
                detail: format!("osascript exited with {}: {}", output.status, stderr.trim()),
            })
        }
    }
}
