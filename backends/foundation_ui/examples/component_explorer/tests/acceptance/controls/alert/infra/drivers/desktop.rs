//! Observe the page and collect unexpected notices and controls as well.
use super::super::super::protocol::{AlertDriver, Item, Page, Part};
#[cfg(target_os = "linux")]
use crate::infra::WindowObservation;
use crate::infra::{
    CheckboxState, DesktopDriver, ElementRole, ElementSelector, Example, WindowRequest, WindowStep,
};
use foundation_ui::gpui::inspection::{ElementCollection, PixelSample};

fn selector(id: &str, role: ElementRole) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role,
        require_bounds: true,
        border: None,
    }
}

async fn snapshot(
    driver: &mut DesktopDriver,
    target: Option<&str>,
    steps: Vec<WindowStep>,
    extra_required: Vec<ElementSelector>,
) -> Page {
    use ElementRole::{Button, Checkbox, Image, RadioButton, Text};
    let mut request = WindowRequest {
        steps,
        required: vec![
            selector("panel-back", Button),
            selector("panel-description", Text),
            selector("alert-size", Button),
        ],
        collect: [Text, Image, Button, Checkbox, RadioButton]
            .into_iter()
            .map(|role| ElementCollection {
                id_prefix: "alert-".into(),
                role,
            })
            .chain([ElementCollection {
                id_prefix: "panel-title".into(),
                role: Text,
            }])
            .collect(),
        timeout_millis: 20_000,
        ..WindowRequest::default()
    };
    request.required.extend(extra_required);
    if let Some(id) = target {
        request.steps.push(WindowStep::Press {
            id: format!("alert-{id}"),
        });
        match id {
            "reporting-dismiss" => request
                .absent
                .push(selector("alert-reporting-message", Text)),
            "size" => request
                .required
                .push(selector("alert-size-medium", RadioButton)),
            choice if choice.starts_with("size-") => request
                .absent
                .push(selector("alert-size-medium", RadioButton)),
            _ => {}
        }
    }
    driver
        .observe(request)
        .await
        .elements
        .into_iter()
        .filter(|(id, item)| {
            if id.starts_with("panel-title") {
                return id == "panel-title" && item.bounds.is_some() && item.role == Some(Text);
            }
            id != "panel-back"
        })
        .map(|(id, item)| {
            let b = item
                .bounds
                .unwrap_or_else(|| panic!("Missing bounds for {id}"));
            let kind = match item.role.expect("Read the accessible role") {
                Text => Part::Text,
                Image => Part::Icon,
                Button => Part::Button,
                RadioButton => Part::Choice(match item.state.expect("Read the checked state") {
                    CheckboxState::Checked => true,
                    CheckboxState::Unchecked => false,
                    CheckboxState::Indeterminate => panic!("Indeterminate size {id}"),
                }),
                other => panic!("Unexpected {other:?} for {id}"),
            };
            (
                id.strip_prefix("alert-").unwrap_or(&id).to_owned(),
                Item {
                    kind,
                    label: item.text,
                    x: b.x,
                    y: b.y,
                    width: b.width,
                    height: b.height,
                },
            )
        })
        .collect()
}

#[cfg(not(target_os = "linux"))]
async fn read(driver: &mut DesktopDriver, target: Option<&str>, _reporting: bool) -> Page {
    snapshot(driver, target, vec![], vec![]).await
}

#[cfg(target_os = "linux")]
const SCROLL_STEP_NOTCHES: i16 = 4;

#[cfg(target_os = "linux")]
const MAX_SCROLL_BANDS: usize = 12;

