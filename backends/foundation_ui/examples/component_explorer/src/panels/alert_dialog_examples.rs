//! Present one confirmation at a time. Each example owns its permitted choices and feedback.
use super::{
    sample_actions::{self, with_class},
    Html, Samples,
};
use foundation_ui::components::{
    overlays::{AlertDialog, CloseReason},
    visuals::Icon,
};

#[derive(Debug)]
struct Choice {
    label: &'static str,
    result: Option<&'static str>,
}

const fn choice(label: &'static str, result: Option<&'static str>) -> Choice {
    Choice { label, result }
}

#[derive(Debug)]
struct Example {
    key: &'static str,
    heading: &'static str,
    description: &'static str,
    trigger: &'static str,
    title: Option<&'static str>,
    message: &'static str,
    cancel: Option<Choice>,
    confirm: Choice,
}

const EXAMPLES: &[Example] = &[
    Example {
        key: "draft",
        heading: "Default",
        description: "Compose the header, message, and footer actions.",
        trigger: "Discard Draft",
        title: Some("Discard unsaved changes?"),
        message: "Your edits since the last save will be permanently lost.",
        cancel: Some(choice("Cancel", Some("Continuing to edit"))),
        confirm: choice("Discard", Some("Draft discarded")),
    },
    Example {
        key: "file",
        heading: "Imperative API",
        description: "Open an alert directly from the window.",
        trigger: "Delete File",
        title: Some("Delete File"),
        message: "Are you sure you want to delete this file? This action cannot be undone.",
        cancel: Some(choice("Cancel", None)),
        confirm: choice("Delete", Some("File deleted")),
    },
    Example {
        key: "permission",
        heading: "Icon",
        description: "Add a visual cue above the title.",
        trigger: "Request Permission",
        title: Some("Network Permission Required"),
        message: "We need your permission to access the network to provide better services. Please allow network access in your system settings.",
        cancel: Some(choice("Deny", None)),
        confirm: choice("Allow", Some("Thank you for allowing network access")),
    },
    Example {
        key: "account",
        heading: "Destructive",
        description: "Use a destructive action for irreversible choices.",
        trigger: "Delete Account",
        title: Some("Delete Account"),
        message: "This will permanently delete your account and all associated data. This action cannot be undone.",
        cancel: Some(choice("Cancel", None)),
        confirm: choice("Delete", Some("Your account has been deleted")),
    },
    Example {
        key: "untitled",
        heading: "Without title",
        description: "Render content without a heading.",
        trigger: "Continue without Title",
        title: None,
        message: "Continue with this action?",
        cancel: Some(choice("Cancel", None)),
        confirm: choice("OK", None),
    },
    Example {
        key: "session",
        heading: "Custom footer",
        description: "Replace the default action row.",
        trigger: "Show Session Expiry",
        title: Some("Session Expired"),
        message: "Your session has expired due to inactivity.Please log in again to continue.",
        cancel: None,
        confirm: choice("Sign in", Some("Redirecting to login...")),
    },
    Example {
        key: "update",
        heading: "Custom content",
        description: "Style header and footer regions independently.",
        trigger: "Install Update",
        title: Some("Update Available"),
        message: "A new version (v2.0.0) is available.This update includes new features and bug fixes.",
        cancel: Some(choice("Later", Some("Update postponed"))),
        confirm: choice("Update", Some("Starting update...")),
    },
    Example {
        key: "notice",
        heading: "Keyboard",
        description: "Disable keyboard dismissal when required.",
        trigger: "Review Notice",
        title: Some("Important Notice"),
        message: "Please read this important notice carefully before proceeding.",
        cancel: None,
        confirm: choice("Got It", None),
    },
    Example {
        key: "confirmation",
        heading: "Confirm mode",
        description: "Provide standard OK and Cancel actions.",
        trigger: "Open Confirmation",
        title: Some("Are you sure?"),
        message: "Continue with this action?",
        cancel: Some(choice("Cancel", None)),
        confirm: choice("OK", None),
    },
    Example {
        key: "sync",
        heading: "Prevent close",
        description: "Callbacks can keep the dialog open.",
        trigger: "Close During Sync",
        title: Some("Sync in progress"),
        message: "Your changes are still syncing. The dialog remains open until syncing finishes.",
        cancel: Some(choice("Wait", Some("Waiting..."))),
        confirm: choice("Close", Some("Cannot close: Process still running")),
    },
];

