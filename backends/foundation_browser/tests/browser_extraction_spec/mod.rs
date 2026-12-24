//! Executable specification-by-example suite for Story 03 and Story 10 Feature 01.
//!
//! This target runs the same domain scenarios on the always-on contract driver
//! and, when `browser-tests` is enabled, on the live headless Chromium driver.

mod drivers;
mod dsl;
mod protocol;
mod scenarios;

use crate::drivers::ContractExtractionDriver;
use crate::scenarios::browser_extraction_cases;

browser_extraction_cases!(contract, ContractExtractionDriver);

#[cfg(feature = "browser-tests")]
use crate::drivers::LiveChromiumExtractionDriver;

#[cfg(feature = "browser-tests")]
browser_extraction_cases!(live_chromium, LiveChromiumExtractionDriver);
