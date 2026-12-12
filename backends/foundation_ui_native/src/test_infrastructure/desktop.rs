//! Launch a desktop fixture and delegate inspection to the window inspector.

use std::process::{Command, ExitStatus};

pub use foundation_gpui::inspection::{
    BorderSample, DesktopError, ElementBounds, ElementObservation, ElementRole, ElementSelector,
    PixelSample, TextChange, WindowCapture, WindowInspector, WindowObservation, WindowRequest,
    WindowStep,
};

/// A supervised desktop process with its native observer.
///
/// The fixture launch and stop behavior stays here. Every observation
/// capability delegates to [`WindowInspector`].
pub struct DesktopApplication {
    inspector: WindowInspector,
}

impl DesktopApplication {
    /// Prepare the packaged observer and open the supplied application command.
    ///
    /// # Errors
    /// The observer could not be prepared or the application could not start.
    pub async fn launch(command: Command) -> Result<Self, DesktopError> {
        Ok(Self {
            inspector: WindowInspector::launch(command).await?,
        })
    }

    /// Return the owned process identifier.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.inspector.id()
    }

    /// Wait for the requested conditions and capture the matching window.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or observation failed.
    pub async fn observe(
        &mut self,
        request: WindowRequest,
    ) -> Result<WindowObservation, DesktopError> {
        self.inspector.observe(request).await
    }

    /// Stop the owned process and wait for it to exit.
    ///
    /// # Errors
    /// Cannot signal or reap the process.
    pub async fn shutdown(self) -> Result<ExitStatus, DesktopError> {
        self.inspector.shutdown().await
    }
}
