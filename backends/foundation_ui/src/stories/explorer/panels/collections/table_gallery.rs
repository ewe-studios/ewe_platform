//! Render the Kit invoice tables using grouped table headings, totals, and row states.

use std::num::NonZeroUsize;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{action::ActionError, view::template_types::Html};

use crate::components::{
    collections::{Table, TableCell, TableHeader, TableRow},
    menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
    visuals::{Tag, TagShape, TagStyle, TagVariant},
};
use crate::components::visuals::TagSize;
use crate::stories::explorer::document::input_error;

use super::{control, sample_actions, Samples, Update};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum TableSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl TableSize {
    const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    const fn command(self) -> &'static str {
        match self {
            Self::XSmall => "size-xsmall",
            Self::Small => "size-small",
            Self::Medium => "size-medium",
            Self::Large => "size-large",
        }
    }

    const fn padding_class(self) -> &'static str {
        match self {
            Self::XSmall => "accordion-tool-open",
            Self::Small => "description-pad-small",
            Self::Medium => "description-pad-medium",
            Self::Large => "accordion-header-Medium",
        }
    }
}

#[derive(Clone, Copy)]
struct Invoice {
    number: &'static str,
    status: &'static str,
    variant: TagVariant,
    outline_class: &'static str,
    method: &'static str,
    amount: &'static str,
    date: &'static str,
}

const INVOICES: [Invoice; 7] = [
    Invoice {
        number: "INV001",
        status: "Paid",
        variant: TagVariant::Success,
        outline_class: "example-outline-success",
        method: "Credit Card",
        amount: "$250.00",
        date: "2024-01-15",
    },
    Invoice {
        number: "INV002",
        status: "Pending",
        variant: TagVariant::Warning,
        outline_class: "example-outline-warning",
        method: "PayPal",
        amount: "$150.00",
        date: "2024-02-01",
    },
    Invoice {
        number: "INV003",
        status: "Unpaid",
        variant: TagVariant::Danger,
        outline_class: "example-outline-danger",
        method: "Bank Transfer",
        amount: "$350.00",
        date: "2024-02-15",
    },
    Invoice {
        number: "INV004",
        status: "Paid",
        variant: TagVariant::Success,
        outline_class: "example-outline-success",
        method: "Credit Card\nMaster Card / Visa",
        amount: "$450.00",
        date: "2024-03-01",
    },
    Invoice {
        number: "INV005",
        status: "Paid",
        variant: TagVariant::Success,
        outline_class: "example-outline-success",
        method: "PayPal",
        amount: "$550.00",
        date: "2024-03-15",
    },
    Invoice {
        number: "INV006",
        status: "Pending",
        variant: TagVariant::Warning,
        outline_class: "example-outline-warning",
        method: "Bank Transfer",
        amount: "$200.00",
        date: "2024-04-01",
    },
    Invoice {
        number: "INV007",
        status: "Unpaid",
        variant: TagVariant::Danger,
        outline_class: "example-outline-danger",
        method: "Credit Card",
        amount: "$300.00",
        date: "2024-04-15",
    },
];

/// State for the desktop Table gallery.
#[derive(Debug, Default)]
pub(super) struct Gallery {
    size: TableSize,
    menu_open: bool,
    workflow_bordered: bool,
}

