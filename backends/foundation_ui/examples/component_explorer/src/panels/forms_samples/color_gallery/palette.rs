//! Configure the showcase color palette from shared Kit swatch definitions.

use foundation_ui::components::fields::ColorPalette;

pub(super) const fn palette() -> ColorPalette<'static> {
    ColorPalette::kit()
}
