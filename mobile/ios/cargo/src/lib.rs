//! Expose canonical Apple observer source for native test tooling.

/// Shared request and validation types used by Apple observers.
pub const OBSERVATION_MODELS_SOURCE: &str =
    include_str!("../../Sources/EweObservationSupport/ObservationModels.swift");

/// macOS window selection and capture implementation.
pub const MACOS_OBSERVATIONS_SOURCE: &str =
    include_str!("../../Sources/EweMacOSObservations/Observations.swift");

/// macOS observer command entry point.
pub const DESKTOP_OBSERVER_MAIN_SOURCE: &str =
    include_str!("../../Sources/EweDesktopObserver/main.swift");