impl Gallery {
    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "size" => self.menu_open = !self.menu_open,
            "size-xsmall" => {
                self.size = TableSize::XSmall;
                self.menu_open = false;
            }
            "size-small" => {
                self.size = TableSize::Small;
                self.menu_open = false;
            }
            "size-medium" => {
                self.size = TableSize::Medium;
                self.menu_open = false;
            }
            "size-large" => {
                self.size = TableSize::Large;
                self.menu_open = false;
            }
            "change-style" => self.workflow_bordered = !self.workflow_bordered,
            "reset" => *self = Self::default(),
            _ => return Err(input_error("Choose a named table command")),
        }
        Ok(Update::Replace)
    }

    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let toolbar = self.render_toolbar::<SERVER>(ctx);
        let default_section = self.render_default(ctx);
        let bordered_section = self.render_bordered(ctx);
        let workflow = self.render_workflow_controls::<SERVER>(ctx);
        foundation_ui_runtime::html! {
            <Stack id="table-gallery" class="example-block" spacing="0">
                <Stack height="8"/>
                {toolbar}
                <Stack height="22"/>
                {default_section}
                <Stack height="50"/>
                {bordered_section}
                {workflow}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let label = format!("Size: {}", self.size.label());
        let trigger = sample_actions::button::<SERVER, Samples>("Table", "size", label.clone())
            .with_utility_classes("kit-alert-trigger");
        let entries = TableSize::ALL
            .into_iter()
            .map(|choice| {
                let mut cmd = MenuCommand::new(
                    sample_actions::name("Table", choice.command()),
                    choice.label(),
                    sample_actions::action::<SERVER, Samples>(),
                    sample_actions::value("Table", choice.command()),
                )
                .with_checked(self.size == choice);
                if SERVER {
                    cmd = cmd.with_action_state();
                }
                MenuEntry::Command(cmd)
            })
            .collect();
        let size_menu = Menu::new("table-size-wrap", label, trigger, entries)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_id("table-size-menu")
            .with_popup_anchor("table-size")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("kit-menu-popup kit-alert-menu")
            .render(self.menu_open);
        let a11y = foundation_i18n::text!(ctx, "Table size");
        foundation_ui_runtime::html! {
            <Stack id="table-toolbar" class="example-toolbar" axis="horizontal" align="center" a11y_label={a11y}>
                {size_menu}
            </Stack>
        }
    }

    fn render_default(&self, ctx: &Ctx) -> Html {
        let pad = self.size.padding_class();
        let invoice_style = format!("static-table-cell {pad} kit-carousel-report");
        let status_style = format!("static-table-cell {pad}");
        let method_style = format!("static-table-cell co-grow {pad} kit-carousel-report");
        let amount_style = format!("static-table-cell solid-end {pad} kit-carousel-report");
        let date_style = format!("static-table-cell solid-end {pad} kit-carousel-report");

        let mut rows = Vec::with_capacity(8);
        for (index, invoice) in INVOICES.iter().enumerate() {
            let row_id = format!("table-default-row-{}", index + 1);
            let tag = Tag::new(
                format!("{row_id}-tag"),
                invoice.status,
                invoice.variant,
            )
            .with_appearance(TagStyle::Outline, TagShape::Rounded)
            .with_size(TagSize::XSmall)
            .with_utility_classes(format!(
                "example-tag-small example-soft {}",
                invoice.outline_class
            ))
            .render();

            rows.push(
                TableRow::new(
                    row_id.clone(),
                    [
                        TableCell::new(format!("{row_id}-invoice"), invoice.number),
                        TableCell::content(format!("{row_id}-status"), tag),
                        TableCell::new(format!("{row_id}-method"), invoice.method),
                        TableCell::new(format!("{row_id}-amount"), invoice.amount),
                        TableCell::new(format!("{row_id}-date"), invoice.date),
                    ],
                )
                .with_utility_classes("hover-group dropdown-ghost description-bottom color-fill-ffffffFF-171717FF"),
            );
        }

        let total_label_style = format!("static-table-cell co-grow {pad} kit-carousel-report");
        let total_amount_style = format!("static-table-cell solid-end {pad} kit-carousel-report");
        rows.push(
            TableRow::new(
                "table-default-total",
                [
                    TableCell::new("table-default-total-label", "Total")
                        .with_span(span(3))
                        .with_cell_style(total_label_style),
                    TableCell::new("table-default-total-amount", "$2,250.00")
                        .with_span(span(2))
                        .with_cell_style(total_amount_style),
                ],
            )
            .with_utility_classes("color-fill-fafafaFF-202020FF description-bottom"),
        );

        let caption = foundation_i18n::text!(ctx, "A list of your recent invoices.");
        let table = Table::new(
            "table-sample-grid",
            caption.clone(),
            ["Invoice", "Status", "Method", "Amount", "Date"],
        )
        .with_spanning_headers([
            TableHeader::new("table-default-header-invoice", "Invoice", span(1)),
            TableHeader::new("table-header-shared", "Status", span(2)),
            TableHeader::new("table-default-header-amount", "Amount", span(1)),
            TableHeader::new("table-default-header-date", "Date", span(1)),
        ])
        .expect("Cover all five columns");

        let header_cell = format!("static-table-header {pad} kit-alert-caption color-fill-fafafaFF-202020FF");
        let mut grid = table
            .render_grouped(
                "table-default-header",
                "color-fill-fafafaFF-202020FF description-bottom",
                [
                    &invoice_style,
                    &status_style,
                    &method_style,
                    &amount_style,
                    &date_style,
                ],
                rows,
            )
            .expect("Render valid five-column default table");

        apply_default_layout(&mut grid, &header_cell, pad, self.size);

        let heading = foundation_i18n::text!(ctx, "Default");
        foundation_ui_runtime::html! {
            <Stack id="table-default-section" class="kit-section" spacing="6">
                <Text id="table-default-heading" class="kit-alert-section-title">{heading}</Text>
                <Stack id="table-default-frame" class="kit-alert-frame color-fill-ffffffFF-171717FF" spacing="10">
                    {grid}
                    <Stack width="100%" align="center">
                        <Text id="table-default-caption" class="kit-alert-caption">{caption}</Text>
                    </Stack>
                </Stack>
            </Stack>
        }
    }

    fn render_bordered(&self, ctx: &Ctx) -> Html {
        let pad = self.size.padding_class();
        let invoice_style = format!("static-table-cell {pad} kit-carousel-report");
        let method_style = format!("static-table-cell co-grow {pad} kit-carousel-report");
        let amount_style = format!("static-table-cell solid-end {pad} kit-carousel-report");
        let date_style = format!("static-table-cell solid-end {pad} kit-carousel-report");

        let mut rows = Vec::with_capacity(6);
        for (index, invoice) in INVOICES.iter().take(6).enumerate() {
            let row_id = format!("table-bordered-row-{}", index + 1);
            let fill = if index % 2 == 1 {
                "color-fill-fafafaFF-202020FF"
            } else {
                "color-fill-ffffffFF-171717FF"
            };
            rows.push(
                TableRow::new(
                    row_id.clone(),
                    [
                        TableCell::new(format!("{row_id}-invoice"), invoice.number),
                        TableCell::new(format!("{row_id}-method"), invoice.method),
                        TableCell::new(format!("{row_id}-amount"), invoice.amount),
                        TableCell::new(format!("{row_id}-date"), invoice.date),
                    ],
                )
                .with_utility_classes(format!("hover-group dropdown-ghost description-bottom {fill}")),
            );
        }

        let table = Table::new(
            "table-bordered-grid",
            "",
            ["Invoice", "Method", "Amount", "Date"],
        )
        .with_borders(true);

        let mut grid = table
            .render_grouped(
                "table-bordered-header",
                "color-fill-fafafaFF-202020FF description-bottom",
                [&invoice_style, &method_style, &amount_style, &date_style],
                rows,
            )
            .expect("Render valid four-column bordered table");

        apply_bordered_layout(&mut grid, pad, self.size);

        let heading = foundation_i18n::text!(ctx, "Bordered");
        foundation_ui_runtime::html! {
            <Stack id="table-bordered-section" class="kit-section" spacing="6">
                <Text id="table-bordered-heading" class="kit-alert-section-title">{heading}</Text>
                <Stack id="table-bordered-frame" class="kit-alert-frame color-fill-ffffffFF-171717FF" spacing="0">
                    <Stack id="table-bordered-inner" class="kit-menu-popup" padding="0" spacing="0">
                        {grid}
                    </Stack>
                </Stack>
            </Stack>
        }
    }

    fn render_workflow_controls<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let style = if self.workflow_bordered {
            foundation_i18n::text!(ctx, "Bordered")
        } else {
            foundation_i18n::text!(ctx, "Plain")
        };
        let mut change = control::<SERVER>(
            "Table",
            "change-style",
            foundation_i18n::text!(ctx, "Change table style"),
        );
        change.attributes.push(("hidden".into(), "true".into()));
        let mut reset = control::<SERVER>(
            "Table",
            "reset",
            foundation_i18n::text!(ctx, "Reset sample"),
        );
        reset.attributes.push(("hidden".into(), "true".into()));
        foundation_ui_runtime::html! {
            <Stack id="table-workflow-controls" hidden="true">
                <Text id="table-style" hidden="true">{style}</Text>
                {change}
                {reset}
            </Stack>
        }
    }
}

