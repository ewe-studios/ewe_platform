use super::super::super::protocol::{
    BadgeExamples, BadgePanel, DocumentBadge, Examples, Inbox, InboxAction, Indicator, Size,
};
use crate::simulated_badge::{accessible_names, open};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedBadge<const SERVER: bool>(DesktopBadge);

pub(crate) struct DesktopBadge(HeadlessDesktop);

impl<const SERVER: bool> SimulatedBadge<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopBadge(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopBadge {
        &mut self.0
    }
}

impl DesktopBadge {
    fn indicator(&mut self, name: &str) -> Indicator {
        Indicator {
            text: self.0.named_text(name),
            visible: self.0.named_bounds(name).is_some(),
        }
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "badge-size-xsmall",
        Size::Small => "badge-size-small",
        Size::Medium => "badge-size-medium",
        Size::Large => "badge-size-large",
    }
}

impl BadgePanel for DesktopBadge {
    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-title"))
    }

    fn document_badge(&mut self) -> impl Future<Output = DocumentBadge> {
        ready(DocumentBadge {
            text: self.0.named_text("badge-document"),
            pin_visible: self.0.named_bounds("badge-pinned").is_some(),
            accessible_names: accessible_names(&self.0),
        })
    }

    fn inbox(&mut self) -> impl Future<Output = Inbox> {
        ready(Inbox {
            unread: self.indicator("badge-unread"),
            available: self.indicator("badge-available"),
            accessible_names: accessible_names(&self.0),
            focused: self.0.focused_name().as_deref() == Some("badge-count"),
        })
    }

    async fn act_on_inbox(&mut self, action: InboxAction) -> Inbox {
        let app = &mut self.0;
        match action {
            InboxAction::PressEnter => {
                assert!(app.focus_named("badge-count"), "Focus Inbox");
                app.press_key("enter");
            }
            InboxAction::Click => {
                let center = app
                    .named_bounds("badge-count")
                    .expect("Draw Inbox")
                    .center();
                app.pointer_press(center);
                app.pointer_release(center);
            }
            InboxAction::Activate => assert!(app.enter_named("badge-count"), "Activate Inbox"),
            InboxAction::Clear => assert!(app.enter_named("badge-clear"), "Activate Clear"),
            InboxAction::Reset => assert!(app.enter_named("badge-reset"), "Activate Reset"),
        }
        app.redraw();
        self.inbox().await
    }

    fn examples(&mut self, examples: Examples) -> impl Future<Output = BadgeExamples> {
        let names: &[&str] = match examples {
            Examples::IconCounts => &["badge-bell-count", "badge-inbox-count"],
            Examples::PortraitCounts => &["badge-first-count", "badge-second-count"],
            Examples::Colors => &["badge-blue-count", "badge-green-dot"],
            Examples::StatusIcons => &["badge-check", "badge-star"],
            Examples::Nested => &[
                "badge-nested-check-count",
                "badge-nested-star-count",
                "badge-nested-asterisk-count",
                "badge-nested-sun-dot",
                "badge-nested-check",
                "badge-nested-star",
                "badge-nested-asterisk",
                "badge-nested-sun",
            ],
        };
        ready(BadgeExamples {
            indicators: names.iter().map(|name| self.indicator(name)).collect(),
            accessible_names: accessible_names(&self.0),
        })
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(size_name(size)))
    }

    async fn select_size(&mut self, size: Size) -> Option<bool> {
        assert!(self.0.enter_named(size_name(size)), "Select {size:?}");
        self.0.redraw();
        self.size_selected(size).await
    }
}
