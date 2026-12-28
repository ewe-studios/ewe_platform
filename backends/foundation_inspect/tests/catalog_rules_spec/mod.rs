//! Executable specification-by-example suite for Stories 04 to 10.
//!
//! Runs all catalog evidence family scenarios and image engine scenarios
//! against the Rust catalog protocol driver.

mod drivers;
mod dsl;
mod protocol;
mod scenarios;

use ewe_specs::Fixture;

use crate::drivers::RustCatalogDriver;
use crate::scenarios::{catalog_rules_cases, CatalogRulesFixture, CatalogRulesSpec};

type RustCatalogFixture = CatalogRulesFixture<RustCatalogDriver>;

catalog_rules_cases!(rust_catalog, RustCatalogFixture);
