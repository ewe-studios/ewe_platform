//! Render the `Dashboard` and `Drag Handle` `GridLayout` Kit parity examples.

use std::num::NonZeroUsize;

use super::{button, gesture_action, ActionError, ErrorTrace, Html};
use crate::{
    components::{
        navigation::{grid_tile_handle_class, GridBoard, GridCompact, GridItem},
        Switch, SwitchColor, SwitchSize,
    },
    shared::ui_base::SwitchState,
};

struct CardCopy {
    id: &'static str,
    title: &'static str,
    value: &'static str,
    detail: &'static str,
}

const DASHBOARD_COPY: &[CardCopy] = &[
    CardCopy {
        id: "revenue",
        title: "Revenue",
        value: "$48,210",
        detail: "Up 12% from last week",
    },
    CardCopy {
        id: "orders",
        title: "Orders",
        value: "1,284",
        detail: "312 awaiting shipment",
    },
    CardCopy {
        id: "visitors",
        title: "Visitors",
        value: "23,906",
        detail: "Peak at 14:00",
    },
    CardCopy {
        id: "conversion",
        title: "Conversion",
        value: "5.4%",
        detail: "Target 6%",
    },
    CardCopy {
        id: "refunds",
        title: "Refunds",
        value: "18",
        detail: "Two need review",
    },
    CardCopy {
        id: "inventory",
        title: "Inventory",
        value: "92%",
        detail: "Three products low",
    },
    CardCopy {
        id: "notes",
        title: "Notes",
        value: "Pinned",
        detail: "Locked in place: other tiles flow around it",
    },
];

const HANDLE_COPY: &[CardCopy] = &[
    CardCopy {
        id: "revenue",
        title: "Revenue",
        value: "$48,210",
        detail: "Up 12% from last week",
    },
    CardCopy {
        id: "orders",
        title: "Orders",
        value: "1,284",
        detail: "312 awaiting shipment",
    },
    CardCopy {
        id: "visitors",
        title: "Visitors",
        value: "23,906",
        detail: "Peak at 14:00",
    },
    CardCopy {
        id: "conversion",
        title: "Conversion",
        value: "5.4%",
        detail: "Target 6%",
    },
];

#[derive(Debug)]
pub(in crate::stories::explorer::panels) struct Gallery {
    dashboard: GridBoard,
    handles: GridBoard,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            dashboard: default_dashboard(),
            handles: default_handles(),
        }
    }
}

fn default_dashboard() -> GridBoard {
    GridBoard::new(
        "grid-dash-canvas",
        NonZeroUsize::new(12).expect("non-zero columns"),
        vec![
            GridItem::new("revenue", 0, 0, 6, 4).with_min_size(3, 2),
            GridItem::new("orders", 6, 0, 3, 2),
            GridItem::new("visitors", 9, 0, 3, 2),
            GridItem::new("conversion", 6, 2, 6, 2).with_max_size(8, 4),
            GridItem::new("refunds", 0, 4, 4, 3),
            GridItem::new("inventory", 4, 4, 4, 3),
            GridItem::new("notes", 8, 4, 4, 3).with_pinned(true),
        ],
    )
}

fn default_handles() -> GridBoard {
    GridBoard::new(
        "grid-handle-canvas",
        NonZeroUsize::new(6).expect("non-zero columns"),
        vec![
            GridItem::new("revenue", 0, 0, 3, 3).with_drag_handle_only(true),
            GridItem::new("orders", 3, 0, 3, 3).with_drag_handle_only(true),
            GridItem::new("visitors", 0, 3, 2, 2).with_drag_handle_only(true),
            GridItem::new("conversion", 2, 3, 4, 2).with_drag_handle_only(true),
        ],
    )
}

