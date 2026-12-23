//! Controls for application views and named updates.

mod switch;

pub use switch::{Switch, SwitchColor, SwitchSize};

mod checkbox;
pub use checkbox::{Checkbox, CheckboxSize};

mod button;
pub use button::Button;

mod carousel;
pub use carousel::{Carousel, CarouselAxis};

mod text_input;
pub use text_input::TextInput;

mod tab;
pub use tab::Tab;

mod dialog;
mod picture;

pub use dialog::Dialog;
pub use picture::Picture;

pub mod charts;
pub mod diff;
pub mod dock;
pub mod editor;
pub mod editor_diff;
pub mod language;
pub mod menus;
pub mod navigation;
pub mod visuals;

mod forms;
pub use forms::{InputGroup, NumberInput, NumberInputRange, Textarea};

mod choices;
pub use choices::{Radio, RadioGroup, RadioSize, Rating, Step, Stepper, Toggle};

mod toolbar;
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarCombobox, ToolbarComboboxState, ToolbarGroup, ToolbarOption,
    ToolbarSearch, ToolbarSelect, ToolbarSelectState, ToolbarSize, ToolbarToggle,
    ToolbarToggleGroupState,
};

pub mod collections;
pub mod messages;
pub mod overlays;

pub mod fields;

mod slider;
pub use slider::{RangeSlider, Slider};

mod pickers;
pub use pickers::{ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker};

mod speech;
pub use speech::Speech;
