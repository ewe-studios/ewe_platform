//! Protocol boundary for the Story 11 platform behavior specification.
//!
//! This module declares domain scene presets, raw typed observations, and the protocol trait.
//! Implementations translate domain actions into behavior evaluator calls without assertions.

use foundation_inspect::window::WindowSource;
use foundation_ui::inspection::behavior::{
    FocusOrderCheckConfig, KeyboardParityReport, PlatformPreferenceConfig, PreferenceAuditReport,
    RegionMap, TouchTargetReport,
};

/// Domain scene presets for keyboard traversal and assistive parity checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyboardScenePreset {
    /// Control tree with reachable interactive controls, a disabled button, and an active tab.
    ReachableInteractive,
    /// Control tree with an unreachable control, duplicate stops, cycles, and dangling handles.
    UnreachableAndCyclic,
    /// Control tree with an unnamed button and an authored-versus-platform role mismatch.
    SemanticMismatchAndMissingName,
    /// Empty control tree without any discovered nodes.
    Empty,
}

/// Raw observation returned by one keyboard and assistive parity evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyboardParityObservation {
    /// Whether the inspected control tree stayed identical before and after evaluation.
    pub(crate) tree_unchanged: bool,
    /// Raw parity report produced by the evaluator.
    pub(crate) report: KeyboardParityReport,
}

/// Domain scene presets for native touch target sizing checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TouchTargetPreset {
    /// Control tree where interactive targets meet the platform minimum via hit bounds.
    CompliantWithExpandedHitBounds,
    /// Control tree with an interactive button smaller than the platform minimum.
    UndersizedTarget,
    /// Control tree with an interactive button whose runtime bounds are unavailable.
    MissingBoundsTarget,
}

/// Domain scene presets for text scaling, theme switching, and reduced-motion checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreferenceScenePreset {
    /// Updated snapshot satisfies text scaling, semantic theme colors, and reduced motion.
    CompliantAllPreferences,
    /// Enlarged text scaling causes clipped controls in the updated snapshot.
    ClippedTextScaling,
    /// Appearance switches to dark mode without updating color tokens, and decorative motion stays active.
    StaleColorsAndActiveMotion,
    /// Snapshots omit scaling, appearance, and reduced-motion evidence.
    MissingPreferenceEvidence,
}

/// Domain scene presets for structured region mapping checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RegionScenePreset {
    /// Viewport tree with header, navigation, main, nested toolbar, footer, and one orphan button.
    HierarchicalWithUnmappedControl,
    /// Viewport tree with overlapping sibling sidebar and dialog regions.
    OverlappingSiblingRegions,
    /// Viewport tree with a region that omits measured runtime bounds.
    MissingRegionBounds,
    /// Valid region tree evaluated against a zero-width viewport.
    InvalidViewport,
}

/// Domain protocol implemented by each platform behavior evaluation driver.
pub(crate) trait PlatformBehaviorProtocol {
    /// Run keyboard reachability, focus order, and semantic parity evaluation on a preset scene.
    fn evaluate_keyboard_parity(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: KeyboardScenePreset,
        config: &FocusOrderCheckConfig,
    ) -> KeyboardParityObservation;

    /// Run native touch target evaluation for one platform and preset scene.
    fn evaluate_touch_targets(
        &mut self,
        session_id: &str,
        window_name: &str,
        platform: WindowSource,
        preset: TouchTargetPreset,
        config: &PlatformPreferenceConfig,
    ) -> TouchTargetReport;

    /// Run text scaling, theme switching, and reduced-motion evaluation for one preset scene.
    fn evaluate_preferences(
        &mut self,
        platform: WindowSource,
        preset: PreferenceScenePreset,
        config: &PlatformPreferenceConfig,
    ) -> PreferenceAuditReport;

    /// Build a structured region map for one preset scene.
    fn build_regions(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: RegionScenePreset,
    ) -> RegionMap;
}
