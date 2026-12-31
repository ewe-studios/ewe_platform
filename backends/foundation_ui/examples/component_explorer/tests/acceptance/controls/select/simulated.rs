//! Run the Select acceptance suite through the simulated desktop host.

#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use std::{
    collections::BTreeSet,
    future::{ready, Future},
    pin::Pin,
    sync::mpsc,
    thread,
};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use protocol::{Action, Caption, Field, Section, SelectProtocol, Selection, VisibleOption};
use spec::{desktop_cases, SelectSpec};

use super::click_named;
use crate::simulated_owned_outcomes::FrameCatalog;

type SessionTask = Box<dyn FnOnce(&mut HeadlessDesktop) + Send>;

struct SelectSession {
    tx: Option<mpsc::Sender<SessionTask>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl SelectSession {
    async fn open(server: bool) -> Self {
        let mut catalog = FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        catalog.tap("Select").await;
        let (view, core) = catalog.into_view();
        let (tx, rx) = mpsc::channel::<SessionTask>();
        let (ready_tx, ready_rx) = mpsc::channel::<()>();
        let handle = thread::Builder::new()
            .name("select-headless".to_owned())
            .spawn(move || {
                let theme = crate::native_theme().expect("Load the Explorer theme");
                let assets = crate::launch_assets();
                let mut host = HeadlessDesktop::open_with_launch(
                    view,
                    Some(core),
                    size(px(1141.), px(1399.)),
                    theme,
                    &assets,
                    !server,
                );
                host.set_reduce_motion(true);
                host.redraw();
                let _ = ready_tx.send(());
                while let Ok(task) = rx.recv() {
                    task(&mut host);
                }
            })
            .expect("Start the Select headless desktop thread");
        ready_rx.recv().expect("Wait for the Select desktop setup");
        Self {
            tx: Some(tx),
            handle: Some(handle),
        }
    }

    fn run<R: Send + 'static>(
        &self,
        f: impl FnOnce(&mut HeadlessDesktop) -> R + Send + 'static,
    ) -> R {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .as_ref()
            .expect("Select session is open")
            .send(Box::new(move |host| {
                let _ = reply_tx.send(f(host));
            }))
            .expect("Send task to Select desktop thread");
        reply_rx
            .recv()
            .expect("Receive result from Select desktop thread")
    }