fn span(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("Span must be non-zero")
}

fn apply_default_layout(grid: &mut Html, header_cell_class: &str, pad: &str, size: TableSize) {
    grid.attributes.push(("width".into(), "100%".into()));
    let last_index = grid.children.len().saturating_sub(1);
    for (row_index, row) in grid.children.iter_mut().enumerate() {
        row.attributes.push(("width".into(), "100%".into()));
        if size == TableSize::Medium {
            let h = if row_index == 0 {
                "31"
            } else if row_index == 4 {
                "55"
            } else {
                "32"
            };
            row.attributes.push(("height".into(), h.into()));
        }
        if row_index == 0 {
            let classes = [
                format!("static-table-header {pad} kit-alert-caption color-fill-fafafaFF-202020FF"),
                format!("{header_cell_class} co-grow"),
                format!("{header_cell_class} solid-end"),
                format!("{header_cell_class} solid-end"),
            ];
            for (col_index, cell) in row.children.iter_mut().enumerate() {
                replace_class(cell, &classes[col_index]);
                match col_index {
                    0 => cell.attributes.push(("width".into(), "150".into())),
                    2 => cell.attributes.push(("width".into(), "110".into())),
                    3 => cell.attributes.push(("width".into(), "180".into())),
                    _ => {}
                }
            }
        } else if row_index == last_index {
            for (col_index, cell) in row.children.iter_mut().enumerate() {
                if col_index == 1 {
                    cell.attributes.push(("width".into(), "290".into()));
                }
            }
        } else {
            for (col_index, cell) in row.children.iter_mut().enumerate() {
                match col_index {
                    0 => cell.attributes.push(("width".into(), "150".into())),
                    1 => cell.attributes.push(("width".into(), "142".into())),
                    3 => cell.attributes.push(("width".into(), "110".into())),
                    4 => cell.attributes.push(("width".into(), "180".into())),
                    _ => {}
                }
            }
        }
    }
}