#[derive(Debug, Default)]
pub(super) struct Examples {
    active: Option<(&'static Example, AlertDialog)>,
    result: Option<&'static str>,
}

impl Examples {
    pub(super) fn change(&mut self, command: &str) -> bool {
        if let Some((example, dialog)) = &mut self.active {
            let (reason, action) = match command {
                "confirm" => (CloseReason::Confirm, &example.confirm),
                "cancel" | "cross" if command == "cancel" || example.key == "sync" => {
                    let Some(action) = &example.cancel else {
                        return false;
                    };
                    (CloseReason::Cancel, action)
                }
                _ => return false,
            };
            self.result = action.result;
            if dialog.close(reason, |_| example.key != "sync") {
                self.active = None;
            }
            return true;
        }
        if command == "reset" {
            *self = Self::default();
            return true;
        }
        let Some(example) = EXAMPLES.iter().find(|e| e.key == command) else {
            return false;
        };
        let mut dialog = AlertDialog::new(
            "alert-dialog-modal",
            example.title.unwrap_or(example.message),
        );
        dialog.open();
        self.active = Some((example, dialog));
        self.result = None;
        true
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let sections = EXAMPLES
            .iter()
            .map(Example::section::<SERVER>)
            .collect::<Vec<_>>();
        let modal = self.active.as_ref().and_then(|(example, dialog)| {
            let header = example.header::<SERVER>();
            let footer = example.footer::<SERVER>();
            let class = match example.key {
                "draft" => "kit-confirm-modal kit-confirm-flush",
                _ => "kit-confirm-modal",
            };
            let content = foundation_ui_runtime::html! {
                <Stack class="kit-confirm-wide">
                    <Scroll id="alert-dialog-body" class="kit-confirm-body">{header}</Scroll>
                    {footer}
                </Stack>
            };
            dialog.render(content).map(|node| with_class(node, class))
        });
        let result = self.result.map(|text| {
            foundation_ui_runtime::html! {
                <Stack id="alert-dialog-notification" class="kit-confirm-toast">
                    <Text id="alert-dialog-result" class="kit-confirm-result">{text}</Text>
                </Stack>
            }
        });
        foundation_ui_runtime::html! {
            <Stack class="kit-confirm-wide">
                <Stack class="kit-confirm-wide" spacing="48">{sections}</Stack>
                {modal}{result}
            </Stack>
        }
    }
}

fn button<const SERVER: bool>(
    command: &str,
    label: &'static str,
) -> foundation_ui::components::Button {
    sample_actions::button::<SERVER, Samples>("AlertDialog", command, label)
}

fn glyph(id: &'static str, source: &'static str, class: &'static str, size: &'static str) -> Html {
    let mut icon = Icon::new(id, "").with_utility_classes(class).render(source);
    for dimension in ["width", "height"] {
        icon.attributes.push((dimension.into(), size.into()));
    }
    icon
}

impl Example {
    fn section<const SERVER: bool>(&self) -> Html {
        let heading = self.heading;
        let description = self.description;
        let key = self.key;
        let title_id = format!("alert-dialog-{key}-title");
        let description_id = format!("alert-dialog-{key}-description");
        let frame_id = format!("alert-dialog-{key}-frame");
        let style = if key == "account" {
            "kit-confirm-danger-outline"
        } else {
            "kit-confirm-outline"
        };
        let classes = format!("kit-confirm-button {style} kit-confirm-trigger-{key}");
        let trigger = button::<SERVER>(key, self.trigger)
            .with_utility_classes(classes)
            .render(true);
        foundation_ui_runtime::html! {
            <Stack class="kit-confirm-wide">
                <Text id={title_id} class="kit-confirm-section-title">{heading}</Text>
                <Text id={description_id} class="kit-confirm-section-description">{description}</Text>
                <Stack id={frame_id} class="kit-confirm-frame" align="center">{trigger}</Stack>
            </Stack>
        }
    }

