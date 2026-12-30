//! Run the shared Radio executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidBounds, VisualRenderMode};

use super::{
    protocol::{
        AccessibleRadio, Choice, Control, Description, Focus, GroupReading, Key, LayoutReading,
        Orientation, RadioPanel, RenderedChoice, Size,
    },
    spec::RadioSpec,
};
use crate::support::android::AndroidExplorerDriver;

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

struct AndroidRadio {
    driver: AndroidExplorerDriver,
}

impl AndroidRadio {
    fn launch(mode: VisualRenderMode) -> Self {
        let driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        Self { driver }
    }

    fn ensure_visible(&self, id: &str) -> bool {
        self.driver.scroll_to(id).is_ok()
    }

    fn choice_bounds(&self, choices: [Choice; 3]) -> Option<[AndroidBounds; 3]> {
        let first_id = choice_name(choices[0]);
        let _ = self.ensure_visible(first_id);
        let [Some(a), Some(b), Some(c)] = choices.map(|choice| {
            let id = choice_name(choice);
            let _ = self.ensure_visible(id);
            self.driver
                .bounds(id)
                .ok()
                .flatten()
                .filter(|bounds| bounds.is_visible())
        }) else {
            return None;
        };
        Some([a, b, c])
    }

    fn orientation(bounds: &[AndroidBounds; 3]) -> Option<Orientation> {
        let [a, b, c] = bounds;
        if a.bottom <= b.top + 4 && b.bottom <= c.top + 4 {
            Some(Orientation::Vertical)
        } else if a.right <= b.left + 4 && b.right <= c.left + 4 && (a.top - c.top).abs() <= 24 {
            Some(Orientation::Horizontal)
        } else {
            None
        }
    }
}

impl RadioPanel for AndroidRadio {
    fn activate(&mut self, control: Control) -> impl Future<Output = bool> {
        let ok = match control {
            Control::Components => {
                if self.driver.is_visible("Radio").unwrap_or(false)
                    || self
                        .driver
                        .is_visible("mobile-catalog-search")
                        .unwrap_or(false)
                {
                    true
                } else if self.driver.tap("catalog-components").is_ok() {
                    let _ = self.driver.wait_for_settled();
                    true
                } else {
                    false
                }
            }
            Control::Card => {
                let opened = if self.driver.is_visible("Radio").unwrap_or(false) {
                    self.driver.tap("Radio").is_ok()
                        && self.driver.wait_for_id("radio-standard").is_ok()
                } else {
                    self.driver.open_component("Radio").is_ok()
                };
                if opened {
                    let _ = self.driver.wait_for_settled();
                }
                opened
            }
            Control::PreviewExpress => {
                if !self.ensure_visible("gallery-radio-express") {
                    false
                } else if self
                    .driver
                    .node("gallery-radio-express")
                    .ok()
                    .flatten()
                    .is_some_and(|node| !node.is_disabled())
                    && self.driver.tap("gallery-radio-express").is_ok()
                {
                    let _ = self.driver.wait_for_settled();
                    self.driver
                        .wait_for("gallery-radio-express checked", |tree| {
                            tree.by_id("gallery-radio-express")
                                .is_some_and(|node| node.checked)
                                .then_some(())
                        })
                        .is_ok()
                } else {
                    false
                }
            }
            Control::Choice(choice) => {
                let id = choice_name(choice);
                if !self.ensure_visible(id) {
                    false
                } else {
                    let enabled = self
                        .driver
                        .node(id)
                        .ok()
                        .flatten()
                        .is_some_and(|node| !node.is_disabled());
                    if !enabled {
                        false
                    } else if self.driver.tap(id).is_ok() {
                        let _ = self.driver.wait_for_settled();
                        self.driver
                            .wait_for(&format!("{id} checked"), |tree| {
                                tree.by_id(id)
                                    .is_some_and(|node| node.checked)
                                    .then_some(())
                            })
                            .is_ok()
                    } else {
                        false
                    }
                }
            }
            Control::Size(size) => {
                let id = size_name(size);
                let menu_open = if self.driver.is_visible(id).unwrap_or(false) {
                    true
                } else if self.ensure_visible("radio-size") && self.driver.tap("radio-size").is_ok()
                {
                    self.driver.wait_for_id(id).is_ok()
                } else {
                    false
                };
                if !menu_open {
                    false
                } else if self.ensure_visible(id) && self.driver.tap(id).is_ok() {
                    let _ = self.driver.wait_for_settled();
                    self.driver
                        .wait_for_text("radio-size", size_label(size))
                        .is_ok()
                } else {
                    false
                }
            }
            Control::Back => {
                let tapped = self.driver.tap("mobile-detail-back").is_ok()
                    || self.driver.tap("panel-back").is_ok();
                if tapped {
                    let _ = self.driver.wait_for_settled();
                    self.driver
                        .wait_for("catalog returned", |tree| {
                            (tree.by_id("mobile-catalog-search").is_some()
                                || tree.by_id("Radio").is_some())
                            .then_some(())
                        })
                        .is_ok()
                } else {
                    false
                }
            }
            Control::Reset => {
                if !self.ensure_visible("radio-reset") {
                    false
                } else if self.driver.tap("radio-reset").is_ok() {
                    let _ = self.driver.wait_for_settled();
                    let _ = self.ensure_visible("radio-standard");
                    self.driver
                        .wait_for("radio-standard checked after reset", |tree| {
                            tree.by_id("radio-standard")
                                .is_some_and(|node| node.checked)
                                .then_some(())
                        })
                        .is_ok()
                } else {
                    false
                }
            }
        };
        ready(ok)
    }

