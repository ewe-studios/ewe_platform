//! Run the Alert examples with local and signed desktop actions.

use super::spec::{cases, valtron, AlertSpec};
use crate::infra::{LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

cases!(desktop_local, LocalDesktopFixture);
cases!(desktop_signed_server, SignedDesktopFixture);
