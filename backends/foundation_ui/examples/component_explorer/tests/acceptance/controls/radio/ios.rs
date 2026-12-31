//! Run the shared Radio executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::{IosElementFrame, IosElementState},
    inspect::visual::VisualRenderMode,
};

use super::{
    protocol::{
        AccessibleRadio, Choice, Control, Description, Focus, GroupReading, Key, LayoutReading,
        Orientation, RadioPanel, RenderedChoice, Size,
    },
    spec::RadioSpec,
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

const CHOICES: [Choice; 6] = [
    Choice::Standard,
    Choice::Express,
    Choice::Pickup,
    Choice::Monthly,
    Choice::Yearly,
    Choice::Lifetime,
];

fn choice_name(choice: Choice) -> &'static str {
    match choice {
        Choice::Standard => "radio-standard",
        Choice::Express => "radio-express",
        Choice::Pickup => "radio-pickup",
        Choice::Monthly => "radio-monthly",
        Choice::Yearly => "radio-yearly",
        Choice::Lifetime => "radio-lifetime",
    }
}

fn choice_label(choice: Choice) -> &'static str {
    match choice {
        Choice::Standard => "Standard delivery",
        Choice::Express => "Express delivery",
        Choice::Pickup => "Store pickup",
        Choice::Monthly => "Monthly",
        Choice::Yearly => "Yearly",
        Choice::Lifetime => "Lifetime",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "radio-size-xsmall",
        Size::Small => "radio-size-small",
        Size::Medium => "radio-size-medium",
        Size::Large => "radio-size-large",
    }
}

fn size_label(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "Size: XSmall",
        Size::Small => "Size: Small",
        Size::Medium => "Size: Medium",
        Size::Large => "Size: Large",
    }
}

