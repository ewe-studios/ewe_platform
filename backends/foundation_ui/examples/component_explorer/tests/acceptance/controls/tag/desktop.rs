//! Run each Tag example on both desktop fixtures.

use super::spec::{tag_cases, TagSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

tag_cases!(desktop_local, LocalDesktopFixture);
tag_cases!(desktop_signed_server, SignedDesktopFixture);
