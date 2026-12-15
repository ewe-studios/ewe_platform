//! Run the Alert examples with local and signed desktop actions.

use super::spec::{alert_cases, valtron, AlertSpec};
use crate::infra::{LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

alert_cases!(desktop_local, LocalDesktopFixture);
alert_cases!(desktop_signed_server, SignedDesktopFixture);