struct IosRadio<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosRadio<'_> {
    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    fn is_selected(state: &IosElementState) -> bool {
        state.selected || state.value.as_deref() == Some("Selected")
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_on_screen(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_on_screen(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn choice_frames(&mut self, choices: [Choice; 3]) -> Option<[IosElementFrame; 3]> {
        let mut frames = Vec::with_capacity(3);
        for choice in choices {
            let id = choice_name(choice);
            if !self.scroll_to_element(id).await {
                return None;
            }
            let state = self.driver.read_element(id).await.ok()?;
            if !state.exists {
                return None;
            }
            let frame = state.frame?;
            if frame.width <= 0.0 || frame.height <= 0.0 {
                return None;
            }
            frames.push(frame);
        }
        frames.try_into().ok()
    }

    fn orientation(frames: &[IosElementFrame; 3]) -> Option<Orientation> {
        let [a, b, c] = frames;
        if a.y + a.height <= b.y + 2.0 && b.y + b.height <= c.y + 2.0 {
            Some(Orientation::Vertical)
        } else if a.x + a.width <= b.x + 2.0
            && b.x + b.width <= c.x + 2.0
            && (a.y - c.y).abs() <= 8.0
        {
            Some(Orientation::Horizontal)
        } else {
            None
        }
    }
}

impl RadioPanel for IosRadio<'_> {
    #[allow(clippy::too_many_lines)]
    async fn activate(&mut self, control: Control) -> bool {
        match control {
            Control::Components => {
                if let Ok(state) = self.driver.read_element("Radio").await {
                    if state.exists {
                        return true;
                    }
                }
                self.driver
                    .read_element("component-search")
                    .await
                    .is_ok_and(|state| state.exists)
                    || self.driver.tap("catalog-components").await.is_ok()
            }
            Control::Card => {
                let opened = if self
                    .driver
                    .read_element("Radio")
                    .await
                    .is_ok_and(|state| state.exists && state.hittable)
                {
                    self.driver.tap("Radio").await.is_ok()
                } else {
                    self.driver.open_panel("Radio").await.is_ok()
                };
                if !opened {
                    return false;
                }
                self.driver
                    .wait_for_element("radio-standard", "Radio detail loaded", |state| {
                        state.exists
                    })
                    .await
                    .is_ok()
            }
            Control::PreviewExpress => {
                if !self.scroll_to_element("gallery-radio-express").await {
                    return false;
                }
                let Ok(state) = self.driver.read_element("gallery-radio-express").await else {
                    return false;
                };
                if !state.exists
                    || !state.enabled
                    || self.driver.tap("gallery-radio-express").await.is_err()
                {
                    return false;
                }
                let _ = self.driver.wait_settled().await;
                true
            }
            Control::Choice(choice) => {
                let id = choice_name(choice);
                if !self.scroll_to_element(id).await {
                    return false;
                }
                let Ok(state) = self.driver.read_element(id).await else {
                    return false;
                };
                if !state.exists || !state.enabled {
                    return false;
                }
                if self.driver.tap(id).await.is_err() {
                    return false;
                }
                let _ = self.driver.wait_settled().await;
                self.driver
                    .wait_for_element(id, &format!("{id} selected"), Self::is_selected)
                    .await
                    .is_ok()
            }
            Control::Size(size) => {
                let id = size_name(size);
                let open = match self.driver.read_element(id).await {
                    Ok(state) if state.exists => true,
                    _ => {
                        if !self.scroll_to_element("radio-size").await {
                            return false;
                        }
                        self.driver.tap("radio-size").await.is_ok()
                            && self
                                .driver
                                .wait_for_element(id, &format!("{id} visible"), |s| s.exists)
                                .await
                                .is_ok()
                    }
                };
                if !open || !self.scroll_to_element(id).await || self.driver.tap(id).await.is_err()
                {
                    return false;
                }
                let _ = self.driver.wait_settled().await;
                let expected = size_label(size);
                self.driver
                    .wait_for_element("radio-size", expected, |state| {
                        state.exists && state.label.trim() == expected
                    })
                    .await
                    .is_ok()
            }
            Control::Back => {
                if self.driver.go_back().await.is_err() {
                    return false;
                }
                let _ = self.driver.wait_settled().await;
                true
            }
            Control::Reset => {
                if !self.scroll_to_element("radio-reset").await {
                    return false;
                }
                if self.driver.tap("radio-reset").await.is_err() {
                    return false;
                }
                let _ = self.driver.wait_settled().await;
                let _ = self.scroll_to_element("radio-standard").await;
                self.driver
                    .wait_for_element("radio-standard", "Standard restored", Self::is_selected)
                    .await
                    .is_ok()
            }
        }
    }

    async fn filter_gallery(&mut self, query: &str) {
        if self.scroll_to_element("component-search").await {
            let _ = self.driver.type_text("component-search", query).await;
            let _ = self.driver.wait_settled().await;
        }
    }

    async fn click_choice(&mut self, choice: Choice) {
        let id = choice_name(choice);
        if self.scroll_to_element(id).await {
            let _ = self.driver.tap(id).await;
            let _ = self.driver.wait_settled().await;
        }
    }

    async fn focus_choice(&mut self, choice: Choice) -> bool {
        let id = choice_name(choice);
        if !self.scroll_to_element(id).await {
            return false;
        }
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists && state.enabled && state.hittable)
    }

    async fn press_key(&mut self, key: Key) {
        let key_name = match key {
            Key::Down => "down",
            Key::Tab => "tab",
            Key::Right => "right",
            Key::ShiftTab => "shift-tab",
            Key::Up => "up",
        };
        let _ = self.driver.press_key(key_name).await;
        let _ = self.driver.wait_settled().await;
    }

    async fn use_comparison_viewport(&mut self) {
        let _ = self.driver.wait_settled().await;
    }

    async fn groups(&mut self) -> GroupReading {
        let mut choices = Vec::with_capacity(CHOICES.len());
        let mut accessible = Vec::with_capacity(CHOICES.len());
        for choice in CHOICES {
            let id = choice_name(choice);
            let _ = self.scroll_to_element(id).await;
            let state = self.driver.read_element(id).await.ok();
            let checked = state
                .as_ref()
                .filter(|item| item.exists)
                .map(Self::is_selected);
            let disabled = state
                .as_ref()
                .filter(|item| item.exists)
                .map(|item| !item.enabled);
            if let Some(item) = state.as_ref().filter(|item| item.exists) {
                let expected = choice_label(choice);
                let label = item.label.trim();
                let name = if label.is_empty() || label.starts_with(expected) {
                    expected.to_owned()
                } else {
                    label.to_owned()
                };
                accessible.push(AccessibleRadio { name, checked });
            }
            choices.push(RenderedChoice {
                choice,
                checked,
                disabled,
            });
        }
        GroupReading {
            choices: choices
                .try_into()
                .unwrap_or_else(|_| unreachable!("CHOICES has 6 items")),
            accessible,
            error: None,
        }
    }

    async fn layout(&mut self) -> LayoutReading {
        let delivery = self
            .choice_frames([Choice::Standard, Choice::Express, Choice::Pickup])
            .await;
        let billing = self
            .choice_frames([Choice::Monthly, Choice::Yearly, Choice::Lifetime])
            .await;
        let panel_frame = self
            .driver
            .read_element("panel-content")
            .await
            .ok()
            .filter(|state| state.exists)
            .and_then(|state| state.frame);
        let fallback_frame = if panel_frame.is_some() {
            panel_frame
        } else {
            self.driver
                .read_element("application")
                .await
                .ok()
                .and_then(|state| state.frame)
        };
        let billing_fits_panel =
            fallback_frame
                .zip(billing.as_ref())
                .is_some_and(|(panel, [monthly, _, lifetime])| {
                    monthly.x >= panel.x - 2.0
                        && lifetime.x + lifetime.width <= panel.x + panel.width + 2.0
                });
        LayoutReading {
            delivery: delivery.as_ref().and_then(Self::orientation),
            billing: billing.as_ref().and_then(Self::orientation),
            billing_fits_panel,
        }
    }

    async fn descriptions(&mut self) -> [Description; 3] {
        let ids = [
            "radio-standard-description",
            "radio-express-description",
            "radio-pickup-description",
        ];
        let mut results = Vec::with_capacity(ids.len());
        for id in ids {
            let _ = self.scroll_to_element(id).await;
            let state = self.driver.read_element(id).await.ok();
            let text = state.as_ref().filter(|item| item.exists).map(|item| {
                if item.label.trim().is_empty() {
                    item.value.clone().unwrap_or_default().trim().to_owned()
                } else {
                    item.label.trim().to_owned()
                }
            });
            let visible = state.is_some_and(|item| {
                item.exists
                    && item
                        .frame
                        .is_some_and(|frame| frame.width > 0.0 && frame.height > 0.0)
            });
            results.push(Description { text, visible });
        }
        results
            .try_into()
            .unwrap_or_else(|_| unreachable!("Three delivery descriptions"))
    }

    fn focus(&mut self) -> impl std::future::Future<Output = Option<Focus>> {
        // IosElementState does not report keyboard focus; never synthesize local focus state.
        std::future::ready(None)
    }

    async fn preview_express_checked(&mut self) -> Option<bool> {
        if !self.scroll_to_element("gallery-radio-express").await {
            return None;
        }
        self.driver
            .read_element("gallery-radio-express")
            .await
            .ok()
            .filter(|state| state.exists)
            .map(|state| Self::is_selected(&state))
    }

    async fn size_selected(&mut self, size: Size) -> Option<bool> {
        let _ = self.scroll_to_element("radio-size").await;
        let state = self.driver.read_element("radio-size").await.ok()?;
        state.exists.then(|| state.label.trim() == size_label(size))
    }

    async fn section_text(&mut self, id: &str) -> Option<String> {
        let _ = self.scroll_to_element(id).await;
        let state = self.driver.read_element(id).await.ok()?;
        if !state.exists {
            return None;
        }
        let text = if state.label.trim().is_empty() {
            state.value.unwrap_or_default()
        } else {
            state.label
        };
        Some(text.trim().to_owned())
    }
}

