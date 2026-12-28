//! Render a Foundation view in a native desktop window.

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod action_transport;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use action_transport::HttpActionTransport;
mod carousel;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod host;
mod keyboard;
mod modal;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub mod native_picker;
mod responsive_tabs;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod stream;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub mod style;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub mod system_notifications;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub mod telemetry;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod text_system;
mod view;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use host::{
    Bounds, GeneratedTheme, LaunchAssets, LiveDesktopConfig, LiveDesktopReload, LiveDesktopRoute,
    RemoteRegion, TitlebarOptions, WindowBounds, WindowOptions, point, px, run_action,
    run_combined_action, run_frame, run_index, run_live_remote_action, run_remote_action,
    run_remote_action_with_streams, run_remote_view, size,
};

#[cfg(all(
    feature = "desktop-test-control",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
pub use host::{DesktopControl, DesktopReplyHold};

#[cfg(all(
    feature = "desktop-headless-tests",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
pub use host::HeadlessDesktop;

#[cfg(all(feature = "desktop-headless-tests", target_os = "macos"))]
pub use host::{VisualAppearance, VisualDesktop, VisualDesktopOptions};

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use native_picker::{
    FallbackNativePickerBackend, IMAGE_FILE_EXTENSIONS, NATIVE_DROPDOWN_CLASS, NATIVE_PICKER_CLASS,
    NATIVE_PICKER_COLOR_CLASS, NATIVE_PICKER_FONT_CLASS, NATIVE_PICKER_OPEN_FILE_CLASS,
    NATIVE_PICKER_OPEN_FILES_CLASS, NATIVE_PICKER_OPEN_FOLDER_CLASS,
    NATIVE_PICKER_OPEN_IMAGE_CLASS, NATIVE_PICKER_SAVE_FILE_CLASS, NativeMenuRequest,
    NativePickerBackend, NativePickerOutcome,
};

#[cfg(target_os = "macos")]
pub use native_picker::AppKitNativePickerBackend;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use stream::DesktopStreams;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use system_notifications::{
    NotificationAuthorization, NotificationDeliveryOutcome, PlatformNotificationBackend,
    RecordingNotificationBackend, SYSTEM_NOTIFICATION_BODY_CLASS,
    SYSTEM_NOTIFICATION_PERMISSION_BUTTON_CLASS, SYSTEM_NOTIFICATION_REQUEST_CLASS,
    SYSTEM_NOTIFICATION_SEND_BUTTON_CLASS, SYSTEM_NOTIFICATION_TITLE_CLASS,
    SystemNotificationBackend, SystemNotificationConfig, SystemNotificationController,
    SystemNotificationError, SystemNotificationRequest,
};

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub use text_system::{
    FoundationTextSystem, FoundationTextSystemConfig, TextSystemPlatform, desktop_application,
    desktop_platform_with_text_system,
};

use derive_more::{Display, Error};
use foundation_ui_wire::{OwnedFrame, Platform, WireLimits};

use crate::{CoreError, EventInput, NativeCore};
pub use carousel::DesktopCarouselKey;
pub use keyboard::{DesktopControlKey, DesktopPickerFocus};
pub use modal::DesktopModalFocus;
use view::DesktopUpdate;
pub use view::{DesktopDirection, DesktopNode, DesktopView};

/// A desktop action has a valid reply only if the host can present its view.
#[derive(Debug, Display, Error)]
pub enum DesktopError {
    #[display("The native core must select the desktop platform")]
    WrongPlatform,
    #[display("The action did not return a desktop view frame")]
    MissingFrame,
    #[display("The desktop application exited before it opened a window")]
    NotOpened,
    #[display("Desktop action failed: {_0}")]
    Action(#[error(source)] CoreError),
    #[display("Invalid desktop frame: {detail}")]
    Frame { detail: String },
    #[display("Unsupported desktop view operation: {operation}")]
    Unsupported { operation: &'static str },
    #[display("Desktop live stream failed: {detail}")]
    Stream { detail: String },
    #[display("Cannot load the desktop launch assets: {detail}")]
    Launch { detail: String },
    #[display("Cannot open the desktop window: {detail}")]
    Window { detail: String },
}

#[cfg(all(
    feature = "visual-inspect",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
impl From<crate::inspect::VisualCompareError> for DesktopError {
    fn from(error: crate::inspect::VisualCompareError) -> Self {
        Self::Window {
            detail: error.detail,
        }
    }
}

impl DesktopView {
    /// Obtain the complete desktop view from a registered Foundation action.
    ///
    /// # Errors
    ///
    /// Rejects an incompatible native platform, action error, or invalid frame.
    pub async fn from_action(core: &NativeCore, reference: String) -> Result<Self, DesktopError> {
        Self::from_event(core, reference, EventInput::receiving_view()).await
    }

    /// Obtain the new view for an interaction.
    ///
    /// # Errors
    ///
    /// Rejects an incompatible platform, failed action, or invalid reply frame.
    pub async fn from_event(
        core: &NativeCore,
        reference: String,
        event: EventInput,
    ) -> Result<Self, DesktopError> {
        let frame = reply(core, reference, event).await?;
        Self::from_frame(&frame, core.limits())
    }
}

impl DesktopUpdate {
    async fn from_event(
        core: &NativeCore,
        reference: String,
        event: EventInput,
    ) -> Result<Self, DesktopError> {
        let frame = reply(core, reference, event).await?;
        Self::from_frame(&frame, core.limits())
    }
}

async fn reply(
    core: &NativeCore,
    reference: String,
    event: EventInput,
) -> Result<OwnedFrame, DesktopError> {
    if core.platform() != Platform::Desktop {
        return Err(DesktopError::WrongPlatform);
    }
    let bytes = core
        .trigger(reference, event)
        .await
        .map_err(DesktopError::Action)?
        .ok_or(DesktopError::MissingFrame)?;
    verify_reply_frame(bytes, core.limits())
}

fn verify_reply_frame(bytes: Vec<u8>, limits: &WireLimits) -> Result<OwnedFrame, DesktopError> {
    OwnedFrame::new(bytes, limits).map_err(|error| DesktopError::Frame {
        detail: error.to_string(),
    })
}
