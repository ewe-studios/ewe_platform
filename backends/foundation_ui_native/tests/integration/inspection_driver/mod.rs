//! Inspection driver binary, protocol specification, and Chromium validation tests.

mod binary;
#[cfg(all(
    feature = "inspection-driver",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod chromium_validation;
#[cfg(feature = "inspection-driver")]
mod drivers;
#[cfg(feature = "inspection-driver")]
mod dsl;
#[cfg(feature = "inspection-driver")]
mod protocol;
#[cfg(feature = "inspection-driver")]
mod scenarios;

#[cfg(feature = "inspection-driver")]
mod spec_cases {
    use ewe_specs::AsyncFixture;

    use super::drivers::{ExternalNdjsonDriver, InProcessDriver};
    use super::scenarios::{
        inspection_driver_cases, valtron, InspectionDriverFixture, InspectionDriverSpec,
    };

    type InProcessFixture = InspectionDriverFixture<InProcessDriver>;
    type ExternalNdjsonFixture = InspectionDriverFixture<ExternalNdjsonDriver>;

    inspection_driver_cases!(in_process, InProcessFixture);
    inspection_driver_cases!(external_ndjson, ExternalNdjsonFixture);
}
