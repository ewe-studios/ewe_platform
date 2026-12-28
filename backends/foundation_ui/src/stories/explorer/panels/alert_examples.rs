//! Keep each notice independent while changing the banner density.
use super::sample_actions::{self, with_class};
use super::{control, Alert, Html, Samples, Severity};
use crate::components::{
    overlays::{AlertDensity, AlertLayout, Popover, PopoverPlacement},
    visuals::{
        DrawingCommand::{Close, Line, Move},
        DrawingMark, Icon,
    },
};

#[derive(Debug, Default)]
pub(super) struct Examples {
    density: AlertDensity,
    dismissed: bool,
    menu: bool,
}

impl Examples {
    pub(super) fn change(&mut self, command: &str) -> bool {
        match command {
            "reporting-dismiss" if !self.dismissed => self.dismissed = true,
            "maintenance-dismiss" => {}
            "size" => {
                self.menu = !self.menu;
                return true;
            }
            "size-xsmall" => self.density = AlertDensity::XSmall,
            "size-small" => self.density = AlertDensity::Small,
            "size-medium" => self.density = AlertDensity::Medium,
            "size-large" => self.density = AlertDensity::Large,
            "reset" => *self = Self::default(),
            _ => return false,
        }
        self.menu = false;
        true
    }

    fn notice(
        &self,
        key: &str,
        severity: Severity,
        layout: AlertLayout,
        title: &'static str,
        message: &'static str,
    ) -> Alert {
        let (shape, icon_class) = match layout {
            AlertLayout::Banner => ("kit-alert-banner", "kit-alert-icon"),
            AlertLayout::Card => (
                if matches!(self.density, AlertDensity::Large) {
                    "kit-alert-card-large"
                } else {
                    "kit-alert-card"
                },
                "kit-alert-icon kit-alert-offset",
            ),
        };
        let padding = match self.density {
            AlertDensity::XSmall => "kit-alert-xsmall",
            AlertDensity::Small => "kit-alert-small",
            AlertDensity::Medium => "kit-alert-medium",
            AlertDensity::Large => "kit-alert-large",
        };
        let (title_ink, message_ink, neutral_icon) = match key {
            "maintenance" | "update" => ("kit-alert-info", "kit-alert-info", false),
            "transfer" | "import" => ("kit-alert-success", "kit-alert-success", false),
            "recovery" | "expiry" => ("kit-alert-warning", "kit-alert-warning", false),
            "payment" => ("kit-alert-error", "kit-alert-neutral", false),
            "disconnected" => ("kit-alert-error", "kit-alert-error", false),
            _ => ("kit-alert-neutral", "kit-alert-neutral", true),
        };
        let mut alert = Alert::new(format!("alert-{key}"), severity, message)
            .with_layout(layout)
            .with_density(self.density)
            .with_severity_icon()
            .with_icon_utility_classes(icon_class)
            .with_frame_utility_classes(format!("example-notice example-notice-{key} {shape} {padding}"))
            .with_body_utility_classes("example-notice-body")
            .with_title_utility_classes(format!("kit-alert-heading kit-alert-truncate {title_ink}"))
            .with_message_utility_classes(format!("kit-alert-copy {message_ink}"))
            .with_bullet_utility_classes(
                "kit-alert-bullet",
                "kit-alert-copy example-bullet",
                "kit-alert-copy kit-alert-neutral",
            );
        if neutral_icon {
            alert = alert.with_icon_color(0x7676_76FF);
        }
        if !title.is_empty() {
            alert = alert.with_title(title);
        }
        alert
    }

    fn banners<const SERVER: bool>(&self) -> Html {
        let reporting = (!self.dismissed).then(|| {
            dismissible::<SERVER>(
                "reporting",
                self.notice(
                    "reporting",
                    Severity::Information,
                    AlertLayout::Banner,
                    "",
                    "Reporting is read-only while the nightly ledger closes.",
                ),
            )
            .render()
        });
        let update = self
            .notice(
                "update",
                Severity::Information,
                AlertLayout::Banner,
                "",
                "A new desktop update will install after you restart.",
            )
            .render();
        let import = self
            .notice(
                "import",
                Severity::Success,
                AlertLayout::Banner,
                "",
                "All 1,284 records finished importing.",
            )
            .render();
        let expiry = self
            .notice(
                "expiry",
                Severity::Warning,
                AlertLayout::Banner,
                "",
                "Your API key expires in 6 days. Rotate it before August 19.",
            )
            .render();
        let disconnected = self
            .notice(
                "disconnected",
                Severity::Error,
                AlertLayout::Banner,
                "",
                "Live updates are disconnected. Changes may be delayed.",
            )
            .render();
        let body = foundation_ui_runtime::html! {
            <Stack class="kit-alert-list" spacing="8">{reporting}{update}{import}{expiry}{disconnected}</Stack>
        };
        section(
            "alert-banner",
            "Banner",
            "Full-width and closable alerts.",
            body,
        )
    }