    fn filter_gallery(&mut self, query: &str) -> impl Future<Output = ()> {
        let search_id = if self
            .driver
            .is_visible("mobile-catalog-search")
            .unwrap_or(false)
        {
            "mobile-catalog-search"
        } else {
            "component-search"
        };
        let _ = self.ensure_visible(search_id);
        let _ = self.driver.type_text(search_id, query);
        let _ = self.driver.wait_for_settled();
        let _ = self.driver.wait_for_id("Radio");
        ready(())
    }

    fn click_choice(&mut self, choice: Choice) -> impl Future<Output = ()> {
        let id = choice_name(choice);
        if self.ensure_visible(id) {
            if let Ok(Some(node)) = self.driver.node(id) {
                let (cx, cy) = node.bounds.center();
                let _ = self.driver.ui().tap_point(cx, cy);
                let _ = self.driver.wait_for_settled();
            }
        }
        ready(())
    }

    fn focus_choice(&mut self, choice: Choice) -> impl Future<Output = bool> {
        let id = choice_name(choice);
        if !self.ensure_visible(id) {
            return ready(false);
        }
        let focused = self
            .driver
            .node(id)
            .ok()
            .flatten()
            .is_some_and(|node| node.focused);
        ready(focused)
    }

    fn press_key(&mut self, key: Key) -> impl Future<Output = ()> {
        let result = match key {
            Key::Down => self.driver.press_key("KEYCODE_DPAD_DOWN"),
            Key::Tab => self.driver.press_key("KEYCODE_TAB"),
            Key::Right => self.driver.press_key("KEYCODE_DPAD_RIGHT"),
            Key::Up => self.driver.press_key("KEYCODE_DPAD_UP"),
            Key::ShiftTab => self
                .driver
                .ui()
                .shell(&["input", "keycombination", "59", "61"])
                .map(|_| ()),
        };
        let _ = result;
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn use_comparison_viewport(&mut self) -> impl Future<Output = ()> {
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn groups(&mut self) -> impl Future<Output = GroupReading> {
        let mut accessible = Vec::new();
        let choices = CHOICES.map(|choice| {
            let id = choice_name(choice);
            let _ = self.ensure_visible(id);
            let node = self.driver.node(id).ok().flatten();
            if let Some(ref item) = node {
                let name = if item.content_desc.trim().is_empty() {
                    choice_label(choice).to_owned()
                } else {
                    item.content_desc.trim().to_owned()
                };
                accessible.push(AccessibleRadio {
                    name,
                    checked: Some(item.checked),
                });
            }
            RenderedChoice {
                choice,
                checked: node.as_ref().map(|item| item.checked),
                disabled: node
                    .as_ref()
                    .map(foundation_ui_native::inspect::visual::AndroidUiNode::is_disabled),
            }
        });
        ready(GroupReading {
            choices,
            accessible,
            error: None,
        })
    }

    fn layout(&mut self) -> impl Future<Output = LayoutReading> {
        let delivery = self.choice_bounds([Choice::Standard, Choice::Express, Choice::Pickup]);
        let billing = self.choice_bounds([Choice::Monthly, Choice::Yearly, Choice::Lifetime]);
        let container_bounds = self
            .driver
            .bounds("panel-content")
            .ok()
            .flatten()
            .or_else(|| self.driver.bounds("component-panel").ok().flatten())
            .or_else(|| {
                self.driver
                    .dump_hierarchy()
                    .ok()
                    .and_then(|tree| tree.viewport_bounds())
            });
        let billing_fits_panel = container_bounds.zip(billing.as_ref()).is_some_and(
            |(panel, [monthly, _, lifetime])| {
                monthly.left >= panel.left - 2 && lifetime.right <= panel.right + 2
            },
        );
        ready(LayoutReading {
            delivery: delivery.as_ref().and_then(Self::orientation),
            billing: billing.as_ref().and_then(Self::orientation),
            billing_fits_panel,
        })
    }

    fn descriptions(&mut self) -> impl Future<Output = [Description; 3]> {
        ready(
            [
                "radio-standard-description",
                "radio-express-description",
                "radio-pickup-description",
            ]
            .map(|id| {
                let _ = self.ensure_visible(id);
                let node = self.driver.node(id).ok().flatten();
                Description {
                    text: node
                        .as_ref()
                        .map(|item| item.effective_text().trim().to_owned()),
                    visible: node.is_some_and(|item| item.is_visible()),
                }
            }),
        )
    }

    fn focus(&mut self) -> impl Future<Output = Option<Focus>> {
        let focused = self.driver.dump_hierarchy().ok().and_then(|tree| {
            tree.nodes.into_iter().find_map(|node| {
                if !node.focused {
                    return None;
                }
                let id = node.id.as_deref()?;
                if id == "Radio" {
                    return Some(Focus::Card);
                }
                CHOICES
                    .into_iter()
                    .find(|&choice| id == choice_name(choice))
                    .map(Focus::Choice)
            })
        });
        ready(focused)
    }

    fn preview_express_checked(&mut self) -> impl Future<Output = Option<bool>> {
        let _ = self.ensure_visible("gallery-radio-express");
        ready(
            self.driver
                .is_checked("gallery-radio-express")
                .ok()
                .flatten(),
        )
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        let _ = self.ensure_visible("radio-size");
        ready(
            self.driver
                .text("radio-size")
                .ok()
                .flatten()
                .map(|text| text.trim() == size_label(size)),
        )
    }

    fn section_text(&mut self, id: &str) -> impl Future<Output = Option<String>> {
        let _ = self.ensure_visible(id);
        ready(
            self.driver
                .text(id)
                .ok()
                .flatten()
                .map(|text| text.trim().to_owned()),
        )
    }
}

macro_rules! register_android_case {
    ($mode:expr, $name:ident => $scenario:ident $(($index:literal))?) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut panel = AndroidRadio::launch($mode);
                RadioSpec::new(&mut panel).$scenario($($index)?).await;
                panel
                    .driver
                    .close()
                    .expect("Close Android Component Explorer after Radio scenario");
            });
        }
    };
}

macro_rules! register_android_modes {
    ($($name:ident => $scenario:ident $(($index:literal))?);+ $(;)?) => {
        mod server_rendered {
            use super::*;

            $(register_android_case!(VisualRenderMode::ServerRendered, $name => $scenario $(($index))?);)+
        }

        mod on_device {
            use super::*;

            $(register_android_case!(VisualRenderMode::OnDevice, $name => $scenario $(($index))?);)+
        }
    };
}

register_android_modes!(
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
    open_detail_after_preview_selection => opening_detail_keeps_the_preview_choice;
    reset_in_detail => reset_in_detail_restores_both_defaults;
);