    fn close(mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for SelectSession {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct Fixture<const SERVER: bool>(Option<SelectSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

desktop_cases!(desktop_local, Local);
desktop_cases!(desktop_in_process_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(SelectSession::open(SERVER).await);
        Ok(())
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(session) = self.0.take() {
            session.close();
        }
        ready(())
    }
}

fn prefix(field: Field) -> &'static str {
    match field {
        Field::Country => "select-country",
        Field::Fruit => "select-fruit",
        Field::Locked => "select-locked",
        Field::Interface => "select-interface",
        Field::Compact => "select-compact",
        Field::Language => "select-language",
        Field::Empty => "select-empty",
        Field::Region => "select-region",
    }
}

fn type_text(app: &mut HeadlessDesktop, text: &str) {
    for ch in text.chars() {
        let key = match ch {
            ' ' => "space".to_owned(),
            c if c.is_ascii_uppercase() => format!("shift-{}", c.to_ascii_lowercase()),
            c => c.to_string(),
        };
        app.press_key(&key);
        app.redraw();
    }
}

fn read_results(
    app: &mut HeadlessDesktop,
    results_id: &str,
    group_prefix: &str,
    empty_id: &str,
) -> Vec<VisibleOption> {
    let mut results: Vec<_> = app
        .displayed_descendants(results_id)
        .into_iter()
        .filter(|(id, _)| {
            !id.starts_with(group_prefix) && id != empty_id && !id.ends_with("-heading")
        })
        .map(|(id, _)| {
            let bounds = app
                .named_bounds(&id)
                .unwrap_or_else(|| panic!("Measure option {id}"));
            VisibleOption {
                label: app
                    .named_text(&id)
                    .unwrap_or_else(|| panic!("Read option {id}")),
                selected: app.checked_flag(&id),
                width: bounds.size.width.into(),
                top: bounds.top().into(),
            }
        })
        .collect();
    results.sort_by(|a, b| a.top.total_cmp(&b.top));
    results
}

fn read_sections(app: &mut HeadlessDesktop, entries: &[(String, Option<f32>)]) -> Vec<Section> {
    let caption = |app: &mut HeadlessDesktop, id: &str| {
        let text = app.named_text(id)?;
        let position = app
            .named_bounds(id)
            .filter(|bounds| bounds.size.width > px(0.) && bounds.size.height > px(0.))
            .map(|bounds| {
                (
                    f64::from(f32::from(bounds.left())),
                    f64::from(f32::from(bounds.top())),
                )
            });
        Some(Caption { text, position })
    };
    let mut sections = vec![Section {
        key: "panel".into(),
        heading: caption(app, "panel-title"),
        description: caption(app, "panel-description"),
    }];
    for (id, _) in entries {
        if let Some(key) = id
            .strip_suffix("-heading")
            .filter(|key| !key.contains("-group-"))
        {
            sections.push(Section {
                key: key.into(),
                heading: caption(app, id),
                description: caption(app, &format!("{key}-description")),
            });
        }
    }
    sections
}

fn read(app: &mut HeadlessDesktop, field: Field) -> Selection {
    let base = prefix(field);
    let trigger_id = format!("{base}-trigger");
    let trigger_bounds = app
        .named_bounds(&trigger_id)
        .unwrap_or_else(|| panic!("Measure {trigger_id}"));
    let trigger_title = app
        .named_text(&trigger_id)
        .unwrap_or_else(|| panic!("Read {trigger_id}"));
    let trigger_enabled = app.named_enabled(&trigger_id);

    let results_id = format!("{base}-results");
    let group_prefix = format!("{base}-group-");
    let empty_id = format!("{base}-empty");
    let results = read_results(app, &results_id, &group_prefix, &empty_id);

    let descendants = app.displayed_descendants("panel-content");
    let mut seen_ids = BTreeSet::new();
    let mut entries: Vec<_> = descendants
        .into_iter()
        .filter(|(id, _)| id.starts_with("select-") && seen_ids.insert(id.clone()))
        .map(|(id, _)| {
            let top = app.named_bounds(&id).map(|bounds| f32::from(bounds.top()));
            (id, top)
        })
        .collect();
    entries.sort_by(|(_, a), (_, b)| match (a, b) {
        (Some(lhs), Some(rhs)) => lhs.total_cmp(rhs),
        (lhs, rhs) => lhs.is_none().cmp(&rhs.is_none()),
    });

    let reports = entries
        .iter()
        .filter(|(id, _)| id.ends_with("-summary") || id.as_str() == "select-other-text")
        .filter_map(|(id, _)| app.named_text(id))
        .collect();

    let triggers = entries
        .iter()
        .filter(|(id, _)| id.ends_with("-trigger"))
        .filter_map(|(id, _)| Some((app.named_text(id)?, app.named_enabled(id))))
        .collect();

    let sections = read_sections(app, &entries);

    let groups = entries
        .iter()
        .filter(|(id, _)| id.starts_with(&group_prefix) && id.ends_with("-heading"))
        .filter_map(|(id, _)| app.named_text(id))
        .collect();

    let empty = app.named_text(&empty_id);
    let open = !results.is_empty()
        || empty.is_some()
        || app.named_bounds(&format!("{base}-query")).is_some();

    let phone = app
        .draft_value("select-phone")
        .or_else(|| app.named_value("select-phone"))
        .or_else(|| app.named_text("select-phone"));

    Selection {
        title: trigger_title,
        open,
        width: trigger_bounds.size.width.into(),
        height: trigger_bounds.size.height.into(),
        enabled: trigger_enabled,
        groups,
        results,
        empty,
        reports,
        triggers,
        sections,
        send: app.named_text("select-send"),
        phone,
    }
}

enum OwnedAction {
    Open,
    FocusSearch,
    Search(String),
    Choose(String),
    EnterPhone(String),
    Clear,
    Enlarge,
    Lock,
    Dismiss,
}

impl From<Action<'_>> for OwnedAction {
    fn from(action: Action<'_>) -> Self {
        match action {
            Action::Open | Action::TryLocked => Self::Open,
            Action::FocusSearch => Self::FocusSearch,
            Action::Search(query) => Self::Search(query.to_owned()),
            Action::Choose(value) => Self::Choose(value.to_owned()),
            Action::EnterPhone(number) => Self::EnterPhone(number.to_owned()),
            Action::Clear => Self::Clear,
            Action::Enlarge => Self::Enlarge,
            Action::Lock => Self::Lock,
            Action::Dismiss => Self::Dismiss,
        }
    }
}

impl<const SERVER: bool> SelectProtocol for Fixture<SERVER> {
    fn open_example_and_observe(
        &mut self,
        field: Field,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + '_>> {
        let session = self.0.as_ref().expect("Open the Select fixture");
        Box::pin(ready(session.run(move |app| read(app, field))))
    }

    fn act_and_observe<'a>(
        &'a mut self,
        field: Field,
        action: Action<'a>,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + 'a>> {
        let session = self.0.as_ref().expect("Open the Select fixture");
        let action = OwnedAction::from(action);
        Box::pin(ready(session.run(move |app| {
            let base = prefix(field);
            match action {
                OwnedAction::Open => {
                    click_named(
                        app,
                        &format!("{base}-trigger"),
                        Some("select-country-heading"),
                    );
                }
                OwnedAction::FocusSearch => {
                    click_named(
                        app,
                        &format!("{base}-query"),
                        Some("select-country-heading"),
                    );
                }
                OwnedAction::Search(query) => type_text(app, &query),
                OwnedAction::Choose(value) => {
                    let option_id = format!("{base}-{}", value.to_lowercase());
                    let results_id = format!("{base}-results");
                    if let (Some(view), Some(bounds), Some(offset)) = (
                        app.named_bounds(&results_id),
                        app.named_bounds(&option_id),
                        app.vertical_scroll_offset(&results_id),
                    ) {
                        if !view.contains(&bounds.center()) {
                            app.scroll_to_offset(
                                &results_id,
                                offset + view.center().y - bounds.center().y,
                            );
                        }
                    }
                    click_named(app, &option_id, Some("select-country-heading"));
                }
                OwnedAction::EnterPhone(number) => {
                    click_named(app, "select-phone", Some("select-country-heading"));
                    type_text(app, &number);
                }
                OwnedAction::Clear => {
                    click_named(app, "select-clear-country", Some("select-country-heading"));
                }
                OwnedAction::Enlarge => {
                    click_named(app, "select-size", Some("select-country-heading"));
                    click_named(app, "select-size-large", Some("select-country-heading"));
                }
                OwnedAction::Lock => {
                    click_named(app, "select-options", Some("select-country-heading"));
                    click_named(app, "select-disabled", Some("select-country-heading"));
                }
                OwnedAction::Dismiss => {
                    click_named(app, "panel-description", Some("select-country-heading"));
                }
            }
            read(app, field)
        })))
    }
}
