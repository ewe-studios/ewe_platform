//! Render the Picker showcase with native operating system dialogs, panels, dropdown, and notifications.

use super::{action, ActionResult, Document, Html, Site};
use crate::components::{
    pickers::{Select, SelectActions, SelectDismissButton, SelectOption, SelectState},
    Button, NativePicker, NativePickerKind, PickerPresentation, Picture,
};
use foundation_ui_runtime::action::{Context, Interaction};

const PICKER_CONTROLS: [&str; 14] = [
    "picker-open-file",
    "picker-open-files",
    "picker-open-folder",
    "picker-save-file",
    "picker-open-image",
    "picker-color",
    "picker-font",
    "picker-dropdown-trigger",
    "picker-dropdown-dismiss",
    "picker-dropdown-macos",
    "picker-dropdown-linux",
    "picker-dropdown-windows",
    "picker-notif-permission",
    "picker-notif-send",
];

/// Interactive state for all nine native picker and system interaction cards.
#[derive(Debug)]
pub(super) struct Gallery {
    open_file: Option<String>,
    open_files: Vec<String>,
    open_folder: Option<String>,
    save_file: Option<String>,
    open_image: Option<String>,
    color_hex: String,
    font_label: String,
    dropdown: SelectState,
    notification_permission: String,
    notification_delivery: String,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            open_file: None,
            open_files: Vec::new(),
            open_folder: None,
            save_file: None,
            open_image: None,
            color_hex: "#2457C5".to_owned(),
            font_label: "SF Pro 14pt".to_owned(),
            dropdown: SelectState::with_selected("macos"),
            notification_permission: "Not requested".to_owned(),
            notification_delivery: "No notification sent yet".to_owned(),
        }
    }
}

impl Gallery {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn owns<T>(site: Site, document: &Document, event: &Interaction<T>) -> bool {
        PICKER_CONTROLS
            .into_iter()
            .any(|name| site.owns(document, name, event))
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let act = action::<SERVER>();
        if matches!(site, Site::Preview) {
            let trigger = picker_button::<SERVER>(
                "picker-open-file",
                "Choose file...",
                NativePickerKind::OpenFile,
                &act,
                None,
            );
            let status = self
                .open_file
                .as_deref()
                .unwrap_or("Native dialogs, panels, menu, and notifications");
            return foundation_ui_runtime::html! {
                <Stack id="picker-preview" class="kit-picker-preview" spacing="8">
                    {trigger}
                    <Text id="picker-preview-status" class="kit-picker-value">{status}</Text>
                </Stack>
            };
        }

        let file_cards = self.render_file_cards::<SERVER>(&act);
        let panel_cards = self.render_panel_cards::<SERVER>(&act);
        let system_cards = self.render_system_cards::<SERVER>(&act);
        foundation_ui_runtime::html! {
            <Stack id="picker-gallery" class="kit-picker-page" spacing="16">
                {file_cards}
                {panel_cards}
                {system_cards}
            </Stack>
        }
    }

    fn render_file_cards<const SERVER: bool>(&self, act: &str) -> Vec<Html> {
        let single_btn = picker_button::<SERVER>(
            "picker-open-file",
            "Choose file...",
            NativePickerKind::OpenFile,
            act,
            None,
        );
        let multi_btn = picker_button::<SERVER>(
            "picker-open-files",
            "Choose files...",
            NativePickerKind::OpenFiles,
            act,
            None,
        );
        let folder_btn = picker_button::<SERVER>(
            "picker-open-folder",
            "Choose folder...",
            NativePickerKind::OpenFolder,
            act,
            None,
        );
        let save_btn = picker_button::<SERVER>(
            "picker-save-file",
            "Save as...",
            NativePickerKind::SaveFile,
            act,
            Some("export.txt"),
        );

        let single_text = self.open_file.as_deref().unwrap_or("No file selected");
        let multi_text = if self.open_files.is_empty() {
            "No files selected".to_owned()
        } else {
            self.open_files.join("\n")
        };
        let folder_text = self.open_folder.as_deref().unwrap_or("No folder selected");
        let save_text = self.save_file.as_deref().unwrap_or("No destination chosen");

        vec![
            value_card(
                "picker-card-open-file",
                "Open File",
                "Choose one file through the operating system file panel.",
                single_btn,
                "picker-open-file-value",
                single_text,
            ),
            value_card(
                "picker-card-open-files",
                "Open Multiple Files",
                "Choose multiple files in one operating system dialog.",
                multi_btn,
                "picker-open-files-value",
                &multi_text,
            ),
            value_card(
                "picker-card-open-folder",
                "Select Folder",
                "Choose a directory through the operating system folder chooser.",
                folder_btn,
                "picker-open-folder-value",
                folder_text,
            ),
            value_card(
                "picker-card-save-file",
                "Save File",
                "Choose a destination path with a suggested filename.",
                save_btn,
                "picker-save-file-value",
                save_text,
            ),
        ]
    }

