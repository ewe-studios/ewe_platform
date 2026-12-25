//! Controls for application views and named updates.

mod switch;

pub use switch::{Switch, SwitchColor, SwitchSize};

mod checkbox;
pub use checkbox::{Checkbox, CheckboxSize};

mod button;
pub use button::{Button, CancelButton};

mod carousel;
pub use carousel::{Carousel, CarouselAxis};

mod text_input;
pub use text_input::{TextInput, TextInputSize};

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
pub mod kbd;
pub use kbd::{Kbd, KbdStyle};
pub mod language;
pub mod menus;
pub mod navigation;
pub mod visuals;

mod forms;
pub use forms::{
    Form, FormField, FormLabelPlacement, InlineTokenKind, InlineTokenRef, InputGroup, NumberInput,
    NumberInputRange, Textarea, TokenComposerState,
};

mod choices;
pub use choices::{
    Radio, RadioGroup, RadioSize, Rating, Step, Stepper, Toggle, ToggleSize, ToggleVariant,
};

mod toolbar;
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarCombobox, ToolbarComboboxState, ToolbarGroup, ToolbarOption,
    ToolbarSearch, ToolbarSelect, ToolbarSelectState, ToolbarSize, ToolbarToggle,
    ToolbarToggleGroupState,
};

pub mod collections;
pub mod messages;
pub mod overlays;
pub use overlays::SheetTitle;

pub mod fields;
pub use fields::{
    ColorCardLabels, ColorChannels, ColorPalette, ColorPicker, ColorPickerChannelLabels,
    ColorPickerPanel, ColorPickerPanelConfig, ColorPickerPopup, ColorPickerSize, ColorPickerTab,
    ColorSelect, ColorSelectOptions, ColorSwatch, ColorSwatchRow,
};

mod slider;
pub use slider::{RangeSlider, Slider};

pub mod pickers;
pub use pickers::{ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker};

mod speech;
pub use speech::{
    Speech, SpeechButton, SpeechButtonLabels, SpeechIndicator, SpeechInput, SpeechWaveform,
    SpeechWaveformKind, SPEECH_MIC_ICON, SPEECH_STOP_ICON,
};
