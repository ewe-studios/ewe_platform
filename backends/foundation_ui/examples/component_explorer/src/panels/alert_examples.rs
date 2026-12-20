//! Keep each notice independent while changing the banner density.
use super::super::examples::section;
use super::{control, Alert, Html, Severity};
use foundation_ui::components::visuals::{
    DrawingCommand::{Close, Line, Move},
    DrawingMark, Icon,
};

#[derive(Debug, Default, Clone, Copy)]
enum Density {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

#[derive(Debug, Default)]
pub(super) struct Examples {
    density: Density,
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
            "size-xsmall" => self.density = Density::XSmall,
            "size-small" => self.density = Density::Small,
            "size-medium" => self.density = Density::Medium,
            "size-large" => self.density = Density::Large,
            "reset" => *self = Self::default(),
            _ => return false,
        }
        self.menu = false;
        true
    }

    fn wrap(&self, key: &str, mut body: Html) -> Html {
        let close = if matches!(key, "maintenance" | "reporting") {
            body.children
                .pop()
                .map(|button| super::sample_actions::with_class(button, "kit-dismiss"))
        } else {
            None
        };
        let icon = super::sample_actions::with_class(symbol(key), "kit-alert-icon");
        let padding = match self.density {
            Density::Medium => "medium",
            Density::Large => "large",
            _ => "small",
        };
        let class = format!("example-notice example-notice-{key} example-pad-{padding}");
        foundation_ui_runtime::html! {<Stack axis="horizontal" align="start" spacing="8" class={class}>{icon}<Stack class="example-notice-body">{body}</Stack>{close}</Stack>}
    }

    fn banners<const SERVER: bool>(&self) -> Html {
        let reporting = (!self.dismissed).then(|| {
            let mut notice = notice(
                "reporting",
                Severity::Information,
                "",
                "Reporting is read-only while the nightly ledger closes.",
            );
            notice
                .children
                .push(control::<SERVER>("Alert", "reporting-dismiss", "Close"));
            notice
        });
        let update = notice(
            "update",
            Severity::Information,
            "",
            "A new desktop update will install after you restart.",
        );
        let import = notice(
            "import",
            Severity::Information,
            "",
            "All 1,284 records finished importing.",
        );
        let expiry = notice(
            "expiry",
            Severity::Warning,
            "",
            "Your API key expires in 6 days. Rotate it before August 19.",
        );
        let disconnected = notice(
            "disconnected",
            Severity::Error,
            "",
            "Live updates are disconnected. Changes may be delayed.",
        );
        let spacing = match self.density {
            Density::XSmall => "2",
            Density::Small => "5",
            Density::Medium => "8",
            Density::Large => "12",
        };
        let reporting = reporting.map(|node| self.wrap("reporting", node));
        let update = self.wrap("update", update);
        let import = self.wrap("import", import);
        let expiry = self.wrap("expiry", expiry);
        let disconnected = self.wrap("disconnected", disconnected);
        let body = foundation_ui_runtime::html! {
            <Stack class="kit-alert-list" spacing={spacing}>{reporting}{update}{import}{expiry}{disconnected}</Stack>
        };
        section(
            "alert-banner",
            "Banner",
            "Full-width and closable alerts.",
            body,
        )
    }

    fn variants<const SERVER: bool>(&self) -> Html {
        let mut maintenance = notice(
            "maintenance",
            Severity::Information,
            "Scheduled maintenance",
            "Maintenance starts Friday at 22:00 UTC.",
        );
        maintenance
            .children
            .push(control::<SERVER>("Alert", "maintenance-dismiss", "Close"));
        let transfer = notice(
            "transfer",
            Severity::Information,
            "Transfer submitted",
            "The transfer is queued and usually settles within one business day.",
        );
        let recovery = notice(
            "recovery",
            Severity::Warning,
            "",
            "Two teammates still use recovery codes generated more than a year ago.\nAsk them to generate a fresh set in Security settings.",
        );
        let mut payment = notice(
            "payment",
            Severity::Error,
            "Unable to process your payment.",
            "Please verify your billing information and try again.",
        );
        payment.children.extend([
            line("card", "Check your card details"),
            line("funds", "Ensure sufficient funds"),
            line("address", "Verify billing address"),
        ]);
        let maintenance = self.wrap("maintenance", maintenance);
        let transfer = self.wrap("transfer", transfer);
        let recovery = self.wrap("recovery", recovery);
        let payment = self.wrap("payment", payment);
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
        let button = super::sample_actions::with_class(
            control::<SERVER>("Alert", "size", size),
            "kit-size-choice",
        );
        let choices = self.menu.then(|| {
            let options = ["XSmall", "Small", "Medium", "Large"]
                .map(|label| {
                    let command = format!("size-{}", label.to_ascii_lowercase());
                    let radio = foundation_ui::components::Radio::new(
                        format!("alert-{command}"),
                        label,
                        super::sample_actions::value("Alert", &command),
                        super::sample_actions::action::<SERVER, super::Samples>(),
                    )
                    .with_property_updates();
                    let radio = if SERVER {
                        radio.with_action_state()
                    } else {
                        radio
                    };
                    radio.render(label == format!("{:?}", self.density), true)
                })
                .to_vec();
            foundation_ui_runtime::html! {<Stack>{options}</Stack>}
        });
        let mut workspace = notice(
            "workspace",
            Severity::Information,
            "Workspace settings saved",
            "Your workspace is ready for the team.",
        );
        workspace.children.extend([
            line("members", "12 members have access"),
            line("billing", "Billing remains with the workspace owner"),
        ]);
        let workspace = self.wrap("workspace", workspace);
        let default = section(
            "alert-default",
            "Default",
            "Title, icon, and rich text content.",
            workspace,
        );
        let variants = self.variants::<SERVER>();
        let banners = self.banners::<SERVER>();
        let conflict = notice(
            "overlap",
            Severity::Information,
            "Two events overlap by 30 minutes",
            "The quarterly planning review overlaps with the APAC operations call. Move one event or invite another owner before sending the agenda.",
        );

        let conflict = self.wrap("overlap", conflict);
        let custom = section(
            "alert-custom",
            "Custom icon",
            "Custom icon and long content.",
            conflict,
        );
        foundation_ui_runtime::html! {
            <Stack spacing="8">
                <Stack class="example-toolbar" axis="horizontal"><Stack>{button}{choices}</Stack></Stack>
                <Stack class="kit-rows">{default}{variants}{banners}{custom}</Stack>
            </Stack>
        }
    }
}

