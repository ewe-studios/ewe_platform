use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::super::super::protocol::{
    AccessibleCheckbox, CheckState, Checkbox, CheckboxPanel, OptionPlacement, Size, Target,
    WindowDimensions,
};
use crate::simulated_checkbox::{click, click_at, prepare_pointer};

pub(crate) struct SimulatedCheckbox<const SERVER: bool>(DesktopCheckbox);

pub(crate) struct DesktopCheckbox(HeadlessDesktop);

impl<const SERVER: bool> SimulatedCheckbox<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopCheckbox(crate::explorer(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopCheckbox {
        &mut self.0
    }
}

fn name(target: Target) -> &'static str {
    match target {
        Target::Checkbox(checkbox) => match checkbox {
            Checkbox::Updates => "checkbox-updates",
            Checkbox::Remember => "checkbox-remember",
            Checkbox::Unlabelled => "checkbox-unlabelled",
            Checkbox::Automatic => "checkbox-automatic",
            Checkbox::Notify => "checkbox-notify",
            Checkbox::Terms => "checkbox-terms",
            Checkbox::All => "checkbox-all",
            Checkbox::Notes => "checkbox-notes",
            Checkbox::Project => "checkbox-project",
            Checkbox::Readme => "checkbox-readme",
            Checkbox::Cargo => "checkbox-cargo",
            Checkbox::Main => "checkbox-main",
            Checkbox::DisabledOn => "checkbox-disabled-on",
            Checkbox::DisabledOff => "checkbox-disabled-off",
            Checkbox::Locked => "checkbox-locked",
            Checkbox::PreviewNotes => "gallery-checkbox-notes",
            Checkbox::PreviewPhotos => "gallery-checkbox-photos",
        },
        Target::Size(size) => match size {
            Size::ExtraSmall => "checkbox-size-xsmall",
            Size::Small => "checkbox-size-small",
            Size::Medium => "checkbox-size-medium",
            Size::Large => "checkbox-size-large",
        },
        Target::Components => "catalog-components",
        Target::Detail => "Checkbox",
        Target::Back => "panel-back",
        Target::Reset => "checkbox-reset",
        Target::TermsLink => "checkbox-terms-link",
    }
}

impl DesktopCheckbox {
    fn accessibility_tree(&self) -> serde_json::Value {
        serde_json::from_str(
            &self
                .0
                .current_accessibility_tree()
                .expect("Read the accessibility tree"),
        )
        .expect("Decode the accessibility tree")
    }
}

fn nodes_with_role<'a>(
    tree: &'a serde_json::Value,
    role: &'static str,
) -> impl Iterator<Item = &'a serde_json::Value> {
    tree["nodes"]
        .as_object()
        .expect("Read accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(move |aria| aria["role"] == role)
}

impl CheckboxPanel for DesktopCheckbox {
    async fn filter_catalog(&mut self, search: &str) {
        crate::type_into(&mut self.0, "component-search", search);
    }

    async fn title(&mut self) -> Option<String> {
        self.0.named_text("panel-title")
    }

    async fn click(&mut self, target: Target) {
        click(&mut self.0, name(target));
    }

    async fn resize_window(&mut self, dimensions: WindowDimensions) {
        self.0.resize(size(
            px(f32::from(dimensions.width)),
            px(f32::from(dimensions.height)),
        ));
    }

    async fn click_option_in_window(&mut self, checkbox: Checkbox) -> Option<OptionPlacement> {
        let target = prepare_pointer(&mut self.0, name(Target::Checkbox(checkbox)))?;
        let panel = self.0.named_bounds("panel-content")?;
        let visible = target.fits_vertically()
            && target.bounds.left() >= panel.left()
            && target.bounds.right() <= panel.right()
            && target.bounds.left() >= target.viewport.left()
            && target.bounds.right() <= target.viewport.right();
        let reachable =
            target.viewport.contains(&target.position) && target.bounds.contains(&target.position);
        if reachable {
            click_at(&mut self.0, target.position);
        }
        Some(OptionPlacement { visible, reachable })
    }

    async fn enter(&mut self, target: Target) -> bool {
        let accepted = self.0.enter_named(name(target));
        self.0.redraw();
        accepted
    }

    async fn focus(&mut self, target: Target) -> bool {
        self.0.focus_named(name(target))
    }

    async fn press_space(&mut self) {
        self.0.press_key("space");
        self.0.redraw();
    }

    async fn checked(&mut self, checkbox: Checkbox) -> Option<bool> {
        self.0.checked_flag(name(Target::Checkbox(checkbox)))
    }

    async fn label(&mut self, checkbox: Checkbox) -> Option<String> {
        self.0.named_text(name(Target::Checkbox(checkbox)))
    }

    async fn disabled(&mut self, checkbox: Checkbox) -> Option<bool> {
        self.0
            .checkbox_accessibility_disabled(name(Target::Checkbox(checkbox)))
    }

    async fn accessible_checkboxes(&mut self) -> Vec<AccessibleCheckbox> {
        nodes_with_role(&self.accessibility_tree(), "CheckBox")
            .filter_map(|aria| {
                let name = aria["label"].as_str()?.to_owned();
                let state = match aria["toggled"].as_str() {
                    _ if cfg!(target_os = "macos")
                        && aria["numeric_value"].as_f64() == Some(2.0) =>
                    {
                        Some(CheckState::Mixed)
                    }
                    Some("True") => Some(CheckState::Checked),
                    Some("False") => Some(CheckState::Clear),
                    Some("Mixed") if !cfg!(target_os = "macos") => Some(CheckState::Mixed),
                    _ => None,
                };
                Some(AccessibleCheckbox { name, state })
            })
            .collect()
    }

    async fn accessible_links(&mut self) -> Vec<String> {
        nodes_with_role(&self.accessibility_tree(), "Link")
            .filter_map(|aria| aria["label"].as_str().map(str::to_owned))
            .collect()
    }

    async fn count(&mut self) -> Option<String> {
        self.0.named_text("checkbox-activation-count")
    }

    async fn selected(&mut self, size: Size) -> Option<bool> {
        self.0.selected_flag(name(Target::Size(size)))
    }

    async fn automatic_help(&mut self) -> Option<String> {
        self.0.named_text("checkbox-automatic-help")
    }

    async fn terms_copy(&mut self) -> [Option<String>; 3] {
        [
            "checkbox-terms-before",
            "checkbox-terms-link",
            "checkbox-terms-after",
        ]
        .map(|part| self.0.named_text(part))
    }

    async fn take_link_requests(&mut self) -> Vec<String> {
        self.0.take_link_requests()
    }
}
