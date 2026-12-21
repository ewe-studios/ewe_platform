//! Run each case through the local and signed desktop fixtures.

use super::spec::{cases, TooltipSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

cases!(desktop_local, LocalDesktopFixture);
cases!(desktop_signed_server, SignedDesktopFixture);
