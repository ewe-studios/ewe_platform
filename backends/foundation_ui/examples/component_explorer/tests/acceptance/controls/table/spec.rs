//! Run the Table acceptance scenarios against a `TablePanel` driver.

use super::{
    dsl::TableDsl,
    protocol::{Size, TablePanel, TableSection},
};

const EXPECTED_ROWS: [(&str, &str, &str, &str, &str); 7] = [
    ("INV001", "Paid", "Credit Card", "$250.00", "2024-01-15"),
    ("INV002", "Pending", "PayPal", "$150.00", "2024-02-01"),
    ("INV003", "Unpaid", "Bank Transfer", "$350.00", "2024-02-15"),
    (
        "INV004",
        "Paid",
        "Credit Card\nMaster Card / Visa",
        "$450.00",
        "2024-03-01",
    ),
    ("INV005", "Paid", "PayPal", "$550.00", "2024-03-15"),
    (
        "INV006",
        "Pending",
        "Bank Transfer",
        "$200.00",
        "2024-04-01",
    ),
    ("INV007", "Unpaid", "Credit Card", "$300.00", "2024-04-15"),
];

pub(super) struct TableSpec<'a, D> {
    table: TableDsl<'a, D>,
}

impl<'a, D: TablePanel> TableSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            table: TableDsl::new(driver),
        }
    }

    pub(super) async fn open_table(&mut self) {
        self.table.given_table_is_open().await;
        self.table.then_text("table-size", "Size: Medium").await;
        let def = self.table.then_bounds("table-default-heading").await;
        let brd = self.table.then_bounds("table-bordered-heading").await;
        assert!(def.bottom() < brd.top, "Default precedes Bordered");

        self.table
            .then_text("table-default-header-invoice", "Invoice")
            .await;
        self.table.then_text("table-header-shared", "Status").await;
        self.table
            .then_text("table-default-header-amount", "Amount")
            .await;
        self.table
            .then_text("table-default-header-date", "Date")
            .await;

        let status = self.table.then_bounds("table-header-shared").await;
        let method = self.table.then_bounds("table-default-row-1-method").await;
        assert!(
            status.right() >= method.right() - 1.0,
            "Status spans method"
        );

        for (i, (inv, st, meth, amt, dt)) in EXPECTED_ROWS.iter().enumerate() {
            let n = i + 1;
            self.table
                .then_text(&format!("table-default-row-{n}-invoice"), inv)
                .await;
            self.table
                .then_text(&format!("table-default-row-{n}-tag"), st)
                .await;
            self.table
                .then_text(&format!("table-default-row-{n}-method"), meth)
                .await;
            self.table
                .then_text(&format!("table-default-row-{n}-amount"), amt)
                .await;
            self.table
                .then_text(&format!("table-default-row-{n}-date"), dt)
                .await;
        }
        self.table.then_absent("table-reset").await;
        self.table.then_absent("table-change-style").await;
    }

    pub(super) async fn status_and_payment(&mut self) {
        self.table.given_table_is_open().await;
        self.table.then_tag_color(1, "green").await;
        self.table.then_tag_color(2, "amber").await;
        self.table.then_tag_color(3, "red").await;
        let r3 = self.table.then_bounds("table-default-row-3").await;
        let r4 = self.table.then_bounds("table-default-row-4").await;
        let r5 = self.table.then_bounds("table-default-row-5").await;
        assert!(r4.height > r3.height, "Multiline INV004 row is taller");
        assert!(r5.top >= r4.bottom() - 1.0, "INV005 follows INV004");
        let a4 = self.table.then_bounds("table-default-row-4-amount").await;
        let a3 = self.table.then_bounds("table-default-row-3-amount").await;
        assert!(
            (a4.right() - a3.right()).abs() <= 1.0,
            "Amount keeps right edge"
        );
    }

    pub(super) async fn total(&mut self) {
        self.table.given_table_is_open().await;
        self.table
            .then_text("table-default-total-label", "Total")
            .await;
        self.table
            .then_text("table-default-total-amount", "$2,250.00")
            .await;
        self.table
            .then_text("table-default-caption", "A list of your recent invoices.")
            .await;
        let lbl = self.table.then_bounds("table-default-total-label").await;
        let sum = self.table.then_bounds("table-default-total-amount").await;
        let dt = self.table.then_bounds("table-default-row-1-date").await;
        assert!(lbl.right() <= sum.left + 1.0);
        assert!(
            (sum.right() - dt.right()).abs() <= 1.0,
            "Total aligns to right edge"
        );
    }

    pub(super) async fn bordered(&mut self) {
        self.table.given_table_is_open().await;
        self.table
            .then_text("table-bordered-header-0", "Invoice")
            .await;
        self.table
            .then_text("table-bordered-header-1", "Method")
            .await;
        self.table
            .then_text("table-bordered-header-2", "Amount")
            .await;
        self.table
            .then_text("table-bordered-header-3", "Date")
            .await;
        for (i, (inv, _, meth, amt, dt)) in EXPECTED_ROWS[..6].iter().enumerate() {
            let n = i + 1;
            self.table
                .then_text(&format!("table-bordered-row-{n}-invoice"), inv)
                .await;
            self.table
                .then_text(&format!("table-bordered-row-{n}-method"), meth)
                .await;
            self.table
                .then_text(&format!("table-bordered-row-{n}-amount"), amt)
                .await;
            self.table
                .then_text(&format!("table-bordered-row-{n}-date"), dt)
                .await;
        }
        self.table.then_absent("table-bordered-row-7-invoice").await;
        self.table.then_absent("table-bordered-row-1-tag").await;
    }

    pub(super) async fn change_size(&mut self) {
        self.table.given_table_is_open().await;
        let initial_def = self.table.then_bounds("table-default-row-1").await.height;
        let initial_brd = self.table.then_bounds("table-bordered-row-1").await.height;
        let transitions = [
            (Size::Medium, Size::XSmall, false),
            (Size::XSmall, Size::Small, true),
            (Size::Small, Size::Medium, true),
            (Size::Medium, Size::Large, true),
            (Size::Large, Size::Medium, false),
        ];
        let mut prev_def = initial_def;
        let mut prev_brd = initial_brd;
        for (start, choice, taller) in transitions {
            self.table.when_i_open_size_menu().await;
            self.table.then_only_size_checked(start).await;
            self.table.when_i_choose_size(choice).await;
            self.table
                .then_text("table-size", &format!("Size: {}", choice.label()))
                .await;
            let def_h = self.table.then_bounds("table-default-row-1").await.height;
            let brd_h = self.table.then_bounds("table-bordered-row-1").await.height;
            if taller {
                assert!(
                    def_h > prev_def && brd_h > prev_brd,
                    "Expected taller for {choice:?}"
                );
            } else {
                assert!(
                    def_h < prev_def && brd_h < prev_brd,
                    "Expected shorter for {choice:?}"
                );
            }
            prev_def = def_h;
            prev_brd = brd_h;
            self.table
                .then_text("table-default-total-amount", "$2,250.00")
                .await;
        }
        self.table.when_i_open_size_menu().await;
        self.table.then_only_size_checked(Size::Medium).await;
        assert!(
            (prev_def - initial_def).abs() <= 0.5,
            "Medium restores height"
        );
    }

    pub(super) async fn description(&mut self) {
        self.table.given_table_is_open().await;
        self.table.then_text("panel-title", "Table").await;
        self.table
            .then_text(
                "panel-description",
                "A basic table component for directly rendering tabular data.",
            )
            .await;
    }

    pub(super) async fn stripes(&mut self) {
        self.table.given_table_is_open().await;
        self.table.when_i_move_pointer_away().await;
        for row in 1..=6 {
            let expected = if row % 2 == 0 {
                [250, 250, 250]
            } else {
                [255, 255, 255]
            };
            self.table
                .then_row_fill(TableSection::Bordered, row, expected)
                .await;
        }
        for row in 1..=7 {
            self.table
                .then_row_fill(TableSection::Default, row, [255, 255, 255])
                .await;
        }
    }

    pub(super) async fn hover_default(&mut self) {
        self.table.given_table_is_open().await;
        self.table.when_i_move_pointer_away().await;
        self.table.when_i_hover_row(TableSection::Default, 4).await;
        self.table
            .then_row_fill(TableSection::Default, 4, [245, 245, 245])
            .await;
        self.table
            .then_row_fill(TableSection::Default, 1, [255, 255, 255])
            .await;
    }

    pub(super) async fn transfer_hover(&mut self) {
        self.table.given_table_is_open().await;
        self.table.when_i_hover_row(TableSection::Default, 4).await;
        self.table
            .then_row_fill(TableSection::Default, 4, [245, 245, 245])
            .await;
        self.table.when_i_hover_row(TableSection::Bordered, 2).await;
        self.table
            .then_row_fill(TableSection::Default, 4, [255, 255, 255])
            .await;
        self.table
            .then_row_fill(TableSection::Bordered, 2, [245, 245, 245])
            .await;
    }

    pub(super) async fn column_geometry(&mut self) {
        self.table.given_table_is_open().await;
        let def_inv = self.table.then_bounds("table-default-header-invoice").await;
        let brd_inv = self.table.then_bounds("table-bordered-header-0").await;
        assert!(
            (def_inv.width - 150.0).abs() <= 1.0,
            "Default invoice width 150"
        );
        assert!(
            (brd_inv.width - 100.0).abs() <= 1.0,
            "Bordered invoice width 100"
        );
        let total = self.table.then_bounds("table-default-total-amount").await;
        let amount = self.table.then_bounds("table-default-header-amount").await;
        let date = self.table.then_bounds("table-default-header-date").await;
        assert!((total.left - amount.left).abs() <= 1.0);
        assert!((total.right() - date.right()).abs() <= 1.0);
    }

    pub(super) async fn fixed_tags(&mut self) {
        self.table.given_table_is_open().await;
        let tag_med = self
            .table
            .then_bounds("table-default-row-1-tag")
            .await
            .height;
        let row_med = self.table.then_bounds("table-default-row-1").await.height;
        self.table.when_i_open_size_menu().await;
        self.table.when_i_choose_size(Size::Large).await;
        let tag_large = self
            .table
            .then_bounds("table-default-row-1-tag")
            .await
            .height;
        let row_large = self.table.then_bounds("table-default-row-1").await.height;
        assert!(row_large > row_med, "Table rows grow at Large");
        assert!(
            (tag_large - tag_med).abs() <= 0.5,
            "Tag keeps fixed extra-small height"
        );
    }
}