fn apply_bordered_layout(grid: &mut Html, pad: &str, size: TableSize) {
    grid.attributes.push(("width".into(), "100%".into()));
    for (row_index, row) in grid.children.iter_mut().enumerate() {
        row.attributes.push(("width".into(), "100%".into()));
        if size == TableSize::Medium {
            let h = if row_index == 0 {
                "31"
            } else if row_index == 4 {
                "55"
            } else {
                "32"
            };
            row.attributes.push(("height".into(), h.into()));
        }
        if row_index == 0 {
            let classes = [
                format!("static-table-header {pad} kit-alert-caption color-fill-fafafaFF-202020FF"),
                format!("static-table-header co-grow {pad} kit-alert-caption color-fill-fafafaFF-202020FF"),
                format!("static-table-header solid-end {pad} kit-alert-caption color-fill-fafafaFF-202020FF"),
                format!("static-table-header solid-end {pad} kit-alert-caption color-fill-fafafaFF-202020FF"),
            ];
            for (col_index, cell) in row.children.iter_mut().enumerate() {
                replace_class(cell, &classes[col_index]);
            }
        }
        for (col_index, cell) in row.children.iter_mut().enumerate() {
            match col_index {
                0 => cell.attributes.push(("width".into(), "100".into())),
                2 => cell.attributes.push(("width".into(), "110".into())),
                3 => cell.attributes.push(("width".into(), "265".into())),
                _ => {}
            }
        }
    }
}

fn replace_class(node: &mut Html, class: &str) {
    let existing = node
        .attributes
        .iter()
        .find(|(name, _)| name.name() == Some("class"))
        .map_or_default(|(_, value)| value.to_string());
    let structural = existing
        .split_ascii_whitespace()
        .filter(|token| {
            token.starts_with("grouped-table-")
                || token.starts_with("table-column-")
                || token.starts_with("table-span-")
                || token.starts_with("grouped-span-")
        })
        .collect::<Vec<_>>()
        .join(" ");
    node.attributes
        .retain(|(name, _)| name.name() != Some("class"));
    let combined = if structural.is_empty() {
        class.to_owned()
    } else {
        format!("{structural} {class}")
    };
    node.attributes.push(("class".into(), combined.into()));
}
