//! Command-line activation switch for the shared inspection driver.
//!
//! This module always compiles with zero driver dependencies so release builds
//! can reject `--inspection-driver` before opening any listener or channel.

use core::fmt;

/// The command-line flag that requests inspection driver activation at launch.
pub const INSPECTION_DRIVER_FLAG: &str = "--inspection-driver";

/// Resolved startup state for the inspection driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectionLaunchState {
    /// Start normally with zero inspection channels, listeners, or observers.
    Disabled,
    /// Start one private inspection session and report capabilities before input.
    Active,
}

/// Error returned when launch activation disagrees with the compiled build feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationError {
    /// Launch requested `--inspection-driver`, but this build omits `inspection-driver`.
    FeatureUnavailable,
}

impl fmt::Display for ActivationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FeatureUnavailable => {
                f.write_str("inspection driver feature is unavailable in this build")
            }
        }
    }
}

impl std::error::Error for ActivationError {}

/// Return true when this crate was compiled with the `inspection-driver` feature.
#[must_use]
pub const fn is_inspection_driver_compiled() -> bool {
    cfg!(feature = "inspection-driver")
}

/// Return true when command-line arguments contain `--inspection-driver` before `--`.
#[must_use]
pub fn has_inspection_driver_flag<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    for arg in args {
        let value = arg.as_ref();
        if value == "--" {
            return false;
        }
        if value == INSPECTION_DRIVER_FLAG {
            return true;
        }
    }
    false
}

/// Resolve the four-state build and launch activation matrix from explicit booleans.
///
/// # Errors
/// Returns [`ActivationError::FeatureUnavailable`] when `build_enabled` is false
/// and `launch_enabled` is true.
pub const fn resolve_inspection_launch_with_build(
    build_enabled: bool,
    launch_enabled: bool,
) -> Result<InspectionLaunchState, ActivationError> {
    match (build_enabled, launch_enabled) {
        (false, true) => Err(ActivationError::FeatureUnavailable),
        (true, true) => Ok(InspectionLaunchState::Active),
        (false | true, false) => Ok(InspectionLaunchState::Disabled),
    }
}

/// Resolve inspection driver startup from command-line arguments and the compiled feature.
///
/// # Errors
/// Returns [`ActivationError::FeatureUnavailable`] when `--inspection-driver` is passed
/// to a build compiled without the `inspection-driver` feature.
pub fn resolve_inspection_launch<I, S>(args: I) -> Result<InspectionLaunchState, ActivationError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    resolve_inspection_launch_with_build(
        is_inspection_driver_compiled(),
        has_inspection_driver_flag(args),
    )
}
