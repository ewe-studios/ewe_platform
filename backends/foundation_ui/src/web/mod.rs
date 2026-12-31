//! # Browser components
//!
//! WHY: Headless, composable UI components over the `foundation_wasm_ui` stack —
//! designed for our architecture (typed `Html`, signals, DOM ops over a wire).
//! We learn from base-ui but do NOT port the React model (spec-42 feature 05).
//!
//! WHAT: Component functions (`fn(...) -> Html`) with config/signal/slot
//! structs. No component trait — composition is function composition. State
//! flows through data-attributes (`data-checked`, `data-disabled`, …) that
//! consumer CSS targets via attribute selectors.
//!
//! HOW: Every component documents static vs signal config (plan.md reminder:
//! not everything is a signal). Pure components (no ctx/rcv needed) exist
//! for static markup (e.g. `separator`). Reactive components take
//! `&Context` + `&SharedInstructionReceiver` and wire effects/bindings.

//! ## Render a vertical separator
//!
//! ```
//! use foundation_ui::web::separator::Orientation;
//! use foundation_ui::web::{separator, SeparatorConfig};
//!
//! let control = separator(SeparatorConfig {
//!     orientation: Orientation::Vertical,
//!     ..SeparatorConfig::default()
//! });
//! assert!(control.attributes.iter().any(|(name, value)| {
//!     name.name() == Some("aria-orientation") && value.as_ref() == "vertical"
//! }));
//! ```

// Machinery modules
pub mod behaviour;
pub mod field_state;
pub mod machinery;
pub mod positioning;

// F1 — Primitives
pub mod avatar;
pub mod button;
pub mod separator;
pub mod toggle;
pub mod toggle_group;

// F2 — Selection controls
pub mod checkbox;
pub mod radio;
pub mod switch;

// F3 — Disclosure
pub mod accordion;
pub mod collapsible;
pub mod tabs;

// F4 — Overlays
pub mod dialog;
pub mod popover;
pub mod toast;

// F7 — Form
pub mod input;
pub mod number_field;
pub mod otp_field;

// F5 — Menus
pub mod menu;
pub mod nav_menu;
pub mod toolbar;

// F6 — Pickers
pub mod pickers;

// F8 — Indicators & surfaces
pub mod progress;
pub mod slider;
pub mod surfaces;

// Platform — Cross-cutting platform UI (remote pages, navigation)
pub mod floating_nav;
pub mod remote_page;

// Re-exports for convenience. `Orientation` is intentionally NOT re-exported
// at the crate root (defined by both `separator` and `toggle_group`); reach it
// via the module path.
pub use crate::theme::{components_css, web_css, COMPONENTS_CSS, NATIVE_THEME, NATIVE_THEME_JSON};

/// Return the full browser stylesheet combining `CORE_CSS`, generated theme rules, and `COMPONENTS_CSS`.
#[must_use]
pub fn stylesheet() -> alloc::string::String {
    alloc::format!(
        "{}\n{}",
        foundation_ui_wire::vocab::CORE_CSS,
        crate::theme::web_css()
    )
}

pub use accordion::{accordion, AccordionConfig, AccordionItem};
pub use avatar::{avatar, AvatarConfig, AvatarSlots, ImageLoadingStatus};
pub use button::{button, button_with_click, ButtonConfig, ButtonSlots};
pub use checkbox::{
    checkbox, checkbox_group, parent_check_state, CheckState, CheckboxConfig, CheckboxGroupConfig,
    CheckboxSlots,
};
pub use collapsible::{collapsible, CollapsibleConfig, CollapsibleSlots};
pub use dialog::{
    alert_dialog, dialog, drawer, drawer_with_snap, DialogConfig, DialogSlots, DrawerSide,
};
pub use field_state::{
    field, FieldBinding, FieldConfig, FieldSlots, FieldState, ValidationMode, Validator,
};
pub use floating_nav::{floating_nav, FloatingNavConfig};
pub use input::{fieldset, form, input, FieldsetConfig, FieldsetSlots, FormConfig, InputConfig};
pub use menu::{
    context_menu, menu, menubar, ItemConfig, MenuAction, MenuConfig, MenuEntry, RadioEntry,
};
pub use nav_menu::{navigation_menu, NavItem, NavMenuConfig};
pub use number_field::{number_field, NumberFieldConfig};
pub use otp_field::{otp_field, OtpConfig};
pub use pickers::{autocomplete, combobox, select, PickItem, SelectConfig};
pub use popover::{popover, preview_card, tooltip, HoverConfig, PopoverConfig, PopoverSlots};
pub use progress::{meter, progress, ProgressConfig};
pub use radio::{radio_group, RadioGroupConfig, RadioItem};
pub use remote_page::{remote_page, RemotePageConfig};
pub use separator::{separator, SeparatorConfig};
pub use slider::{slider, SliderConfig};
pub use surfaces::{scroll_area, skeleton, ScrollAreaConfig, SkeletonShape};
pub use switch::{switch, SwitchConfig};
pub use tabs::{tabs, TabDef, TabsConfig};
pub use toast::{toast_viewport, Toast, ToastManager};
pub use toggle::{toggle, ToggleConfig, ToggleSlots};
pub use toggle_group::{toggle_group, ToggleGroupConfig, ToggleGroupItem};
pub use toolbar::{toolbar, ToolbarConfig};