    fn header<const SERVER: bool>(&self) -> Html {
        let permission = self.key == "permission";
        let title = self.title.map(|text| {
            let class = if permission {
                "kit-confirm-title kit-confirm-center"
            } else {
                "kit-confirm-title"
            };
            foundation_ui_runtime::html! {<Text id="alert-dialog-title" class={class}>{text}</Text>}
        });
        let message = self.message;
        let body_style = if matches!(self.key, "untitled" | "confirmation") {
            "kit-confirm-question"
        } else {
            "kit-confirm-description"
        };
        let gap = match self.key {
            "draft" | "permission" | "account" | "update" | "confirmation" => "8",
            _ => "4",
        };
        let copy = foundation_ui_runtime::html! {
            <Stack class="kit-confirm-copy" spacing={gap}>
                {title}
                <Text id="alert-dialog-message" class={body_style}>{message}</Text>
            </Stack>
        };
        match self.key {
            "file" => {
                let info = glyph(
                    "alert-dialog-icon",
                    "/explorer-media/info.svg",
                    "icon-tint kit-confirm-info",
                    "20",
                );
                foundation_ui_runtime::html! {
                    <Stack class="kit-confirm-wide" axis="horizontal" align="start" spacing="8">{info}{copy}</Stack>
                }
            }
            "permission" => {
                let icon = glyph(
                    "alert-dialog-icon",
                    "/explorer-media/triangle-alert.svg",
                    "icon-tint kit-confirm-warning",
                    "40",
                );
                foundation_ui_runtime::html! {
                    <Stack class="kit-confirm-wide" align="center" spacing="8">{icon}{copy}</Stack>
                }
            }
            "sync" => {
                let icon = glyph(
                    "alert-dialog-cross-icon",
                    "/explorer-media/close.svg",
                    "icon-tint kit-confirm-cross-icon",
                    "16",
                );
                let cross = button::<SERVER>("cross", "Close")
                    .with_utility_classes("kit-confirm-cross")
                    .render_with_content(icon, true);
                foundation_ui_runtime::html! {
                    <Stack class="kit-confirm-wide" axis="horizontal" align="start" spacing="8">{copy}{cross}</Stack>
                }
            }
            "draft" => with_class(copy, "kit-confirm-padded"),
            _ => copy,
        }
    }

    fn footer<const SERVER: bool>(&self) -> Html {
        let (accent, size) = match self.key {
            "draft" => (
                "kit-confirm-danger kit-confirm-discard",
                "kit-confirm-share",
            ),
            "file" => ("kit-confirm-danger", ""),
            "permission" | "session" => ("kit-confirm-primary", "kit-confirm-wide"),
            "account" => ("kit-confirm-danger-outline", "kit-confirm-share"),
            "update" => ("kit-confirm-primary", "kit-confirm-share"),
            _ => ("kit-confirm-primary", ""),
        };
        let primary = format!("kit-confirm-button {accent} {size}");
        let confirm = button::<SERVER>("confirm", self.confirm.label)
            .with_utility_classes(primary)
            .render(true);
        let secondary = self.cancel.as_ref().map(|choice| {
            let secondary = if self.key == "permission" {
                "kit-confirm-deny"
            } else {
                "kit-confirm-outline"
            };
            let classes = format!("kit-confirm-button {secondary} {size}");
            button::<SERVER>("cancel", choice.label)
                .as_cancel()
                .with_utility_classes(classes)
                .render(true)
        });
        if self.key == "permission" {
            return foundation_ui_runtime::html! {
                <Stack id="alert-dialog-footer" class="kit-confirm-wide kit-confirm-actions" spacing="8">
                    {confirm}{secondary}
                </Stack>
            };
        }
        let class = match self.key {
            "draft" => {
                "kit-confirm-wide kit-confirm-muted kit-confirm-padded kit-confirm-separator"
            }
            "update" => "kit-confirm-wide kit-confirm-muted kit-confirm-actions",
            _ => "kit-confirm-wide kit-confirm-actions",
        };
        foundation_ui_runtime::html! {
            <Stack id="alert-dialog-footer" class={class} axis="horizontal" spacing="8">
                {secondary}{confirm}
            </Stack>
        }
    }
}
