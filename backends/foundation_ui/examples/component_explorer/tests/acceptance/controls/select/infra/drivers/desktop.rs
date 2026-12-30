//! Read the actual Select controls in the Explorer window.

use std::{future::Future, pin::Pin};

use foundation_ui::gpui::inspection::ElementCollection;
use foundation_ui_native::infrastructure::testing::desktop::DesktopFormOptions;

use super::super::super::protocol::{
    Action, Caption, Field, Section, SelectProtocol, Selection, VisibleOption,
};
use crate::infra::{
    CheckboxState, DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation,
    WindowRequest, WindowStep,
};

fn selector(id: &str, role: ElementRole) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role,
        require_bounds: true,
        border: None,
    }
}

fn press(id: &str) -> WindowStep {
    WindowStep::Press { id: id.into() }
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

fn steps(field: Field, action: &Action<'_>) -> Vec<WindowStep> {
    let base = prefix(field);
    match action {
        Action::Open | Action::TryLocked => vec![press(&format!("{base}-trigger"))],
        Action::FocusSearch => vec![press(&format!("{base}-query"))],
        Action::Search(query) => query
            .chars()
            .map(|ch| WindowStep::TypeText {
                text: ch.to_string(),
            })
            .collect(),
        Action::Choose(value) => vec![press(&format!("{base}-{}", value.to_lowercase()))],
        Action::EnterPhone(number) => {
            let mut list = Vec::with_capacity(number.chars().count() + 1);
            list.push(press("select-phone"));
            for ch in number.chars() {
                list.push(WindowStep::TypeText {
                    text: ch.to_string(),
                });
            }
            list
        }
        Action::Clear => vec![press("select-clear-country")],
        Action::Enlarge => vec![press("select-size"), press("select-size-large")],
        Action::Lock => vec![press("select-options"), press("select-disabled")],
        Action::Dismiss => vec![press("panel-description")],
    }
}

#[cfg(target_os = "linux")]
const LINUX_SECTIONS: [&str; 9] = [
    "select-country",
    "select-fruit",
    "select-locked",
    "select-interface",
    "select-compact",
    "select-language",
    "select-empty",
    "select-region",
    "select-values",
];

#[cfg(target_os = "linux")]
const LINUX_REPORTS: [&str; 5] = [
    "select-country-summary",
    "select-fruit-summary",
    "select-interface-summary",
    "select-language-summary",
    "select-other-text",
];

#[cfg(target_os = "linux")]
const SCROLL_STEP_NOTCHES: i16 = 4;

#[cfg(target_os = "linux")]
const MAX_SCROLL_STEPS: usize = 16;

#[cfg(target_os = "linux")]
fn extend_required(required: &mut Vec<ElementSelector>, base: &str) {
    use ElementRole::{Button, Text, TextField};
    for section in LINUX_SECTIONS {
        required.push(selector(&format!("{section}-heading"), Text));
        required.push(selector(&format!("{section}-description"), Text));
        if section != "select-values" && section != base {
            required.push(selector(&format!("{section}-trigger"), Button));
        }
    }
    for report in LINUX_REPORTS {
        required.push(selector(report, Text));
    }
    required.push(selector("select-size", Button));
    required.push(selector("select-options", Button));
    required.push(selector("select-phone", TextField));
    required.push(selector("select-send", Button));
}

#[cfg(not(target_os = "linux"))]
fn extend_required(_required: &mut Vec<ElementSelector>, _base: &str) {}

#[cfg(target_os = "linux")]
fn scroll_target(field: Field, action: Option<&Action<'_>>) -> Option<String> {
    match action {
        None | Some(Action::Open | Action::TryLocked) => Some(format!("{}-trigger", prefix(field))),
        Some(Action::EnterPhone(_)) => Some("select-phone".into()),
        Some(Action::Clear) => Some("select-country-trigger".into()),
        Some(Action::Enlarge) => Some("select-size".into()),
        Some(Action::Lock) => Some("select-options".into()),
        Some(Action::FocusSearch | Action::Search(_) | Action::Choose(_) | Action::Dismiss) => None,
    }
}

#[cfg(target_os = "linux")]
fn scroll_anchor(window: &WindowObservation, height: f64) -> String {
    let mid = height / 2.0;
    window
        .elements
        .iter()
        .filter(|(id, item)| {
            id.starts_with("select-")
                && item.bounds.is_some_and(|b| {
                    let center = b.y + b.height / 2.0;
                    center > 140.0 && center < height - 40.0
                })
        })
        .min_by(|(_, a), (_, b)| {
            let da = a
                .bounds
                .map_or(f64::MAX, |r| (r.y + r.height / 2.0 - mid).abs());
            let db = b
                .bounds
                .map_or(f64::MAX, |r| (r.y + r.height / 2.0 - mid).abs());
            da.total_cmp(&db)
        })
        .map_or_else(|| "select-country-heading".into(), |(id, _)| id.clone())
}

#[cfg(target_os = "linux")]
fn popup_height(field: Field) -> f64 {
    match field {
        Field::Fruit => 228.0,
        Field::Compact | Field::Empty => 96.0,
        Field::Language => 136.0,
        Field::Region => 168.0,
        Field::Country | Field::Locked | Field::Interface => 240.0,
    }
}

// Scroll a clipped option inside an open Select popup into view before clicking it.
#[cfg(target_os = "linux")]
async fn ensure_option_visible(
    driver: &mut DesktopDriver,
    field: Field,
    value: &str,
    mut window: WindowObservation,
) -> WindowObservation {
    let base = prefix(field);
    let option_id = format!("{base}-{}", value.to_lowercase());
    let trigger_id = format!("{base}-trigger");
    let Some(trigger) = window.elements.get(&trigger_id).and_then(|e| e.bounds) else {
        return window;
    };
    let popup_top = trigger.y + trigger.height;
    let popup_bottom = popup_top + popup_height(field);
    let base_prefix = format!("{base}-");
    let mut previous_y = window
        .elements
        .get(&option_id)
        .and_then(|item| item.bounds)
        .map(|b| b.y);
    for _ in 0..MAX_SCROLL_STEPS {
        let Some(bounds) = window.elements.get(&option_id).and_then(|item| item.bounds) else {
            break;
        };
        let notches = if bounds.y + bounds.height > popup_bottom - 4.0 {
            SCROLL_STEP_NOTCHES
        } else if bounds.y < popup_top + 4.0 {
            -SCROLL_STEP_NOTCHES
        } else {
            break;
        };
        let anchor = window
            .elements
            .iter()
            .filter(|(id, row)| {
                id.starts_with(&base_prefix)
                    && row.role == Some(ElementRole::RadioButton)
                    && row.bounds.is_some_and(|b| {
                        let center = b.y + b.height / 2.0;
                        center > popup_top && center < popup_bottom
                    })
            })
            .min_by(|(_, a), (_, b)| {
                let ay = a.bounds.map_or(f64::MAX, |r| r.y);
                let by = b.bounds.map_or(f64::MAX, |r| r.y);
                ay.total_cmp(&by)
            })
            .map(|(id, _)| id.clone());
        let Some(anchor) = anchor else {
            break;
        };
        let mut step_request = request(field, None);
        step_request.steps = vec![WindowStep::Scroll {
            id: anchor,
            notches,
        }];
        window = driver.observe(step_request).await;
        let next_y = window
            .elements
            .get(&option_id)
            .and_then(|item| item.bounds)
            .map(|b| b.y);
        if next_y.is_some_and(|ny| previous_y.is_some_and(|py| (ny - py).abs() <= 1.0)) {
            break;
        }
        previous_y = next_y;
    }
    window
}

// Scroll the target control into the visible Linux window before pointer interaction.
#[cfg(target_os = "linux")]
async fn ensure_visible(
    driver: &mut DesktopDriver,
    field: Field,
    action: Option<&Action<'_>>,
) -> WindowObservation {
    let mut window = driver.observe(request(field, None)).await;
    if let Some(Action::Choose(value)) = action {
        return ensure_option_visible(driver, field, value, window).await;
    }
    let Some(target_id) = scroll_target(field, action) else {
        return window;
    };
    let Some(height) = window.window_bounds.map(|b| b.height) else {
        return window;
    };
    let top_margin = window
        .elements
        .get("panel-description")
        .and_then(|entry| entry.bounds)
        .map_or(140.0, |b| b.y + b.height + 4.0);
    // Reserve 400 pixels below the trigger so the 9 INTERFACES options (~345 pixels) fit inside Sway's 958-pixel Wayland window.
    let bottom_limit = (height - 400.0).max(top_margin + 80.0);
    let mut previous_y = window
        .elements
        .get(&target_id)
        .and_then(|item| item.bounds)
        .map(|b| b.y);
    for _ in 0..MAX_SCROLL_STEPS {
        let Some(y) = previous_y else {
            break;
        };
        let notches = if y > bottom_limit {
            SCROLL_STEP_NOTCHES
        } else if y < top_margin {
            -SCROLL_STEP_NOTCHES
        } else {
            break;
        };
        let anchor = scroll_anchor(&window, height);
        let mut step_request = request(field, None);
        step_request.steps = vec![WindowStep::Scroll {
            id: anchor,
            notches,
        }];
        window = driver.observe(step_request).await;
        let next_y = window
            .elements
            .get(&target_id)
            .and_then(|item| item.bounds)
            .map(|b| b.y);
        if next_y.is_some_and(|ny| (ny - y).abs() <= 1.0) {
            break;
        }
        previous_y = next_y;
    }
    window
}

fn request(field: Field, action: Option<&Action<'_>>) -> WindowRequest {
    use ElementRole::{Button, RadioButton, Text, TextField};
    let base = prefix(field);
    let mut required = vec![
        selector(&format!("{base}-trigger"), Button),
        selector("panel-back", Button),
        selector("panel-description", Text),
    ];
    extend_required(&mut required, base);
    WindowRequest {
        required,
        collect: [RadioButton, TextField, Text, Button, ElementRole::Image]
            .into_iter()
            .map(|role| ElementCollection {
                id_prefix: "select-".into(),
                role,
            })
            .chain([ElementCollection {
                id_prefix: "panel-title".into(),
                role: Text,
            }])
            .collect(),
        steps: action.map_or_else(Vec::new, |a| steps(field, a)),
        timeout_millis: 20_000,
        ..WindowRequest::default()
    }
}

fn read(field: Field, window: &WindowObservation) -> Selection {
    let base = prefix(field);
    let trigger = &window.elements[&format!("{base}-trigger")];
    let bounds = trigger.bounds.expect("Measure the current choice");
    let text = |id: &str| window.elements.get(id).map(|entry| entry.text.clone());
    let base_prefix = format!("{base}-");
    let mut results: Vec<_> = window
        .elements
        .iter()
        .filter(|(id, row)| {
            id.starts_with(&base_prefix) && row.role == Some(ElementRole::RadioButton)
        })
        .map(|(_, row)| VisibleOption {
            label: row.text.clone(),
            selected: match row.state {
                Some(CheckboxState::Checked) => Some(true),
                Some(CheckboxState::Unchecked) => Some(false),
                _ => None,
            },
            width: row.bounds.expect("Measure option").width,
            top: row.bounds.expect("Locate option").y,
        })
        .collect();
    results.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut entries: Vec<_> = window
        .elements
        .iter()
        .filter(|(id, _)| id.starts_with("select-"))
        .collect();
    entries.sort_by(|(_, a), (_, b)| match (a.bounds, b.bounds) {
        (Some(a), Some(b)) => a.y.total_cmp(&b.y),
        (a, b) => a.is_none().cmp(&b.is_none()),
    });
    let reports = entries
        .iter()
        .filter(|(id, _)| id.ends_with("-summary") || id.as_str() == "select-other-text")
        .map(|(_, v)| v.text.clone())
        .collect();
    let triggers = entries
        .iter()
        .filter(|(id, v)| id.ends_with("-trigger") && v.role == Some(ElementRole::Button))
        .map(|(_, v)| (v.text.clone(), v.enabled))
        .collect();
    let caption = |id: &str| {
        window
            .elements
            .get(id)
            .filter(|entry| entry.role == Some(ElementRole::Text))
            .map(|entry| Caption {
                text: entry.text.clone(),
                position: entry
                    .bounds
                    .filter(|b| b.width > 0. && b.height > 0.)
                    .map(|b| (b.x, b.y)),
            })
    };
    let mut sections = vec![Section {
        key: "panel".into(),
        heading: caption("panel-title"),
        description: caption("panel-description"),
    }];
    for (id, _) in &entries {
        if let Some(key) = id
            .strip_suffix("-heading")
            .filter(|key| !key.contains("-group-"))
        {
            sections.push(Section {
                key: key.into(),
                heading: caption(id),
                description: caption(&format!("{key}-description")),
            });
        }
    }
    let groups = window
        .elements
        .iter()
        .filter(|(id, _)| id.starts_with(&format!("{base}-group-")) && id.ends_with("-heading"))
        .map(|(_, heading)| heading.text.clone())
        .collect();
    let empty = text(&format!("{base}-empty"));
    let open = !results.is_empty()
        || empty.is_some()
        || window.elements.contains_key(&format!("{base}-query"));
    Selection {
        title: trigger.text.clone(),
        open,
        width: bounds.width,
        height: bounds.height,
        enabled: trigger.enabled,
        groups,
        results,
        empty,
        reports,
        triggers,
        sections,
        send: text("select-send"),
        phone: text("select-phone"),
    }
}

impl SelectProtocol for DesktopDriver {
    fn open_example_and_observe(
        &mut self,
        field: Field,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + '_>> {
        Box::pin(async move {
            self.open_example(Example::Select).await;
            #[cfg(target_os = "linux")]
            let view = ensure_visible(self, field, None).await;
            #[cfg(not(target_os = "linux"))]
            let view = self.observe(request(field, None)).await;
            read(field, &view)
        })
    }
    fn act_and_observe<'a>(
        &'a mut self,
        field: Field,
        action: Action<'a>,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + 'a>> {
        Box::pin(async move {
            let action_request = request(field, Some(&action));
            let interval = DesktopFormOptions::default().interval;
            if matches!(action, Action::TryLocked | Action::FocusSearch) {
                #[cfg(target_os = "linux")]
                if matches!(action, Action::TryLocked) {
                    let _ = ensure_visible(self, field, Some(&action)).await;
                } else {
                    let current = self.observe(request(field, None)).await;
                    let query_id = format!("{}-query", prefix(field));
                    let in_window = current
                        .window_bounds
                        .zip(current.elements.get(&query_id).and_then(|e| e.bounds))
                        .is_some_and(|(frame, bounds)| {
                            let x = bounds.x + bounds.width / 2.0;
                            let y = bounds.y + bounds.height / 2.0;
                            (0.0..frame.width).contains(&x) && (0.0..frame.height).contains(&y)
                        });
                    if !in_window {
                        return read(field, &current);
                    }
                }
                return read(field, &self.observe(action_request).await);
            }
            #[cfg(target_os = "linux")]
            let before = ensure_visible(self, field, Some(&action)).await;
            #[cfg(not(target_os = "linux"))]
            let before = self.observe(request(field, None)).await;
            let after = self
                .observe_until(action_request, interval, |after| {
                    changed(field, &action, &before, after)
                })
                .await;
            read(field, &after)
        })
    }
}

// Wait for the product to publish an update before the scenario checks its value.
fn changed(
    field: Field,
    action: &Action<'_>,
    before: &WindowObservation,
    after: &WindowObservation,
) -> bool {
    let base = format!("{}-", prefix(field));
    let trigger = format!("{base}trigger");
    let field_changed = || {
        !before
            .elements
            .keys()
            .filter(|id| id.starts_with(&base))
            .eq(after.elements.keys().filter(|id| id.starts_with(&base)))
    };
    let before_trigger = &before.elements[&trigger];
    let after_trigger = &after.elements[&trigger];
    match action {
        Action::Search(query) => {
            let needle = query.to_ascii_lowercase();
            let mut count = 0usize;
            let options_match = after
                .elements
                .iter()
                .filter(|(id, row)| {
                    id.starts_with(&base) && row.role == Some(ElementRole::RadioButton)
                })
                .all(|(_, row)| {
                    count += 1;
                    row.text.to_ascii_lowercase().contains(&needle)
                });
            let group_prefix = format!("{base}group-");
            let groups_ready = !matches!(field, Field::Country)
                || after
                    .elements
                    .keys()
                    .any(|id| id.starts_with(&group_prefix) && id.ends_with("-heading"));
            after
                .elements
                .get(&format!("{}-query", prefix(field)))
                .is_some_and(|entry| entry.text == *query)
                && field_changed()
                && count > 0
                && options_match
                && groups_ready
        }
        Action::Open | Action::Choose(_) => {
            field_changed() || before_trigger.text != after_trigger.text
        }
        Action::Dismiss => !after
            .elements
            .contains_key(&format!("{}-empty", prefix(field))),
        Action::Clear => before_trigger.text != after_trigger.text,
        Action::Lock => before_trigger.enabled != after_trigger.enabled,
        Action::Enlarge => {
            before_trigger.bounds.map(|b| b.height) != after_trigger.bounds.map(|b| b.height)
        }
        Action::EnterPhone(number) => after
            .elements
            .get("select-phone")
            .is_some_and(|entry| entry.text == *number),
        Action::TryLocked | Action::FocusSearch => false,
    }
}
