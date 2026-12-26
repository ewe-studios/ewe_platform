//! Observe the page and collect unexpected notices and controls as well.
use super::super::super::protocol::{AlertDriver, Item, Page, Part};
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
async fn read(driver: &mut DesktopDriver, target: Option<&str>) -> Page {
    snapshot(driver, target, vec![], vec![]).await
}

#[cfg(target_os = "linux")]
const SCROLL_STEP_NOTCHES: i16 = 4;

#[cfg(target_os = "linux")]
const MAX_SCROLL_BANDS: usize = 12;

#[cfg(target_os = "linux")]
const REQUIRED_BAND_KEYS: &[&str] = &[
    "default-heading",
    "workspace-message",
    "variants-heading",
    "recovery-message",
    "payment-message",
    "banner-heading",
    "update-message",
    "disconnected-message",
    "custom-heading",
    "overlap-message",
];

#[cfg(target_os = "linux")]
fn has_all_bands(page: &Page) -> bool {
    REQUIRED_BAND_KEYS.iter().all(|key| page.contains_key(*key))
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
fn scroll_to_banners() -> Vec<WindowStep> {
    scroll_steps("alert-recovery-icon".into(), 20)
}

#[cfg(target_os = "linux")]
fn scroll_to_variants() -> Vec<WindowStep> {
    scroll_steps("alert-update-icon".into(), -20)
}

// Read the tall Alert page in overlapping bands so no middle section is skipped.
// The Size control moves with the examples. Use its measured displacement to join each band.
#[cfg(target_os = "linux")]
async fn read_bands(driver: &mut DesktopDriver, target: Option<&str>) -> Page {
    let mut page = snapshot(driver, target, vec![], vec![]).await;
    if target == Some("size") || has_all_bands(&page) {
        return page;
    }
    let top_size_y = page["size"].y;
    let mut previous_size_y = top_size_y;
    let mut anchor = scroll_anchor(&page, "alert-recovery-icon");
    let mut scrolled_notches: i16 = 0;
    let mut stalled_bands: usize = 0;
    for _ in 0..MAX_SCROLL_BANDS {
        let band = snapshot(
            driver,
            None,
            scroll_steps(anchor, SCROLL_STEP_NOTCHES),
            vec![],
        )
        .await;
        scrolled_notches += SCROLL_STEP_NOTCHES;
        let band_size_y = band["size"].y;
        anchor = scroll_anchor(&band, "alert-update-icon");
        let offset = top_size_y - band_size_y;
        for (id, mut item) in band {
            item.y += offset;
            page.entry(id).or_insert(item);
        }
        if has_all_bands(&page) {
            break;
        }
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
    if scrolled_notches > 0 {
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
    page
}

#[cfg(target_os = "linux")]
async fn read(driver: &mut DesktopDriver, target: Option<&str>) -> Page {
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
        return read_bands(driver, None).await;
    }
    read_bands(driver, target).await
}

impl AlertDriver for DesktopDriver {
    async fn open(&mut self) -> Page {
        self.open_example(Example::Alert).await;
        read(self, None).await
    }
    async fn check_fills(&mut self, rows: &[(&str, Vec<[u8; 3]>)]) {
        let required: Vec<_> = rows
            .iter()
            .map(|(key, _)| selector(&format!("alert-{key}-icon"), ElementRole::Image))
            .collect();
        #[cfg(target_os = "linux")]
        let banners = rows.iter().any(|(key, _)| *key == "update");
        let window = self
            .observe(WindowRequest {
                #[cfg(target_os = "linux")]
                steps: if banners { scroll_to_banners() } else { vec![] },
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
        if banners {
            let restored = self
                .observe(WindowRequest {
                    window: Some(window.window),
                    steps: scroll_to_variants(),
                    required: vec![selector("alert-size", ElementRole::Button)],
                    timeout_millis: 20_000,
                    ..WindowRequest::default()
                })
                .await;
            assert_eq!(restored.window, window.window);
        }
    }
    async fn press(&mut self, target: &str) -> Page {
        read(self, Some(target)).await
    }
}
