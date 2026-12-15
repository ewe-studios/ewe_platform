//! Run each case through the local and signed desktop fixtures.

use super::spec::{tooltip_cases, TooltipSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

tooltip_cases!(desktop_local, LocalDesktopFixture);
tooltip_cases!(desktop_signed_server, SignedDesktopFixture);
