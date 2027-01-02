//! Render the four `Resizable` Kit parity examples with independent bounds and flex controls.

use super::{button, gesture_action, ActionError, ErrorTrace, Html};
use crate::components::navigation::{
    ResizableAxis, ResizableDividerSpec, ResizableGroup, ResizablePanel,
};

#[derive(Debug)]
pub(in crate::stories::explorer::panels) struct Gallery {
    nested_left: u32,
    nested_right: u32,
    nested_top: u32,
    nested_bottom: u32,
    growing_left: u32,
    flex_left: u32,
    flex_right: u32,
    flex_left_visible: bool,
    flex_none: bool,
    prog_left: u32,
    prog_right: u32,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            nested_left: 150,
            nested_right: 299,
            nested_top: 259,
            nested_bottom: 79,
            growing_left: 200,
            flex_left: 200,
            flex_right: 280,
            flex_left_visible: true,
            flex_none: true,
            prog_left: 200,
            prog_right: 200,
        }
    }
}

impl Gallery {
    pub(in crate::stories::explorer::panels) fn change(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "flex-toggle-left" => {
                let next_visible = !self.flex_left_visible;
                if !self.flex_none {
                    let delta = self.flex_left / 2;
                    if next_visible {
                        self.flex_right = self.flex_right.saturating_sub(delta).clamp(200, 400);
                    } else {
                        self.flex_right = (self.flex_right + delta).clamp(200, 400);
                    }
                }
                self.flex_left_visible = next_visible;
                Ok(())
            }
            "flex-toggle-mode" => {
                self.flex_none = !self.flex_none;
                Ok(())
            }
            "prog-compact-left" => {
                self.prog_left = 100_u32.clamp(100, 400);
                Ok(())
            }
            "prog-reset-left" => {
                self.prog_left = 200;
                Ok(())
            }
            "prog-compact-right" => {
                // Button requests 80px; Kit ResizablePanel default minimum is 100px.
                self.prog_right = 80_u32.clamp(100, 400);
                Ok(())
            }
            "prog-reset-right" => {
                self.prog_right = 200;
                Ok(())
            }
            "reset" => {
                *self = Self::default();
                Ok(())
            }
            _ => Err(super::input_error("Choose a Resizable command")),
        }
    }

    pub(in crate::stories::explorer::panels) fn resize_divider(
        &mut self,
        source: &str,
        width: u32,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match source {
            "resizable-nested-left-divider" => self.nested_left = width.clamp(120, 300),
            "resizable-nested-right-divider" => self.nested_right = width.clamp(100, 600),
            "resizable-nested-top-divider" => self.nested_top = width.clamp(100, 440),
            "resizable-nested-bottom-divider" => self.nested_bottom = width.clamp(80, 480),
            "resizable-growing-divider" => self.growing_left = width.clamp(200, 400),
            "resizable-flex-left-divider" => self.flex_left = width.clamp(150, 400),
            "resizable-flex-right-divider" => self.flex_right = width.clamp(200, 400),
            "resizable-prog-left-divider" => self.prog_left = width.clamp(100, 400),
            "resizable-prog-right-divider" => self.prog_right = width.clamp(100, 400),
            _ => return Err(super::input_error("Choose a Resizable divider")),
        }
        Ok(())
    }

    pub(in crate::stories::explorer::panels) fn owned_dividers() -> &'static [&'static str] {
        &[
            "resizable-nested-left-divider",
            "resizable-nested-right-divider",
            "resizable-nested-top-divider",
            "resizable-nested-bottom-divider",
            "resizable-growing-divider",
            "resizable-flex-left-divider",
            "resizable-flex-right-divider",
            "resizable-prog-left-divider",
            "resizable-prog-right-divider",
        ]
    }

    pub(in crate::stories::explorer::panels) fn render<const SERVER: bool>(
        &self,
        detail: bool,
        mobile: bool,
    ) -> Html {
        if !detail {
            return self.render_growing::<SERVER>(true, mobile);
        }
        let nested = section(
            "nested",
            "Nested Panels",
            "Combines horizontal and vertical splits with constrained panel sizes.",
            None,
            self.render_nested::<SERVER>(mobile),
        );
        let growing = section(
            "growing",
            "Growing Panel",
            "A flexible panel absorbs the space left by a constrained neighbor.",
            None,
            self.render_growing::<SERVER>(false, mobile),
        );
        let flex = section(
            "flex",
            "Flex Behavior",
            "Compare fixed and growing panels while toggling visibility.",
            Some(self.render_flex_toolbar::<SERVER>()),
            self.render_flex::<SERVER>(mobile),
        );
        let prog = section(
            "programmatic",
            "Programmatic Resize",
            "Panel sizes can be changed by actions as well as dragging.",
            Some(Self::render_prog_toolbar::<SERVER>()),
            self.render_prog::<SERVER>(mobile),
        );
        foundation_ui_runtime::html! {
            <Stack id="resizable-demo" class="kit-res-page" spacing="24">
                {nested}{growing}{flex}{prog}
            </Stack>
        }
    }

    fn render_nested<const SERVER: bool>(&self, mobile: bool) -> Html {
        let action = gesture_action::<SERVER>();
        let top_row = self.render_nested_top_row::<SERVER>(&action, mobile);
        let group = ResizableGroup::new("resizable-nested-group", ResizableAxis::Vertical)
            .with_mobile(mobile)
            .with_classes("resizable kit-res-inner-frame kit-res-h-600")
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded("resizable-nested-top", 100, 440, self.nested_top),
                        top_row,
                    ),
                    (
                        ResizablePanel::grow("resizable-nested-center-mid")
                            .with_classes("kit-res-grow"),
                        pane_label("resizable-nested-center-mid-label", "Center"),
                    ),
                    (
                        ResizablePanel::bounded(
                            "resizable-nested-bottom",
                            79,
                            480,
                            self.nested_bottom,
                        ),
                        pane_label("resizable-nested-bottom-label", "Bottom (80px .. 150px)"),
                    ),
                ],
                vec![
                    divider(
                        "resizable-nested-top-divider",
                        "Resize nested top row",
                        "resizable-nested-top",
                        &action,
                        SERVER,
                        100,
                        440,
                        self.nested_top,
                        false,
                    ),
                    divider(
                        "resizable-nested-bottom-divider",
                        "Resize nested bottom",
                        "resizable-nested-bottom",
                        &action,
                        SERVER,
                        80,
                        480,
                        self.nested_bottom,
                        true,
                    ),
                ],
            );
        foundation_ui_runtime::html! { <Stack id="resizable-nested-box" class="kit-res-card">{group}</Stack> }
    }

    fn render_nested_top_row<const SERVER: bool>(&self, action: &str, mobile: bool) -> Html {
        ResizableGroup::new("resizable-nested-top-group", ResizableAxis::Horizontal)
            .with_mobile(mobile)
            .with_classes("resizable kit-res-group-fill")
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded(
                            "resizable-nested-left",
                            120,
                            300,
                            self.nested_left,
                        ),
                        pane_label("resizable-nested-left-label", "Left (120px .. 300px)"),
                    ),
                    (
                        ResizablePanel::grow("resizable-nested-center-top")
                            .with_classes("kit-res-grow"),
                        pane_label("resizable-nested-center-top-label", "Center"),
                    ),
                    (
                        ResizablePanel::bounded(
                            "resizable-nested-right",
                            100,
                            600,
                            self.nested_right,
                        ),
                        pane_label("resizable-nested-right-label", "Right"),
                    ),
                ],
                vec![
                    divider(
                        "resizable-nested-left-divider",
                        "Resize nested left",
                        "resizable-nested-left",
                        action,
                        SERVER,
                        120,
                        300,
                        self.nested_left,
                        false,
                    ),
                    divider(
                        "resizable-nested-right-divider",
                        "Resize nested right",
                        "resizable-nested-right",
                        action,
                        SERVER,
                        100,
                        600,
                        self.nested_right,
                        true,
                    ),
                ],
            )
    }

    fn render_growing<const SERVER: bool>(&self, preview: bool, mobile: bool) -> Html {
        let action = gesture_action::<SERVER>();
        let class = if preview {
            "resizable kit-res-inner-frame kit-res-h-140"
        } else {
            "resizable kit-res-inner-frame kit-res-h-400"
        };
        let group = ResizableGroup::new("resizable-growing-group", ResizableAxis::Horizontal)
            .with_mobile(mobile)
            .with_classes(class)
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded(
                            "resizable-growing-left",
                            200,
                            400,
                            self.growing_left,
                        ),
                        pane_label("resizable-growing-left-label", "Left 2"),
                    ),
                    (
                        ResizablePanel::grow("resizable-growing-right")
                            .with_classes("kit-res-grow"),
                        pane_label("resizable-growing-right-label", "Right (Grow)"),
                    ),
                ],
                vec![divider(
                    "resizable-growing-divider",
                    "Resize Left 2",
                    "resizable-growing-left",
                    &action,
                    SERVER,
                    200,
                    400,
                    self.growing_left,
                    false,
                )],
            );
        foundation_ui_runtime::html! { <Stack id="resizable-growing-box" class="kit-res-card">{group}</Stack> }
    }

    fn render_flex_toolbar<const SERVER: bool>(&self) -> Html {
        let left_text = if self.flex_left_visible {
            "Hide Left"
        } else {
            "Show Left"
        };
        let mode_text = if self.flex_none {
            "Use flex_none: ON"
        } else {
            "Use flex_none: OFF"
        };
        let toggle_left = button::<SERVER>("Resizable", "flex-toggle-left", left_text)
            .with_utility_classes("kit-res-tool-btn kit-res-tool-start")
            .render(true);
        let toggle_mode = button::<SERVER>("Resizable", "flex-toggle-mode", mode_text)
            .with_utility_classes("kit-res-tool-btn kit-res-tool-end")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack id="resizable-flex-toolbar" class="kit-res-toolbar" axis="horizontal" spacing="0">
                {toggle_left}{toggle_mode}
            </Stack>
        }
    }

    fn render_flex<const SERVER: bool>(&self, mobile: bool) -> Html {
        let action = gesture_action::<SERVER>();
        let mut dividers = Vec::new();
        if self.flex_left_visible {
            dividers.push(divider(
                "resizable-flex-left-divider",
                "Resize flex left",
                "resizable-flex-left",
                &action,
                SERVER,
                150,
                400,
                self.flex_left,
                false,
            ));
        }
        dividers.push(divider(
            "resizable-flex-right-divider",
            "Resize flex right",
            "resizable-flex-right",
            &action,
            SERVER,
            200,
            400,
            self.flex_right,
            true,
        ));
        let group = ResizableGroup::new("resizable-flex-group", ResizableAxis::Horizontal)
            .with_mobile(mobile)
            .with_classes("resizable kit-res-inner-frame kit-res-h-200")
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded("resizable-flex-left", 150, 400, self.flex_left)
                            .with_fixed(self.flex_none)
                            .with_visible(self.flex_left_visible),
                        pane_label("resizable-flex-left-label", "Left"),
                    ),
                    (
                        ResizablePanel::grow("resizable-flex-center").with_classes("kit-res-grow"),
                        pane_label("resizable-flex-center-label", "Center"),
                    ),
                    (
                        ResizablePanel::bounded("resizable-flex-right", 200, 400, self.flex_right)
                            .with_fixed(self.flex_none),
                        pane_label("resizable-flex-right-label", "Right"),
                    ),
                ],
                dividers,
            );
        foundation_ui_runtime::html! { <Stack id="resizable-flex-box" class="kit-res-card">{group}</Stack> }
    }

    fn render_prog_toolbar<const SERVER: bool>() -> Html {
        let b1 = button::<SERVER>("Resizable", "prog-compact-left", "Compact left → 100")
            .with_utility_classes("kit-res-tool-btn kit-res-tool-start")
            .render(true);
        let b2 = button::<SERVER>("Resizable", "prog-reset-left", "Reset left → 200")
            .with_utility_classes("kit-res-tool-btn kit-res-tool-mid")
            .render(true);
        let b3 = button::<SERVER>("Resizable", "prog-compact-right", "Compact right → 80")
            .with_utility_classes("kit-res-tool-btn kit-res-tool-mid")
            .render(true);
        let b4 = button::<SERVER>("Resizable", "prog-reset-right", "Reset right → 200")
            .with_utility_classes("kit-res-tool-btn kit-res-tool-end")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack id="resizable-programmatic-toolbar" class="kit-res-toolbar" axis="horizontal" spacing="0">
                {b1}{b2}{b3}{b4}
            </Stack>
        }
    }

    fn render_prog<const SERVER: bool>(&self, mobile: bool) -> Html {
        let action = gesture_action::<SERVER>();
        let group = ResizableGroup::new("resizable-programmatic-group", ResizableAxis::Horizontal)
            .with_mobile(mobile)
            .with_classes("resizable kit-res-inner-frame kit-res-h-200")
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded(
                            "resizable-programmatic-left",
                            100,
                            400,
                            self.prog_left,
                        ),
                        pane_label("resizable-programmatic-left-label", "Left"),
                    ),
                    (
                        ResizablePanel::grow("resizable-programmatic-center")
                            .with_classes("kit-res-grow"),
                        pane_label("resizable-programmatic-center-label", "Center (grow)"),
                    ),
                    (
                        ResizablePanel::bounded(
                            "resizable-programmatic-right",
                            100,
                            400,
                            self.prog_right,
                        ),
                        pane_label("resizable-programmatic-right-label", "Right"),
                    ),
                ],
                vec![
                    divider(
                        "resizable-prog-left-divider",
                        "Resize programmatic left",
                        "resizable-programmatic-left",
                        &action,
                        SERVER,
                        100,
                        400,
                        self.prog_left,
                        false,
                    ),
                    divider(
                        "resizable-prog-right-divider",
                        "Resize programmatic right",
                        "resizable-programmatic-right",
                        &action,
                        SERVER,
                        100,
                        400,
                        self.prog_right,
                        true,
                    ),
                ],
            );
        foundation_ui_runtime::html! { <Stack id="resizable-programmatic-box" class="kit-res-card">{group}</Stack> }
    }
}

#[allow(clippy::too_many_arguments)]
fn divider(
    id: &'static str,
    label: &'static str,
    target_pane: &'static str,
    action: &str,
    attach_state: bool,
    min: u32,
    max: u32,
    value: u32,
    reverse: bool,
) -> ResizableDividerSpec {
    ResizableDividerSpec {
        id: id.into(),
        label: label.into(),
        target_pane: target_pane.into(),
        action: action.to_owned().into(),
        attach_state,
        min,
        max,
        value,
        reverse,
    }
}

fn pane_label(id: &'static str, text: &'static str) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="kit-res-pane-pad">
            <Text id={id} class="kit-res-pane-text">{text}</Text>
        </Stack>
    }
}

fn section(
    key: &str,
    title: &str,
    description: &str,
    toolbar: Option<Html>,
    content: Html,
) -> Html {
    let heading_id = format!("resizable-{key}-heading");
    let desc_id = format!("resizable-{key}-description");
    let frame_id = format!("resizable-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading_id} class="kit-combo-heading">{title}</Text>
            <Text id={desc_id} class="kit-combo-description">{description}</Text>
            <Stack id={frame_id} class="kit-res-frame" spacing="8">
                {toolbar}
                {content}
            </Stack>
        </Stack>
    }
}