fn symbol(key: &str) -> Html {
    if key == "overlap" {
        return calendar();
    }
    let (label, color, mut commands) = match key {
        "recovery" | "expiry" => (
            "TriangleAlert",
            0xCC87_14FF,
            vec![
                Move([0.50, 0.06]),
                Line([0.96, 0.9]),
                Line([0.04, 0.9]),
                Close,
                Move([0.5, 0.34]),
                Line([0.5, 0.6]),
                Move([0.5, 0.7]),
                Line([0.5, 0.76]),
            ],
        ),
        "transfer" | "import" => (
            "CircleCheck",
            0x16A3_4AFF,
            vec![Move([0.27, 0.51]), Line([0.44, 0.67]), Line([0.74, 0.34])],
        ),
        "payment" | "disconnected" => (
            "CircleX",
            0xDC26_26FF,
            vec![
                Move([0.32, 0.32]),
                Line([0.68, 0.68]),
                Move([0.68, 0.32]),
                Line([0.32, 0.68]),
            ],
        ),
        _ => (
            "Info",
            0x5370_99FF,
            vec![
                Move([0.5, 0.45]),
                Line([0.5, 0.75]),
                Move([0.5, 0.24]),
                Line([0.5, 0.31]),
            ],
        ),
    };
    if label != "TriangleAlert" {
        use foundation_ui::components::visuals::DrawingCommand::Cubic;
        commands.extend([
            Move([0.5, 0.06]),
            Cubic([0.74, 0.06], [0.94, 0.26], [0.94, 0.5]),
            Cubic([0.94, 0.74], [0.74, 0.94], [0.5, 0.94]),
            Cubic([0.26, 0.94], [0.06, 0.74], [0.06, 0.5]),
            Cubic([0.06, 0.26], [0.26, 0.06], [0.5, 0.06]),
            Close,
        ]);
    }
    Icon::new(format!("alert-{key}-icon"), label)
        .render_inline(vec![DrawingMark {
            name: key.to_owned(),
            color,
            stroke_width: 0.075,
            commands,
        }])
        .expect("The symbol uses finite coordinates")
}

fn calendar() -> Html {
    Icon::new("alert-overlap-icon", "Calendar")
        .render_inline(vec![DrawingMark {
            name: "calendar".into(),
            color: 0x5370_99FF,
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

fn line(id: &str, label: &'static str) -> Html {
    let bullet = matches!(id, "members" | "billing" | "card" | "funds" | "address");
    let class = if id.ends_with("-title") {
        "kit-alert-heading"
    } else if matches!(id, "recovery-message" | "overlap-message") {
        "kit-alert-copy kit-alert-detail"
    } else {
        "kit-alert-copy"
    };
    let id = format!("alert-{id}");
    let line = foundation_ui_runtime::html! { <Text id={id} class={class}>{label}</Text> };
    if bullet {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="6"><Text class="example-bullet">{"•"}</Text>{line}</Stack>
        }
    } else {
        line
    }
}

fn notice(key: &str, severity: Severity, title: &'static str, message: &'static str) -> Html {
    let mut group = Alert::new(format!("alert-{key}"), severity, message).render();
    group.children.clear();
    if !title.is_empty() {
        group.children.push(line(&format!("{key}-title"), title));
    }
    group
        .children
        .push(line(&format!("{key}-message"), message));
    group
}