macro_rules! register_ios_case {
    ($mode:expr, $name:ident => $scenario:ident $(($index:literal))?) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut driver = IosExplorerDriver::start($mode)
                    .await
                    .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}", mode = $mode));
                let mut panel = IosRadio {
                    driver: &mut driver,
                };
                RadioSpec::new(&mut panel).$scenario($($index)?).await;
                driver.finish().await.expect("Finish iOS Explorer session");
            });
        }
    };
}

macro_rules! register_ios_modes {
    ($($name:ident => $scenario:ident $(($index:literal))?);+ $(;)?) => {
        mod server_rendered {
            use super::*;

            $(register_ios_case!(VisualRenderMode::ServerRendered, $name => $scenario $(($index))?);)+
        }

        mod on_device {
            use super::*;

            $(register_ios_case!(VisualRenderMode::OnDevice, $name => $scenario $(($index))?);)+
        }
    };
}

register_ios_modes!(
    read_delivery_descriptions => descriptions_explain_delivery_options;
    headings_and_descriptions => headings_and_descriptions_match_radio_cards;
    choose_express => express_replaces_standard_and_keeps_billing;
    click_disabled_pickup => clicking_pickup_keeps_express_and_billing;
    try_pickup_with_enter => pickup_rejects_keyboard_activation;
    choose_monthly => changing_billing_keeps_express(0);
    choose_lifetime => changing_billing_keeps_express(1);
    choose_yearly => changing_billing_keeps_express(2);
    choose_standard => standard_replaces_express_and_keeps_billing;
    choose_extra_small => changing_size_preserves_both_choices(0);
    choose_small => changing_size_preserves_both_choices(1);
    choose_medium => changing_size_preserves_both_choices(2);
    choose_large => changing_size_preserves_both_choices(3);
    orientations => the_two_groups_follow_their_orientations;
    billing_fits => the_billing_choices_fit_in_the_panel;
    reset_in_detail => reset_in_detail_restores_both_defaults;
);
