use super::super::super::protocol::{
    BadgeExamples, BadgePanel, DocumentBadge, Examples, Gallery, Group, Host, Inbox, InboxAction,
    Indicator, Mark, Size,
};
use crate::simulated_badge::{accessible_names, open};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedBadge<const SERVER: bool>(DesktopBadge);

pub(crate) struct DesktopBadge(HeadlessDesktop);

impl<const SERVER: bool> SimulatedBadge<SERVER> {
    pub(crate) async fn setup(preview: bool) -> Self {
        Self(DesktopBadge(if preview {
            crate::simulated_badge::preview(SERVER).await
        } else {
            open(SERVER).await
        }))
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

type Row = (
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
);
const ROWS: &[Row] = &[
    (
        "icon",
        &[
            ("bell-glyph", &["bell-count"]),
            ("inbox-glyph", &["inbox-count"]),
        ],
    ),
    (
        "count",
        &[
            ("first-avatar", &["first-count"]),
            ("second-avatar", &["second-count"]),
        ],
    ),
    (
        "badge-icon",
        &[("check-avatar", &["check"]), ("star-avatar", &["star"])],
    ),
    ("dot", &[("portrait", &["available"])]),
    (
        "color",
        &[
            ("blue-avatar", &["blue-count"]),
            ("green-avatar", &["green-dot"]),
        ],
    ),
    (
        "nested",
        &[
            ("verified-avatar", &["nested-check-count", "nested-check"]),
            ("favorite-avatar", &["nested-star-count", "nested-star"]),
            (
                "important-avatar",
                &["nested-asterisk-count", "nested-asterisk"],
            ),
            ("day-avatar", &["nested-sun-dot", "nested-sun"]),
        ],
    ),
];

impl BadgePanel for DesktopBadge {
    fn size_choices(&mut self) -> impl Future<Output = Vec<(String, bool)>> {
        let app = &mut self.0;
        assert!(app.enter_named("badge-current-size"), "Open Size");
        app.redraw();
        let mut options = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large].map(|size| {
            let name = size_name(size);
            let row = app.named_bounds(name).expect("Read a Size option");
            let text = app.named_text(name).expect("Read its label");
            let selected = app.selected_flag(name).expect("Read its selection");
            (row.top(), text, selected)
        });
        options.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("Compare menu positions"));
        ready(
            options
                .into_iter()
                .map(|(_, label, selected)| (label, selected))
                .collect(),
        )
    }

    fn gallery(&mut self) -> impl Future<Output = Gallery> {
        let app = &mut self.0;
        let app_controls = [
            "badge-count",
            "badge-document",
            "badge-pinned",
            "badge-unread",
            "badge-clear",
            "badge-reset",
        ]
        .into_iter()
        .filter(|id| app.named_bounds(id).is_some())
        .map(str::to_owned)
        .collect();
        let groups = ROWS
            .iter()
            .map(|(section, targets)| {
                let heading = format!("badge-{section}-heading");
                Group {
                    heading: app.named_text(&heading),
                    box_center: app
                        .named_bounds(&format!("badge-{section}-box"))
                        .map(|r| (r.center().x.into(), r.center().y.into())),
                    heading_top: app
                        .named_bounds(&heading)
                        .map_or(0., |r| f32::from(r.top())),
                    hosts: targets
                        .iter()
                        .map(|(id, marks)| {
                            let name = format!("badge-{id}");
                            let bounds = app
                                .named_bounds(&name)
                                .unwrap_or_else(|| panic!("Read {name}"));
                            let portrait = app.resolved_image_path(&name).map(|path| {
                                let bytes = std::fs::read(path.as_ref()).expect("Read portrait");
                                bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                                    (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
                                })
                            });
                            Host {
                                portrait,
                                left: bounds.left().into(),
                                top: bounds.top().into(),
                                width: bounds.size.width.into(),
                                height: bounds.size.height.into(),
                                markers: marks
                                    .iter()
                                    .map(|key| {
                                        let marker = format!("badge-{key}");
                                        let r = app
                                            .named_bounds(&marker)
                                            .unwrap_or_else(|| panic!("Read {marker}"));
                                        Mark {
                                            text: app.named_text(&marker),
                                            symbol: app
                                                .named_bounds(&format!("{marker}-glyph"))
                                                .is_some(),
                                            right: r.right().into(),
                                            top: r.top().into(),
                                            bottom: r.bottom().into(),
                                            width: r.size.width.into(),
                                            height: r.size.height.into(),
                                        }
                                    })
                                    .collect(),
                            }
                        })
                        .collect(),
                }
            })
            .collect();
        ready(Gallery {
            groups,
            size: app.named_text("badge-current-size"),
            app_controls,
            names: accessible_names(app),
        })
    }

    fn description(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-description"))
    }

    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(
            self.0
                .named_text("panel-title")
                .or_else(|| self.0.named_text("gallery-title-Badge")),
        )
    }

    fn document_badge(&mut self) -> impl Future<Output = DocumentBadge> {
        ready(DocumentBadge {
            text: self.0.named_text("gallery-badge-document"),
            pin_visible: self.0.named_bounds("gallery-badge-pinned").is_some(),
            accessible_names: accessible_names(&self.0),
        })
    }

    fn inbox(&mut self) -> impl Future<Output = Inbox> {
        ready(Inbox {
            unread: self.indicator("gallery-badge-unread"),
            available: self.indicator("gallery-badge-available"),
            accessible_names: accessible_names(&self.0),
            focused: self.0.focused_name().as_deref() == Some("gallery-badge-count"),
        })
    }

    async fn act_on_inbox(&mut self, action: InboxAction) -> Inbox {
        let app = &mut self.0;
        match action {
            InboxAction::PressEnter => {
                assert!(app.focus_named("gallery-badge-count"), "Focus Inbox");
                app.press_key("enter");
            }
            InboxAction::Click => {
                let center = app
                    .named_bounds("gallery-badge-count")
                    .expect("Draw Inbox")
                    .center();
                app.pointer_press(center);
                app.pointer_release(center);
            }
            InboxAction::Activate => {
                assert!(app.enter_named("gallery-badge-count"), "Activate Inbox");
            }
            InboxAction::Clear => assert!(app.enter_named("gallery-badge-clear"), "Activate Clear"),
            InboxAction::Reset => assert!(app.enter_named("gallery-badge-reset"), "Activate Reset"),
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
        assert!(self.0.enter_named("badge-current-size"), "Open Size");
        self.0.redraw();
        let selected = self.0.selected_flag(size_name(size));
        assert!(self.0.enter_named("badge-current-size"), "Close Size");
        self.0.redraw();
        ready(selected)
    }

    async fn select_size(&mut self, size: Size) -> Option<bool> {
        assert!(self.0.enter_named("badge-current-size"), "Open Size");
        self.0.redraw();
        assert!(self.0.enter_named(size_name(size)), "Select {size:?}");
        self.0.redraw();
        self.size_selected(size).await
    }
}
