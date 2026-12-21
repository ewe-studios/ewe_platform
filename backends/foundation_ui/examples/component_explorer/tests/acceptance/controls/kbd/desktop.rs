//! Read keyboard hints in the desktop gallery.

use super::spec::{cases, KbdSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

cases!(desktop_local, LocalDesktopFixture);
cases!(desktop_signed_server, SignedDesktopFixture);
