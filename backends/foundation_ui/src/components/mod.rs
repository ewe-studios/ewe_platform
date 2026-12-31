//! Controls for application views and named updates.

mod switch;

pub use switch::{Switch, SwitchColor, SwitchLabelPlacement, SwitchSize};

mod checkbox;
pub use checkbox::{Checkbox, CheckboxLabelPlacement, CheckboxSize};

mod button;
pub use button::{Button, CancelButton, SubmitButton};

mod carousel;
pub use carousel::{Carousel, CarouselAxis};

mod text_input;
pub use text_input::{TextInput, TextInputSize};

mod tab;
pub use tab::{SegmentedControl, Tab, TabBar, TabBarState};

mod dialog;
mod picture;

pub use dialog::{Dialog, DialogEntrance, DialogOptions};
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
pub use menus::{InBuiltDropdown, NativeDropdown, ToolbarMenu, ToolbarMenuState};
pub mod navigation;
pub use navigation::{
    CardListPresentation, MasterDetailShell, NativeCardList, NativeDetailStyle, NavigationTitle,
    ShellLayoutMode, SplitView,
};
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
pub use overlays::{Panel, ProgressRing, SheetTitle, ShimmerVariant};

pub mod fields;
pub use fields::{
    hsv_to_rgba, parse_channel_value, parse_wheel_color, render_color_wheel, render_sheet_swatches,
    rgb_to_hsl, rgb_to_hsv, ColorCardLabels, ColorChannels, ColorPalette, ColorPicker,
    ColorPickerChannelLabels, ColorPickerPanel, ColorPickerPanelConfig, ColorPickerPopup,
    ColorPickerSheet, ColorPickerSize, ColorPickerTab, ColorSelect, ColorSelectOptions,
    ColorSwatch, ColorSwatchRow, SheetReadoutMode, RECENT_SHEET_COLORS,
};

mod slider;
pub use slider::{RangeSlider, Slider};

pub mod pickers;
pub use pickers::{
    ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, DropdownMode, NativePicker,
    NativePickerKind, PickerPresentation,
};

mod speech;
pub use speech::{
    SPEECH_MIC_ICON, SPEECH_STOP_ICON, Speech, SpeechButton, SpeechButtonLabels, SpeechIndicator,
    SpeechInput, SpeechWaveform, SpeechWaveformKind,
};

pub mod settings;
pub use settings::{
    matches_settings_query, ResettableSetting, SettingsGroup, SettingsGroupSize,
    SettingsGroupVariant, SettingsItem, SettingsItemLayout, SettingsNavigationState, SettingsPage,
    SettingsSidebar,
};