impl Gallery {
    pub(in crate::stories::explorer::panels) fn change(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "mode-vertical" => self.dashboard.set_compact(GridCompact::Vertical),
            "mode-horizontal" => self.dashboard.set_compact(GridCompact::Horizontal),
            "mode-free" => self.dashboard.set_compact(GridCompact::Free),
            "reset-layout" => self.dashboard.reset(),
            "reset" => *self = Self::default(),
            _ => return Err(super::input_error("Choose a GridLayout control")),
        }
        Ok(())
    }

    pub(in crate::stories::explorer::panels) fn set_switch(
        &mut self,
        source: &str,
        checked: bool,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match source {
            "grid-dash-prevent-collision" => self.dashboard.set_prevent_collision(checked),
            "grid-dash-one-column" => self.dashboard.set_one_column(checked),
            "grid-dash-editable" => self.dashboard.set_editable(checked),
            _ => return Err(super::input_error("Choose a GridLayout switch")),
        }
        Ok(())
    }

    pub(in crate::stories::explorer::panels) fn apply_canvas(
        &mut self,
        source: &str,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match source {
            "grid-dash-canvas" => {
                let _ = self.dashboard.apply_command(command);
                Ok(())
            }
            "grid-handle-canvas" => {
                let _ = self.handles.apply_command(command);
                Ok(())
            }
            _ => Err(super::input_error("Choose a GridLayout canvas")),
        }
    }

    pub(in crate::stories::explorer::panels) fn owned_controls() -> &'static [&'static str] {
        &[
            "grid-dash-prevent-collision",
            "grid-dash-one-column",
            "grid-dash-editable",
            "grid-dash-canvas",
            "grid-handle-canvas",
        ]
    }

    pub(in crate::stories::explorer::panels) fn render<const SERVER: bool>(
        &self,
        detail: bool,
        mobile: bool,
    ) -> Html {
        let action = gesture_action::<SERVER>();
        if !detail {
            let canvas = self.handles.render_for_mobile(
                mobile,
                &action,
                SERVER,
                "grid-preview-tile-",
                |item, _, _| {
                    let copy = HANDLE_COPY
                        .iter()
                        .find(|c| c.id == item.id.as_ref())
                        .expect("card copy");
                    render_handle_card("grid-preview-tile-", copy)
                },
            );
            return foundation_ui_runtime::html! {
                <Stack id="grid-layout-preview" class="kit-grid-frame">{canvas}</Stack>
            };
        }

        let controls = self.render_controls::<SERVER>(mobile);
        let dash_canvas = self.dashboard.render_for_mobile(
            mobile,
            &action,
            SERVER,
            "grid-dash-tile-",
            |item, _, _| {
                let copy = DASHBOARD_COPY
                    .iter()
                    .find(|c| c.id == item.id.as_ref())
                    .expect("dashboard copy");
                render_dashboard_card("grid-dash-tile-", copy)
            },
        );
        let report = self.dashboard.layout_report();
        let dashboard = foundation_ui_runtime::html! {
            <Stack class="kit-grid-section" spacing="7">
                <Stack spacing="2">
                    <Text id="grid-dash-heading" class="kit-grid-section-title">Dashboard</Text>
                    <Text id="grid-dash-description" class="kit-grid-section-desc">{"Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it."}</Text>
                </Stack>
                <Stack id="grid-dash-frame" class="kit-grid-frame" spacing="12">
                    {controls}
                    {dash_canvas}
                    <Text id="grid-dash-report" class="kit-grid-report">{report}</Text>
                </Stack>
            </Stack>
        };

        let handle_canvas = self.handles.render_for_mobile(
            mobile,
            &action,
            SERVER,
            "grid-handle-tile-",
            |item, _, _| {
                let copy = HANDLE_COPY
                    .iter()
                    .find(|c| c.id == item.id.as_ref())
                    .expect("handle copy");
                render_handle_card("grid-handle-tile-", copy)
            },
        );
        let drag_handle = foundation_ui_runtime::html! {
            <Stack class="kit-grid-section" spacing="7">
                <Stack spacing="2">
                    <Text id="grid-handle-heading" class="kit-grid-section-title">Drag Handle</Text>
                    <Text id="grid-handle-description" class="kit-grid-section-desc">{"Tiles move only by their header, leaving the body free for its own pointer interaction."}</Text>
                </Stack>
                <Stack id="grid-handle-frame" class="kit-grid-frame">
                    {handle_canvas}
                </Stack>
            </Stack>
        };

        foundation_ui_runtime::html! {
            <Stack id="grid-layout-demo" class="kit-grid-page" spacing="48">
                {dashboard}
                {drag_handle}
            </Stack>
        }
    }

    fn render_controls<const SERVER: bool>(&self, mobile: bool) -> Html {
        let mode = self.dashboard.compact_mode();
        let vertical = button::<SERVER>("GridLayout", "mode-vertical", "Vertical")
            .with_selected(mode == GridCompact::Vertical)
            .with_utility_classes(if mode == GridCompact::Vertical {
                "kit-grid-seg joined-left selected-face kit-grid-seg-active"
            } else {
                "kit-grid-seg joined-left selected-face"
            })
            .render(true);
        let horizontal = button::<SERVER>("GridLayout", "mode-horizontal", "Horizontal")
            .with_selected(mode == GridCompact::Horizontal)
            .with_utility_classes(if mode == GridCompact::Horizontal {
                "kit-grid-seg joined-center selected-face kit-grid-seg-active"
            } else {
                "kit-grid-seg joined-center selected-face"
            })
            .render(true);
        let free = button::<SERVER>("GridLayout", "mode-free", "Free")
            .with_selected(mode == GridCompact::Free)
            .with_utility_classes(if mode == GridCompact::Free {
                "kit-grid-seg joined-right selected-face kit-grid-seg-active"
            } else {
                "kit-grid-seg joined-right selected-face"
            })
            .render(true);
        let segmented = foundation_ui_runtime::html! {
            <Stack id="grid-dash-mode" class="kit-grid-seg-group" axis="horizontal" spacing="0">
                {vertical}{horizontal}{free}
            </Stack>
        };
        let prevent = switch::<SERVER>(
            "grid-dash-prevent-collision",
            "Prevent collision",
            self.dashboard.prevents_collision(),
        );
        let one_col = switch::<SERVER>(
            "grid-dash-one-column",
            "One column",
            self.dashboard.is_one_column_for_mobile(mobile),
        );
        let editable = switch::<SERVER>(
            "grid-dash-editable",
            "Editable",
            self.dashboard.is_editable(),
        );
        let reset = button::<SERVER>("GridLayout", "reset-layout", "Reset layout")
            .with_utility_classes("kit-grid-reset-btn")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack id="grid-dash-controls" class="kit-grid-controls" axis="horizontal" spacing="16">
                {segmented}{prevent}{one_col}{editable}{reset}
            </Stack>
        }
    }
}

