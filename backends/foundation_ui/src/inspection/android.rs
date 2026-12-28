//! Android inspection adapter for [`crate::inspection::InspectionBackend`].
//!
//! This module converts Android accessibility and Compose semantics reports into shared
//! [`ControlTree`] and [`Snapshot`] records with `WindowPixels` coordinates.

use core::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use foundation_inspect::shared::Snapshot;
use foundation_inspect::window::{CoordinateSpace, WindowFacts, WindowSource};

use crate::inspection::driver::{
    ActionReceipt, Capabilities, ControlNode, ControlRole, ControlTree, DriverError, DriverLimits,
    EvidenceFamily, ObservationRequest, Scope, SessionId, TargetedAction, ViewRevision,
    PROTOCOL_VERSION,
};
use crate::inspection::{
    convert_mobile_report_to_facts, convert_mobile_report_to_snapshot,
    convert_mobile_report_to_tree, mobile_supported_actions, validate_mobile_action_input,
    InspectionBackend, MobileTreeContext,
};

pub use crate::inspection::{
    MobileActionReceipt, MobileControlNodeReport, MobileControlReport, MobileDeviceBridge,
};

/// Configuration for one [`AndroidInspectionBackend`] session.
#[derive(Clone, Debug)]
pub struct AndroidInspectionConfig {
    /// Session identifier assigned by the caller.
    pub session_id: SessionId,
    /// Named window exposed through the inspection protocol.
    pub window_name: String,
    /// Fallback display density scale factor used when a report omits a positive scale factor.
    pub scale_factor: f64,
    /// Operational limits for this inspection driver session.
    pub driver_limits: DriverLimits,
    /// Whether this session permits foreground activation.
    pub supports_foreground_activation: bool,
    /// Whether the bridged Android host reports separate hit-test bounds.
    pub supports_hit_bounds: bool,
    /// Whether the bridged Android host reports explicit focus order.
    pub supports_focus_order: bool,
}

impl AndroidInspectionConfig {
    /// Create an Android inspection configuration with preserved foreground state.
    #[must_use]
    pub fn new(session_id: SessionId, window_name: impl Into<String>) -> Self {
        Self {
            session_id,
            window_name: window_name.into(),
            scale_factor: 1.0,
            driver_limits: DriverLimits::default(),
            supports_foreground_activation: false,
            supports_hit_bounds: false,
            supports_focus_order: false,
        }
    }

    /// Set the fallback coordinate scale factor.
    #[must_use]
    pub const fn with_scale_factor(mut self, scale_factor: f64) -> Self {
        self.scale_factor = scale_factor;
        self
    }

    /// Override the inspection driver limits.
    #[must_use]
    pub const fn with_driver_limits(mut self, driver_limits: DriverLimits) -> Self {
        self.driver_limits = driver_limits;
        self
    }

    /// Set whether this session allows foreground activation.
    #[must_use]
    pub const fn with_foreground_activation(mut self, allowed: bool) -> Self {
        self.supports_foreground_activation = allowed;
        self
    }

    /// Set whether the Android host reports separate hit-test bounds.
    #[must_use]
    pub const fn with_hit_bounds(mut self, supported: bool) -> Self {
        self.supports_hit_bounds = supported;
        self
    }

    /// Set whether the Android host reports explicit focus order.
    #[must_use]
    pub const fn with_focus_order(mut self, supported: bool) -> Self {
        self.supports_focus_order = supported;
        self
    }
}

/// Map an Android accessibility class, Compose semantics role, or canonical role to [`ControlRole`].
///
/// The second tuple field is true when the role represents a password input whose value
/// must stay redacted.
#[must_use]
pub fn map_android_role(role: &str) -> (ControlRole, bool) {
    let normalized = role.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "window" | "android.view.window" => (ControlRole::Window, false),
        "region" | "android.view.view" => (ControlRole::Region, false),
        "group"
        | "android.view.viewgroup"
        | "android.widget.linearlayout"
        | "android.widget.framelayout" => (ControlRole::Group, false),
        "heading" => (ControlRole::Heading, false),
        "text" | "android.widget.textview" => (ControlRole::Text, false),
        "button" | "android.widget.button" | "android.widget.imagebutton" => {
            (ControlRole::Button, false)
        }
        "link" => (ControlRole::Link, false),
        "text-input" | "edit-text" | "android.widget.edittext" => (ControlRole::TextInput, false),
        "password" | "secure-text-input" | "secure-text-field" => (ControlRole::TextInput, true),
        "checkbox" | "android.widget.checkbox" => (ControlRole::Checkbox, false),
        "radio" | "radio-button" | "android.widget.radiobutton" => (ControlRole::Radio, false),
        "switch" | "toggle" | "android.widget.switch" | "android.widget.togglebutton" => {
            (ControlRole::Switch, false)
        }
        "list" | "android.widget.listview" | "androidx.recyclerview.widget.recyclerview" => {
            (ControlRole::List, false)
        }
        "list-item" => (ControlRole::ListItem, false),
        "menu" => (ControlRole::Menu, false),
        "menu-item" => (ControlRole::MenuItem, false),
        "tab" => (ControlRole::Tab, false),
        "tab-list" | "android.widget.tabwidget" => (ControlRole::TabList, false),
        "dialog" | "android.app.alertdialog" => (ControlRole::Dialog, false),
        "image" | "android.widget.imageview" => (ControlRole::Image, false),
        "scroll-area" | "android.widget.scrollview" | "android.widget.horizontalscrollview" => {
            (ControlRole::ScrollArea, false)
        }
        "toolbar" | "android.widget.toolbar" | "androidx.appcompat.widget.toolbar" => {
            (ControlRole::Toolbar, false)
        }
        "slider" | "android.widget.seekbar" => (ControlRole::Slider, false),
        "progress" | "android.widget.progressbar" => (ControlRole::Progress, false),
        "" => (ControlRole::Unknown, false),
        _ => (ControlRole::Custom(role.trim().to_owned()), false),
    }
}