#[cfg(target_os = "linux")]
fn linux_required(target: Option<&str>, reporting: bool) -> Vec<ElementSelector> {
    use ElementRole::{Button, Image, RadioButton, Text};
    if target == Some("size") {
        return vec![
            selector("alert-size-xsmall", RadioButton),
            selector("alert-size-small", RadioButton),
            selector("alert-size-medium", RadioButton),
            selector("alert-size-large", RadioButton),
        ];
    }
    let mut required = vec![
        selector("panel-title", Text),
        selector("alert-default-heading", Text),
        selector("alert-default-description", Text),
        selector("alert-workspace-icon", Image),
        selector("alert-workspace-title", Text),
        selector("alert-workspace-message", Text),
        selector("alert-members", Text),
        selector("alert-members-access", Text),
        selector("alert-billing", Text),
        selector("alert-variants-heading", Text),
        selector("alert-variants-description", Text),
        selector("alert-maintenance-icon", Image),
        selector("alert-maintenance-title", Text),
        selector("alert-maintenance-message", Text),
        selector("alert-maintenance-dismiss", Button),
        selector("alert-transfer-icon", Image),
        selector("alert-transfer-title", Text),
        selector("alert-transfer-message", Text),
        selector("alert-recovery-icon", Image),
        selector("alert-recovery-message", Text),
        selector("alert-payment-icon", Image),
        selector("alert-payment-title", Text),
        selector("alert-payment-message", Text),
        selector("alert-card", Text),
        selector("alert-funds", Text),
        selector("alert-address", Text),
        selector("alert-banner-heading", Text),
        selector("alert-banner-description", Text),
        selector("alert-update-icon", Image),
        selector("alert-update-message", Text),
        selector("alert-import-icon", Image),
        selector("alert-import-message", Text),
        selector("alert-expiry-icon", Image),
        selector("alert-expiry-message", Text),
        selector("alert-disconnected-icon", Image),
        selector("alert-disconnected-message", Text),
        selector("alert-custom-heading", Text),
        selector("alert-custom-description", Text),
        selector("alert-overlap-icon", Image),
        selector("alert-overlap-title", Text),
        selector("alert-overlap-message", Text),
    ];
    if reporting {
        required.extend([
            selector("alert-reporting-icon", Image),
            selector("alert-reporting-message", Text),
            selector("alert-reporting-dismiss", Button),
        ]);
    }
    required
}

#[cfg(target_os = "linux")]
fn scroll_anchor(band: &Page, fallback: &str) -> String {
    let mut visible: Vec<(&str, f64)> = band
        .iter()
        .filter(|(id, item)| !id.starts_with("panel-") && id.as_str() != "size" && item.y > 0.0)
        .map(|(id, item)| (id.as_str(), item.y + item.height / 2.0))
        .collect();
    visible.sort_by(|(_, a), (_, b)| a.total_cmp(b));
    visible
        .get(visible.len() / 2)
        .map_or_else(|| fallback.to_owned(), |(id, _)| format!("alert-{id}"))
}

#[cfg(target_os = "linux")]
fn scroll_steps(anchor: String, notches: i16) -> Vec<WindowStep> {
    vec![WindowStep::Scroll {
        id: anchor,
        notches,
    }]
}

#[cfg(target_os = "linux")]
fn header_bottom(window: &WindowObservation, frame_y: f64) -> f64 {
    window
        .elements
        .get("panel-description")
        .and_then(|entry| entry.bounds)
        .map_or(frame_y + 140.0, |b| b.y + b.height + 24.0)
}