fn render_dashboard_card(prefix: &str, copy: &CardCopy) -> Html {
    let title_id = format!("{prefix}{}-title", copy.id);
    let value_id = format!("{prefix}{}-value", copy.id);
    let detail_id = format!("{prefix}{}-detail", copy.id);
    foundation_ui_runtime::html! {
        <Stack class="kit-grid-card" spacing="16">
            <Text id={title_id} class="kit-grid-card-title">{copy.title}</Text>
            <Stack spacing="8">
                <Text id={value_id} class="kit-grid-card-value">{copy.value}</Text>
                <Text id={detail_id} class="kit-grid-card-detail">{copy.detail}</Text>
            </Stack>
        </Stack>
    }
}

fn render_handle_card(prefix: &str, copy: &CardCopy) -> Html {
    let header_id = format!("{prefix}{}-header", copy.id);
    let body_id = format!("{prefix}{}-body", copy.id);
    let title_id = format!("{prefix}{}-title", copy.id);
    let value_id = format!("{prefix}{}-value", copy.id);
    let detail_id = format!("{prefix}{}-detail", copy.id);
    let header_class = format!("{} kit-grid-handle-header", grid_tile_handle_class());
    foundation_ui_runtime::html! {
        <Stack class="kit-grid-handle-card" spacing="0">
            <Stack id={header_id} class={header_class}>
                <Text id={title_id} class="kit-grid-card-title">{copy.title}</Text>
            </Stack>
            <Stack id={body_id} class="kit-grid-handle-body" spacing="4">
                <Text id={value_id} class="kit-grid-card-value">{copy.value}</Text>
                <Text id={detail_id} class="kit-grid-card-detail">{copy.detail}</Text>
            </Stack>
        </Stack>
    }
}

fn switch<const SERVER: bool>(name: &'static str, label: &'static str, checked: bool) -> Html {
    let control = Switch::new(name, label, gesture_action::<SERVER>())
        .with_size(SwitchSize::Medium)
        .with_color(SwitchColor::Neutral)
        .without_label();
    let control = if SERVER {
        control.with_action_state()
    } else {
        control
    };
    let toggle = super::sample_actions::with_class(
        control.render(SwitchState {
            checked,
            enabled: true,
        }),
        "kit-grid-switch",
    );
    foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="8">
            {toggle}
            <Text class="kit-grid-switch-label">{label}</Text>
        </Stack>
    }
}