    fn render_panel_cards<const SERVER: bool>(&self, act: &str) -> Vec<Html> {
        let image_btn = picker_button::<SERVER>(
            "picker-open-image",
            "Choose image...",
            NativePickerKind::OpenImage,
            act,
            None,
        );
        let color_btn = picker_button::<SERVER>(
            "picker-color",
            "Open color panel",
            NativePickerKind::ColorPanel,
            act,
            Some(&self.color_hex),
        );
        let font_btn = picker_button::<SERVER>(
            "picker-font",
            "Open font panel",
            NativePickerKind::FontPanel,
            act,
            Some(&self.font_label),
        );

        let image_text = self.open_image.as_deref().unwrap_or("No image selected");
        let image_preview = self.open_image.as_deref().map(|path| {
            Picture::new("picker-open-image-preview", "Selected image preview")
                .with_utility_classes("kit-picker-image-preview")
                .render(path.to_owned())
        });
        let swatch_class = color_swatch_class(&self.color_hex);

        let image_card = card(
            "picker-card-open-image",
            "Image Picker",
            "Choose a PNG, JPEG, WebP, or HEIC image and preview the selection.",
            foundation_ui_runtime::html! {
                <Stack spacing="8" align="start">
                    {image_btn}
                    <Text id="picker-open-image-value" class="kit-picker-value">{image_text}</Text>
                    {image_preview}
                </Stack>
            },
        );
        let color_card = card(
            "picker-card-color",
            "Native Color Panel",
            "Select a color from the operating system color panel.",
            foundation_ui_runtime::html! {
                <Stack spacing="8" align="start">
                    <Stack axis="horizontal" spacing="10" align="center">
                        {color_btn}
                        <Stack id="picker-color-swatch" class={swatch_class}/>
                        <Text id="picker-color-value" class="kit-picker-value">{self.color_hex.clone()}</Text>
                    </Stack>
                </Stack>
            },
        );
        let font_card = card(
            "picker-card-font",
            "Native Font Panel",
            "Choose a font family and point size from the operating system font panel.",
            foundation_ui_runtime::html! {
                <Stack spacing="8" align="start">
                    {font_btn}
                    <Text id="picker-font-value" class="kit-picker-font-sample">{self.font_label.clone()}</Text>
                </Stack>
            },
        );
        vec![image_card, color_card, font_card]
    }

    fn render_system_cards<const SERVER: bool>(&self, act: &str) -> Vec<Html> {
        let dropdown_control = Select::new(
            "picker-dropdown",
            "Choose platform",
            SelectActions::new(act.to_owned(), act.to_owned(), act.to_owned()),
            vec![
                SelectOption::new("macos", "macOS AppKit"),
                SelectOption::new("linux", "Linux Desktop"),
                SelectOption::new("windows", "Windows Win32"),
            ],
        )
        .with_presentation(PickerPresentation::Native)
        .with_dismiss_button(SelectDismissButton::new(
            "picker-dropdown-dismiss",
            "Close",
            "dismiss",
        ))
        .with_action_state(SERVER)
        .render(&self.dropdown, true);
        let dropdown_selected = match self.dropdown.selected() {
            Some("linux") => "Linux Desktop",
            Some("windows") => "Windows Win32",
            _ => "macOS AppKit",
        };

        let mut perm_btn = Button::new(
            "picker-notif-permission",
            "Request permission",
            act.to_owned(),
        )
        .with_value("request-permission")
        .with_utility_classes("system-notification-request-permission kit-picker-trigger");
        let mut send_btn = Button::new(
            "picker-notif-send",
            "Send live notification",
            act.to_owned(),
        )
        .with_value("Foundation UI|Native notification from Component Explorer.")
        .with_utility_classes("system-notification-send kit-picker-trigger");
        if SERVER {
            perm_btn = perm_btn.with_action_state();
            send_btn = send_btn.with_action_state();
        }

        let dropdown_card = card(
            "picker-card-dropdown",
            "Native Dropdown Menu",
            "Open a real operating system menu anchored to the trigger.",
            foundation_ui_runtime::html! {
                <Stack spacing="8" align="start">
                    {dropdown_control}
                    <Text id="picker-dropdown-value" class="kit-picker-value">{format!("Selected: {dropdown_selected}")}</Text>
                </Stack>
            },
        );
        let notifications_card = card(
            "picker-card-notifications",
            "System Notifications",
            "Request notification permission and send a live operating system notification.",
            foundation_ui_runtime::html! {
                <Stack spacing="8" align="start">
                    <Stack axis="horizontal" spacing="8" align="center">
                        {perm_btn.render(true)}
                        {send_btn.render(true)}
                    </Stack>
                    <Text id="picker-notif-permission-value" class="kit-picker-value">{format!("Permission: {}", self.notification_permission)}</Text>
                    <Text id="picker-notif-delivery-value" class="kit-picker-value">{format!("Delivery: {}", self.notification_delivery)}</Text>
                </Stack>
            },
        );
        vec![dropdown_card, notifications_card]
    }
}