/// Convert an Android [`MobileControlReport`] into a shared [`ControlTree`] in `WindowPixels`.
#[must_use]
pub fn convert_android_report_to_tree(
    report: &MobileControlReport,
    session_id: SessionId,
    window_name: impl Into<String>,
    view_revision: ViewRevision,
    default_scale_factor: f64,
    scope: &Scope,
) -> ControlTree {
    convert_mobile_report_to_tree(
        report,
        MobileTreeContext {
            session_id,
            window_name: window_name.into(),
            view_revision,
            coordinates: CoordinateSpace::WindowPixels,
            default_scale_factor,
        },
        scope,
        map_android_role,
    )
}

/// Convert an Android [`MobileControlReport`] into versioned [`WindowFacts`].
#[must_use]
pub fn convert_android_report_to_facts(
    report: &MobileControlReport,
    target: impl Into<String>,
) -> WindowFacts {
    convert_mobile_report_to_facts(
        report,
        WindowSource::Android,
        target,
        CoordinateSpace::WindowPixels,
    )
}

/// Convert an Android [`MobileControlReport`] into a shared [`Snapshot`] with explicit unavailability.
#[must_use]
pub fn convert_android_report_to_snapshot(
    report: &MobileControlReport,
    target: impl Into<String>,
    include_accessibility_tree: bool,
) -> Snapshot {
    convert_mobile_report_to_snapshot(
        report,
        WindowSource::Android,
        target,
        CoordinateSpace::WindowPixels,
        include_accessibility_tree,
        "Android",
    )
}

/// Android [`InspectionBackend`] that routes discovery, input, and observation to a [`MobileDeviceBridge`].
pub struct AndroidInspectionBackend<B> {
    config: AndroidInspectionConfig,
    bridge: B,
    revision: AtomicU64,
    disconnected: AtomicBool,
}

impl<B> AndroidInspectionBackend<B> {
    /// Create an Android inspection backend bound to the supplied configuration and device bridge.
    #[must_use]
    pub const fn new(config: AndroidInspectionConfig, bridge: B) -> Self {
        Self {
            config,
            bridge,
            revision: AtomicU64::new(1),
            disconnected: AtomicBool::new(false),
        }
    }

    /// Borrow the immutable configuration for this Android backend.
    #[must_use]
    pub const fn config(&self) -> &AndroidInspectionConfig {
        &self.config
    }

    /// Borrow the underlying Android device bridge.
    #[must_use]
    pub const fn bridge(&self) -> &B {
        &self.bridge
    }

    /// Return true after this session disconnects.
    #[must_use]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }

    fn current_revision(&self) -> ViewRevision {
        ViewRevision::new(self.revision.load(Ordering::Acquire))
    }

    fn next_revision(&self) -> ViewRevision {
        let previous = self.revision.fetch_add(1, Ordering::AcqRel);
        ViewRevision::new(previous.saturating_add(1))
    }

    fn ensure_connected(&self) -> Result<(), DriverError> {
        if self.is_disconnected() {
            return Err(DriverError::Disconnected);
        }
        Ok(())
    }
}

impl<B: MobileDeviceBridge> InspectionBackend for AndroidInspectionBackend<B> {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        let supports_foreground_activation = self.config.supports_foreground_activation;
        let supports_hit_bounds = self.config.supports_hit_bounds;
        let supports_focus_order = self.config.supports_focus_order;
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Android,
            supported_actions: mobile_supported_actions(),
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation,
            supports_hit_bounds,
            supports_focus_order,
            platform_notes: vec![
                "Backed by Android MobileDeviceBridge in WindowPixels without foreground activation."
                    .to_owned(),
            ],
        }))
    }

    async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError> {
        self.ensure_connected()?;
        if scope.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }

        let report = self
            .bridge
            .fetch_control_report(&scope.window_name, scope.include_hidden)
            .await?;
        Ok(convert_android_report_to_tree(
            &report,
            self.config.session_id.clone(),
            self.config.window_name.clone(),
            self.current_revision(),
            self.config.scale_factor,
            &scope,
        ))
    }

    async fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> Result<ActionReceipt, DriverError> {
        self.ensure_connected()?;
        if !action.preserve_foreground && !self.config.supports_foreground_activation {
            return Err(DriverError::ForegroundActivationDenied);
        }
        validate_mobile_action_input(&action.action)?;

        let target_id = resolved_target
            .author_name
            .as_deref()
            .unwrap_or(&resolved_target.handle.control_id);
        let outcome = self
            .bridge
            .perform_action(
                &self.config.window_name,
                target_id,
                &action.action,
                action.preserve_foreground,
            )
            .await?;
        let view_revision = self.next_revision();

        Ok(ActionReceipt {
            requested_action: action.action.kind(),
            resolved_target: resolved_target.handle.clone(),
            delivered_event_count: outcome.delivered_event_count,
            observed_change: outcome.observed_change,
            view_revision,
            foreground_preserved: outcome.foreground_preserved && action.preserve_foreground,
        })
    }

    async fn observe(&self, request: ObservationRequest) -> Result<Snapshot, DriverError> {
        self.ensure_connected()?;
        if request.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }

        let report = self
            .bridge
            .fetch_control_report(&request.window_name, false)
            .await?;
        Ok(convert_android_report_to_snapshot(
            &report,
            request.window_name,
            request.include_accessibility_tree,
        ))
    }

    async fn on_disconnect(&self) {
        if !self.disconnected.swap(true, Ordering::AcqRel) {
            self.bridge.disconnect().await;
        }
    }
}