    fn variants<const SERVER: bool>(&self) -> Html {
        let maintenance = dismissible::<SERVER>(
            "maintenance",
            self.notice(
                "maintenance",
                Severity::Information,
                AlertLayout::Card,
                "Scheduled maintenance",
                "Maintenance starts Friday at 22:00 UTC.",
            ),
        )
        .render();
        let transfer = self
            .notice(
                "transfer",
                Severity::Success,
                AlertLayout::Card,
                "Transfer submitted",
                "The transfer is queued and usually settles within one business day.",
            )
            .render();
        let recovery = self
            .notice(
                "recovery",
                Severity::Warning,
                AlertLayout::Card,
                "",
                "Two teammates still use recovery codes generated more than a year ago.\nAsk them to generate a fresh set in Security settings.",
            )
            .render();
        let payment = self
            .notice(
                "payment",
                Severity::Error,
                AlertLayout::Card,
                "Unable to process your payment.",
                "Please verify your billing information and try again.",
            )
            .with_bullet("alert-card", "Check your card details")
            .with_bullet("alert-funds", "Ensure sufficient funds")
            .with_bullet("alert-address", "Verify billing address")
            .render();
        let body = foundation_ui_runtime::html! {
            <Stack class="kit-alert-list" spacing="12">{maintenance}{transfer}{recovery}{payment}</Stack>
        };
        section(
            "alert-variants",
            "Variants",
            "Info, success, warning, and error states.",
            body,
        )
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let size = format!("Size: {:?}", self.density);
        let button = with_class(
            control::<SERVER>("Alert", "size", size),
            "kit-alert-trigger",
        );
        let choices = self.menu.then(|| {
            let options = ["XSmall", "Small", "Medium", "Large"]
                .map(|label| {
                    let command = format!("size-{}", label.to_ascii_lowercase());
                    let radio = crate::components::Radio::new(
                        format!("alert-{command}"),
                        label,
                        sample_actions::value("Alert", &command),
                        sample_actions::action::<SERVER, Samples>(),
                    )
                    .with_property_updates();
                    let radio = if SERVER {
                        radio.with_action_state()
                    } else {
                        radio
                    };
                    with_class(radio.render(label == format!("{:?}", self.density), true), "kit-alert-choice")
                })
                .to_vec();
            let mut popover = Popover::new("alert-size-choices", "Size")
                .with_anchor("alert-size")
                .with_placement(PopoverPlacement::TopRight)
                .with_overlay_closable(true)
                .with_escape_dismiss(true)
                .with_utility_classes("kit-menu-popup kit-alert-menu popup-dropdown popup-gap-4");
            popover.open();
            popover.render(foundation_ui_runtime::html! {<Stack spacing="0">{options}</Stack>})
        }).flatten();
        let workspace = self
            .notice(
                "workspace",
                Severity::Information,
                AlertLayout::Card,
                "Workspace settings saved",
                "Your workspace is ready for the team.",
            )
            .with_bullet_content(members())
            .with_bullet("alert-billing", "Billing remains with the workspace owner")
            .render();
        let default = section(
            "alert-default",
            "Default",
            "Title, icon, and rich text content.",
            workspace,
        );
        let variants = self.variants::<SERVER>();
        let banners = self.banners::<SERVER>();
        let conflict = self
            .notice(
                "overlap",
                Severity::Information,
                AlertLayout::Card,
                "Two events overlap by 30 minutes",
                "The quarterly planning review overlaps with the APAC operations call. Move one event or invite another owner before sending the agenda.",
            )
            .with_icon(calendar())
            .render();
        let custom = section(
            "alert-custom",
            "Custom icon",
            "Custom icon and long content.",
            conflict,
        );
        foundation_ui_runtime::html! {
            <Stack spacing="16">
                <Stack class="example-toolbar" axis="horizontal"><Stack>{button}{choices}</Stack></Stack>
                <Stack class="kit-rows">{default}{variants}{banners}{custom}</Stack>
            </Stack>
        }
    }
}

fn dismissible<const SERVER: bool>(key: &str, alert: Alert) -> Alert {
    let command = format!("{key}-dismiss");
    let button = sample_actions::button::<SERVER, Samples>("Alert", &command, "Close")
        .with_utility_classes("kit-dismiss");
    alert.with_dismiss_button(button)
}

fn calendar() -> Html {
    Icon::new("alert-overlap-icon", "Calendar")
        .render_inline(vec![DrawingMark {
            name: "calendar".into(),
            color: 0x7676_76FF,
            stroke_width: 0.075,
            commands: vec![
                Move([0.12, 0.19]),
                Line([0.88, 0.19]),
                Line([0.88, 0.9]),
                Line([0.12, 0.9]),
                Close,
                Move([0.32, 0.08]),
                Line([0.32, 0.3]),
                Move([0.68, 0.08]),
                Line([0.68, 0.3]),
                Move([0.12, 0.41]),
                Line([0.88, 0.41]),
            ],
        }])
        .expect("The calendar uses finite coordinates")
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-section">
            <Text id={heading} class="kit-alert-section-title">{title}</Text>
            <Text id={caption} class="kit-alert-caption">{description}</Text>
            <Stack id={frame} class="kit-alert-frame" align="center">
                <Stack class="kit-alert-column">{body}</Stack>
            </Stack>
        </Stack>
    }
}

fn members() -> Html {
    foundation_ui_runtime::html! {
        <Stack axis="horizontal" spacing="4" class="kit-alert-members">
            <Text id="alert-members" class="kit-alert-heading">{"12 members"}</Text>
            <Text id="alert-members-access" class="kit-alert-copy">{"have access"}</Text>
        </Stack>
    }
}