fn color_swatch_class(color_hex: &str) -> String {
    let digits = color_hex
        .trim()
        .trim_start_matches('#')
        .to_ascii_lowercase();
    if digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        format!("kit-picker-swatch color-fill-{digits}ff")
    } else {
        "kit-picker-swatch".to_owned()
    }
}

fn picker_button<const SERVER: bool>(
    id: &'static str,
    label: &'static str,
    kind: NativePickerKind,
    action: &str,
    value: Option<&str>,
) -> Html {
    let mut picker = NativePicker::new(id, label, kind, action.to_owned())
        .with_utility_classes("kit-picker-trigger");
    if let Some(value) = value {
        picker = picker.with_value(value.to_owned());
    }
    if SERVER {
        picker = picker.with_action_state();
    }
    picker.render(true)
}

fn value_card(
    id: &'static str,
    heading: &'static str,
    description: &'static str,
    trigger: Html,
    value_id: &'static str,
    value_text: &str,
) -> Html {
    card(
        id,
        heading,
        description,
        foundation_ui_runtime::html! {
            <Stack spacing="8" align="start">
                {trigger}
                <Text id={value_id} class="kit-picker-value">{value_text}</Text>
            </Stack>
        },
    )
}

fn card(id: &'static str, heading: &'static str, description: &'static str, body: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack id={id} class="kit-picker-card" spacing="10" align="start">
            <Stack spacing="4" align="start">
                <Text id={format!("{id}-title")} class="kit-picker-card-title">{heading}</Text>
                <Text id={format!("{id}-desc")} class="kit-picker-card-desc">{description}</Text>
            </Stack>
            {body}
        </Stack>
    }
}

pub(super) fn interact<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    let Some(target) = PICKER_CONTROLS
        .into_iter()
        .find(|name| site.owns(document, name, event))
    else {
        return Ok(());
    };
    let value = event.input_value.as_str();
    apply_interaction(
        &mut document.panel_state.forms_samples.picker_gallery,
        target,
        value,
    );
    site.replace::<SERVER>(ctx, document, "Picker")
}

fn apply_interaction(gallery: &mut Gallery, target: &str, value: &str) {
    let non_default = !value.is_empty() && value != target;
    match target {
        "picker-open-file" if non_default => gallery.open_file = Some(value.to_owned()),
        "picker-open-files" if non_default => {
            gallery.open_files = value
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect();
        }
        "picker-open-folder" if non_default => gallery.open_folder = Some(value.to_owned()),
        "picker-save-file" if non_default => gallery.save_file = Some(value.to_owned()),
        "picker-open-image" if non_default => gallery.open_image = Some(value.to_owned()),
        "picker-color" if non_default => value.clone_into(&mut gallery.color_hex),
        "picker-font" if non_default => value.clone_into(&mut gallery.font_label),
        "picker-dropdown-trigger" => {
            if value == "open" {
                gallery.dropdown.open();
            } else {
                gallery.dropdown.close();
            }
        }
        "picker-dropdown-dismiss" => gallery.dropdown.close(),
        "picker-dropdown-macos" | "picker-dropdown-linux" | "picker-dropdown-windows" => {
            gallery.dropdown.choose(value.to_owned());
        }
        "picker-notif-permission" => {
            gallery.notification_permission = format_permission_status(value);
        }
        "picker-notif-send" => {
            gallery.notification_delivery = format_delivery_status(value);
        }
        _ => {}
    }
}

fn format_permission_status(value: &str) -> String {
    match value {
        "permission:authorized" => "Authorized".to_owned(),
        "permission:denied" => "Denied".to_owned(),
        "permission:not-determined" => "Not determined".to_owned(),
        other => other.strip_prefix("permission:error:").map_or_else(
            || "Requested".to_owned(),
            |detail| format!("Error: {detail}"),
        ),
    }
}

fn format_delivery_status(value: &str) -> String {
    match value {
        "delivery:delivered" => "Delivered".to_owned(),
        "delivery:denied" => "Denied by system permission".to_owned(),
        other => other
            .strip_prefix("delivery:error:")
            .map_or_else(|| "Queued".to_owned(), |detail| format!("Error: {detail}")),
    }
}