#[cfg(target_os = "linux")]
fn window_scroll_anchor(
    window: &WindowObservation,
    top_margin: f64,
    frame_bottom: f64,
    fallback: &str,
) -> String {
    let mid = f64::midpoint(top_margin, frame_bottom);
    window
        .elements
        .iter()
        .filter(|(id, item)| {
            id.starts_with("alert-")
                && id.as_str() != "alert-size"
                && item.bounds.is_some_and(|b| {
                    let center = b.y + b.height / 2.0;
                    center > top_margin && center < frame_bottom - 40.0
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
        .map_or_else(|| fallback.to_owned(), |(id, _)| id.clone())
}

#[cfg(target_os = "linux")]
fn fill_request(
    window: Option<u64>,
    required: &[ElementSelector],
    steps: Vec<WindowStep>,
) -> WindowRequest {
    use ElementRole::{Button, Image, Text};
    let mut all_required = required.to_vec();
    all_required.push(selector("panel-description", Text));
    WindowRequest {
        window,
        required: all_required,
        collect: [Text, Image, Button]
            .into_iter()
            .map(|role| ElementCollection {
                id_prefix: "alert-".into(),
                role,
            })
            .collect(),
        steps,
        timeout_millis: 20_000,
        ..WindowRequest::default()
    }
}

// Scroll the Linux Alert viewport until every required banner icon sits below the header inside the window.
#[cfg(target_os = "linux")]
async fn scroll_banners_into_view(
    driver: &mut DesktopDriver,
    required: &[ElementSelector],
) -> (WindowObservation, i16) {
    let icon_ys = |obs: &WindowObservation| -> Vec<f64> {
        required
            .iter()
            .filter_map(|icon| obs.elements.get(&icon.id).and_then(|entry| entry.bounds))
            .map(|b| b.y)
            .collect()
    };
    let mut window = driver.observe(fill_request(None, required, vec![])).await;
    let mut scrolled_notches: i16 = 0;
    let mut stalled_bands: usize = 0;
    let mut previous_ys = icon_ys(&window);
    for _ in 0..MAX_SCROLL_BANDS {
        let frame = window.window_bounds.expect("Measure the Alert window");
        let top_margin = header_bottom(&window, frame.y);
        let mut any_above_header = false;
        let mut all_visible = true;
        for icon in required {
            let Some(b) = window.elements.get(&icon.id).and_then(|entry| entry.bounds) else {
                all_visible = false;
                continue;
            };
            let y_percent = (100. * (b.y + b.height / 2. - frame.y) / frame.height).round();
            if b.y < top_margin {
                any_above_header = true;
                all_visible = false;
            } else if !(0.0..100.0).contains(&y_percent) {
                all_visible = false;
            }
        }
        if all_visible {
            break;
        }
        let anchor = window_scroll_anchor(
            &window,
            top_margin,
            frame.y + frame.height,
            "alert-recovery-icon",
        );
        let notches = if any_above_header {
            -SCROLL_STEP_NOTCHES
        } else {
            SCROLL_STEP_NOTCHES
        };
        window = driver
            .observe(fill_request(
                Some(window.window),
                required,
                scroll_steps(anchor, notches),
            ))
            .await;
        scrolled_notches += notches;
        let next_ys = icon_ys(&window);
        if next_ys.len() == previous_ys.len()
            && next_ys
                .iter()
                .zip(&previous_ys)
                .all(|(next, prev)| (next - prev).abs() <= 1.0)
        {
            stalled_bands += 1;
            if stalled_bands >= 2 {
                break;
            }
        } else {
            stalled_bands = 0;
            previous_ys = next_ys;
        }
    }
    (window, scrolled_notches)
}

// Request every expected Alert element directly so Linux does not depend on wheel scrolling.
#[cfg(target_os = "linux")]
async fn read(driver: &mut DesktopDriver, target: Option<&str>, reporting: bool) -> Page {
    if target == Some("reporting-dismiss") {
        let mut band = snapshot(driver, None, vec![], vec![]).await;
        let top_size_y = band["size"].y;
        let mut previous_size_y = top_size_y;
        let mut scrolled_notches: i16 = 0;
        let mut stalled_bands: usize = 0;
        for _ in 0..MAX_SCROLL_BANDS {
            if band.contains_key("reporting-dismiss") {
                break;
            }
            let anchor = scroll_anchor(&band, "alert-recovery-icon");
            band = snapshot(
                driver,
                None,
                scroll_steps(anchor, SCROLL_STEP_NOTCHES),
                vec![],
            )
            .await;
            scrolled_notches += SCROLL_STEP_NOTCHES;
            let band_size_y = band["size"].y;
            if (band_size_y - previous_size_y).abs() <= 1. {
                stalled_bands += 1;
                if stalled_bands >= 2 {
                    break;
                }
            } else {
                stalled_bands = 0;
                previous_size_y = band_size_y;
            }
        }
        let dismissed = snapshot(driver, target, vec![], vec![]).await;
        if scrolled_notches > 0 {
            let anchor = scroll_anchor(&dismissed, "alert-update-icon");
            let restored = snapshot(
                driver,
                None,
                scroll_steps(anchor, -scrolled_notches),
                vec![],
            )
            .await;
            assert!(
                (restored["size"].y - top_size_y).abs() <= 1.,
                "Restore the initial Alert viewport"
            );
        }
        return snapshot(driver, None, vec![], linux_required(None, reporting)).await;
    }
    snapshot(driver, target, vec![], linux_required(target, reporting)).await
}

impl AlertDriver for DesktopDriver {
    async fn open(&mut self) -> Page {
        self.open_example(Example::Alert).await;
        read(self, None, true).await
    }
    async fn check_fills(&mut self, rows: &[(&str, Vec<[u8; 3]>)]) {
        let required: Vec<_> = rows
            .iter()
            .map(|(key, _)| selector(&format!("alert-{key}-icon"), ElementRole::Image))
            .collect();
        #[cfg(target_os = "linux")]
        let (window, scrolled_notches) = if rows.iter().any(|(key, _)| *key == "update") {
            scroll_banners_into_view(self, &required).await
        } else {
            (
                self.observe(WindowRequest {
                    required: required.clone(),
                    timeout_millis: 20_000,
                    ..WindowRequest::default()
                })
                .await,
                0,
            )
        };
        #[cfg(not(target_os = "linux"))]
        let window = self
            .observe(WindowRequest {
                required: required.clone(),
                timeout_millis: 20_000,
                ..WindowRequest::default()
            })
            .await;
        let frame = window.window_bounds.expect("Measure the Alert window");
        let percent = |offset: f64, extent: f64| {
            let value = (100. * offset / extent).round();
            assert!((0.0..100.0).contains(&value), "Sample inside the window");
            num_traits::ToPrimitive::to_u8(&value).expect("Use a rounded percentage")
        };
        let pixels = required
            .iter()
            .zip(rows)
            .map(|(icon, (_, colors))| {
                let b = window.elements[&icon.id]
                    .bounds
                    .expect("Locate the status icon");
                // Sample the center of the 16-point Medium padding before the icon.
                let x_percent = percent(b.x - frame.x - 8., frame.width);
                let x = frame.x + frame.width * f64::from(x_percent) / 100.;
                assert!(
                    ((b.x - 15.)..(b.x - 1.)).contains(&x),
                    "Resolve the fill beside {}",
                    icon.id
                );
                PixelSample {
                    x_percent,
                    y_percent: percent(b.y + b.height / 2. - frame.y, frame.height),
                    colors: colors.clone(),
                    tolerance: 0,
                }
            })
            .collect();
        let sampled = self
            .observe(WindowRequest {
                window: Some(window.window),
                required,
                pixels,
                ..WindowRequest::default()
            })
            .await;
        assert_eq!(sampled.window, window.window);
        #[cfg(target_os = "linux")]
        if scrolled_notches != 0 {
            let top_margin = header_bottom(&window, frame.y);
            let anchor = window_scroll_anchor(
                &window,
                top_margin,
                frame.y + frame.height,
                "alert-update-icon",
            );
            let restored = self
                .observe(WindowRequest {
                    window: Some(window.window),
                    steps: scroll_steps(anchor, -scrolled_notches),
                    required: vec![selector("alert-size", ElementRole::Button)],
                    timeout_millis: 20_000,
                    ..WindowRequest::default()
                })
                .await;
            assert_eq!(restored.window, window.window);
        }
    }
    async fn press(&mut self, target: &str, reporting: bool) -> Page {
        read(self, Some(target), reporting).await
    }
}
