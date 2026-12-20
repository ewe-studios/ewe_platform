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

async fn read(driver: &mut DesktopDriver, target: Option<&str>) -> Page {
    use ElementRole::{Button, Checkbox, Image, RadioButton, Text};
    let mut request = WindowRequest {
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
        ..WindowRequest::default()
    };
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
        let window = self
            .observe(WindowRequest {
                required: required.clone(),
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
    }
    async fn press(&mut self, target: &str) -> Page {
        read(self, Some(target)).await
    }
}
