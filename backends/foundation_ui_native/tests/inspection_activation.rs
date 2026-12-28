//! Tests for the four-state inspection driver CLI activation matrix.

use foundation_ui_native::inspection_activation::{
    has_inspection_driver_flag, is_inspection_driver_compiled, resolve_inspection_launch,
    resolve_inspection_launch_with_build, ActivationError, InspectionLaunchState,
    INSPECTION_DRIVER_FLAG,
};

#[test]
fn four_state_matrix_matches_shared_driver_contract() {
    assert_eq!(
        resolve_inspection_launch_with_build(false, false),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch_with_build(false, true),
        Err(ActivationError::FeatureUnavailable)
    );
    assert_eq!(
        resolve_inspection_launch_with_build(true, false),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch_with_build(true, true),
        Ok(InspectionLaunchState::Active)
    );
}

#[test]
fn flag_scanner_respects_double_dash_separator() {
    assert!(!has_inspection_driver_flag(["app", "--verbose"]));
    assert!(has_inspection_driver_flag([
        "app",
        INSPECTION_DRIVER_FLAG,
        "--verbose"
    ]));
    assert!(!has_inspection_driver_flag([
        "app",
        "--",
        INSPECTION_DRIVER_FLAG
    ]));
}

#[cfg(not(feature = "inspection-driver"))]
#[test]
fn feature_off_build_stays_disabled_without_flag_and_rejects_flag() {
    assert!(!is_inspection_driver_compiled());
    assert_eq!(
        resolve_inspection_launch(["app"]),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch(["app", "--", INSPECTION_DRIVER_FLAG]),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch(["app", INSPECTION_DRIVER_FLAG]),
        Err(ActivationError::FeatureUnavailable)
    );
}

#[cfg(feature = "inspection-driver")]
#[test]
fn feature_on_build_stays_disabled_without_flag_and_activates_with_flag() {
    assert!(is_inspection_driver_compiled());
    assert_eq!(
        resolve_inspection_launch(["app"]),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch(["app", "--", INSPECTION_DRIVER_FLAG]),
        Ok(InspectionLaunchState::Disabled)
    );
    assert_eq!(
        resolve_inspection_launch(["app", INSPECTION_DRIVER_FLAG]),
        Ok(InspectionLaunchState::Active)
    );
}
