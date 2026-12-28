//! Executable specification-by-example suite for Story 02 shared inspection driver.
//!
//! Runs the exact same domain scenarios over both the in-process typed channel
//! and the external newline-delimited JSON (NDJSON) session transport.

mod drivers;
mod dsl;
mod protocol;
mod scenarios;

use ewe_specs::AsyncFixture;

use crate::drivers::{ExternalNdjsonDriver, InProcessDriver};
use crate::scenarios::{
    inspection_driver_cases, valtron, InspectionDriverFixture, InspectionDriverSpec,
};

type InProcessFixture = InspectionDriverFixture<InProcessDriver>;
type ExternalNdjsonFixture = InspectionDriverFixture<ExternalNdjsonDriver>;

inspection_driver_cases!(in_process, InProcessFixture);
inspection_driver_cases!(external_ndjson, ExternalNdjsonFixture);
