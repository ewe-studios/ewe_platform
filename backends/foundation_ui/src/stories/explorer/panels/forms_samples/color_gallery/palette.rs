//! Configure the showcase color palette from shared Kit swatch definitions.

use crate::components::fields::ColorPalette;

pub(super) const fn palette() -> ColorPalette<'static> {
    ColorPalette::kit()
}
