//! Read keyboard hints in the desktop gallery.

use super::spec::{kbd_cases, KbdSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

kbd_cases!(desktop_local, LocalDesktopFixture);
kbd_cases!(desktop_signed_server, SignedDesktopFixture);
