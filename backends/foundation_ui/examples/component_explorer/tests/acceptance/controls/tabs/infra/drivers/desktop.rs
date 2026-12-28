use super::super::super::protocol::{
    Action, Command, Icon, Key, Row, Size, Tab, TabOrder, TabReading, TabsPanel, Target,
};
use crate::simulated_tabs::{click, context, drag, open, reveal};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use std::future::{ready, Future};

pub(crate) struct SimulatedTabs<const SERVER: bool>(DesktopTabs);

pub(crate) struct DesktopTabs(HeadlessDesktop);

impl<const SERVER: bool> SimulatedTabs<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopTabs(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopTabs {
        &mut self.0
    }
}

fn row_name(row: Row) -> &'static str {
    match row {
        Row::Standard => "standard",
        Row::Underline => "underline",
        Row::Pill => "pill",
        Row::Outline => "outline",
        Row::Segmented => "segmented",
        Row::Folder => "folder",
        Row::Dynamic => "dynamic",
        Row::Fill => "fill",
    }
}

fn tab_name(tab: Tab) -> String {
    match tab {
        Tab::Account => "account",
        Tab::Profile => "profile",
        Tab::Documents => "documents",
        Tab::Mail => "mail",
        Tab::Appearance => "appearance",
        Tab::Settings => "settings",
        Tab::About => "about",
        Tab::License => "license",
        Tab::Bot => "bot",
        Tab::Calendar => "calendar",
        Tab::Map => "map",
        Tab::Number(id) => return id.to_string(),
    }
    .into()
}

fn target_name(target: Target) -> String {
    match target {
        Target::Panel => "panel-title".into(),
        Target::Title(row) => format!("tabs-{}-title", row_name(row)),
        Target::Tab(row, tab) => format!("tabs-{}-{}", row_name(row), tab_name(tab)),
        Target::More(row) => format!("tabs-{}-more", row_name(row)),
        Target::MenuItem(row, tab) => format!("tabs-{}-menu-{}", row_name(row), tab_name(tab)),
        Target::Dynamic(command) => match command {
            Command::Add => "tabs-dynamic-add".into(),
            Command::Remove => "tabs-dynamic-remove".into(),
            Command::Close(id) => format!("tabs-dynamic-close-{id}"),
            Command::CloseInvoked => "tabs-dynamic-close".into(),
            Command::CloseRight => "tabs-dynamic-close-right".into(),
            Command::CloseOthers => "tabs-dynamic-close-others".into(),
            Command::MoveLeft => "tabs-dynamic-move-left".into(),
        },
        Target::Icon(icon) => match icon {
            Icon::Previous => "tabs-standard-previous",
            Icon::Next => "tabs-standard-next",
            Icon::Inbox => "tabs-standard-inbox",
            Icon::Ellipsis => "tabs-standard-ellipsis",
            Icon::FolderAdd => "tabs-folder-add",
            Icon::FolderCloseMail => "tabs-folder-close-mail",
        }
        .into(),
        Target::SizeMenu => "tabs-size".into(),
        Target::MaxWidthMenu => "tabs-max-width".into(),
        Target::OptionsMenu => "tabs-options".into(),
        Target::ShowMore => "tabs-show-more".into(),
        Target::Size(size) => match size {
            Size::ExtraSmall => "tabs-size-xsmall",
            Size::Small => "tabs-size-small",
            Size::Medium => "tabs-size-medium",
            Size::Large => "tabs-size-large",
        }
        .into(),
        Target::UnlimitedWidth => "tabs-width-unlimited".into(),
        Target::Width(cap) => format!("tabs-width-{cap}"),
        Target::Reset => "tabs-reset".into(),
    }
}

impl TabsPanel for DesktopTabs {
    fn act(&mut self, action: Action) -> impl Future<Output = bool> {
        let app = &mut self.0;
        match action {
            Action::Click(target) => click(app, &target_name(target)),
            Action::Focus(target) => {
                let name = target_name(target);
                if app.named_bounds(&name).is_some() {
                    reveal(app, &name);
                }
                return ready(app.focus_named(&name));
            }
            Action::Activate(target) => {
                let accepted = app.enter_named(&target_name(target));
                app.redraw();
                return ready(accepted);
            }
            Action::Invoke(target) => return ready(app.invoke_named(&target_name(target))),
            Action::Press(key) => {
                app.press_key(match key {
                    Key::Right => "right",
                    Key::Enter => "enter",
                    Key::Space => "space",
                    Key::AltLeft => "alt-left",
                    Key::AltRight => "alt-right",
                    Key::ContextMenu => "shift-f10",
                });
                app.redraw();
            }
            Action::OpenContext(target) => context(app, &target_name(target)),
            Action::Reveal(target) => reveal(app, &target_name(target)),
            Action::Drag {
                from,
                to,
                right_edge,
            } => {
                drag(app, &target_name(from), &target_name(to), right_edge);
            }
            Action::NarrowWindow => app.resize(size(px(640.), px(760.))),
            Action::WidenWindow => app.resize(size(px(1320.), px(1000.))),
        }
        ready(true)
    }

    fn read(&mut self, target: Target) -> impl Future<Output = TabReading> {
        let name = target_name(target);
        let bounds = self.0.named_bounds(&name);
        let in_dynamic_strip = matches!(target, Target::Tab(Row::Dynamic, _))
            && bounds
                .zip(self.0.named_bounds("tabs-dynamic-strip"))
                .is_some_and(|(tab, strip)| strip.contains(&tab.center()));
        ready(TabReading {
            label: self.0.named_text(&name),
            selected: self.0.selected_flag(&name),
            visible: bounds.is_some(),
            focused: self.0.focused_name().as_deref() == Some(name.as_str()),
            in_dynamic_strip,
        })
    }

    fn dynamic_order(&mut self, tabs: &[u8]) -> impl Future<Output = TabOrder> {
        let mut positions: Vec<_> = tabs
            .iter()
            .filter_map(|&id| {
                let name = target_name(Target::Tab(Row::Dynamic, Tab::Number(id)));
                self.0.named_bounds(&name).map(|tab| (id, tab.center().x))
            })
            .collect();
        positions.sort_by(|left, right| left.1.partial_cmp(&right.1).expect("Read tab positions"));
        if positions.windows(2).any(|pair| pair[0].1 == pair[1].1) {
            return ready(TabOrder::TiedCenters);
        }
        ready(TabOrder::Strict(
            positions.into_iter().map(|(id, _)| id).collect(),
        ))
    }

    fn use_right_to_left(&mut self) -> impl Future<Output = ()> {
        let app = &mut self.0;
        for name in ["panel-back", "catalog-stories", "focused-command"] {
            assert!(app.enter_named(name), "Open {name}");
        }
        assert!(app.invoke_named("language-ar"), "Choose Arabic");
        for name in ["show-catalog", "catalog-components", "Tabs"] {
            assert!(app.enter_named(name), "Open {name}");
        }
        ready(())
    }
}
