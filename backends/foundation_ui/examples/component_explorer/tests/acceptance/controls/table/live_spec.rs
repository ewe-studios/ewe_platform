//! Define shared live `Table` acceptance scenarios for all cards and variants.

use super::{
    live_dsl::{LiveTableSpec, Step},
    live_protocol::{Check, Input, LiveTablePanel, SectionCard, SizeChoice, TableSection},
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

const SIZE_MENU_IDS: &[&str] = &[
    "table-size-xsmall",
    "table-size-small",
    "table-size-medium",
    "table-size-large",
];

const MEDIUM_MENU_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const XSMALL_MENU_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", true),
    ("Small", false),
    ("Medium", false),
    ("Large", false),
];

const SMALL_MENU_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", true),
    ("Medium", false),
    ("Large", false),
];

const LARGE_MENU_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", false),
    ("Large", true),
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false), Check::Title("Table")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Table")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Table")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveTablePanel>(driver: &mut D) {
    let mut spec = LiveTableSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Table")).await;
    spec.verify_check(Check::Description(
        "A basic table component for directly rendering tabular data.",
    ))
    .await;
    spec.verify_check(Check::ElementVisible("table-toolbar"))
        .await;
    spec.verify_check(Check::TextEquals("table-size", "Size: Medium"))
        .await;

    for section in SectionCard::ALL {
        let (heading_id, heading_text) = section.heading();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    spec.verify_check(Check::ElementVisible("table-sample-grid"))
        .await;
    spec.verify_check(Check::TextEquals("table-default-header-invoice", "Invoice"))
        .await;
    spec.verify_check(Check::TextEquals("table-header-shared", "Status"))
        .await;
    spec.verify_check(Check::TextEquals("table-default-header-amount", "Amount"))
        .await;
    spec.verify_check(Check::TextEquals("table-default-header-date", "Date"))
        .await;

    spec.verify_check(Check::TextEquals("table-default-total-label", "Total"))
        .await;
    spec.verify_check(Check::TextEquals("table-default-total-amount", "$2,250.00"))
        .await;
    spec.verify_check(Check::TextEquals(
        "table-default-caption",
        "A list of your recent invoices.",
    ))
    .await;

    spec.verify_check(Check::ElementVisible("table-bordered-grid"))
        .await;
    spec.verify_check(Check::TextEquals("table-bordered-header-0", "Invoice"))
        .await;
    spec.verify_check(Check::TextEquals("table-bordered-header-1", "Method"))
        .await;
    spec.verify_check(Check::TextEquals("table-bordered-header-2", "Amount"))
        .await;
    spec.verify_check(Check::TextEquals("table-bordered-header-3", "Date"))
        .await;

    spec.verify_check(Check::ElementHiddenOrAbsent("table-reset"))
        .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("table-change-style"))
        .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("table-bordered-row-7-invoice"))
        .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("table-bordered-row-1-tag"))
        .await;
}

pub(super) async fn run_rows_status_and_bordered_content<D: LiveTablePanel>(driver: &mut D) {
    let mut spec = LiveTableSpec::new(driver);
    spec.perform(Input::Observe).await;

    for (index, (invoice, status, method, amount, date)) in EXPECTED_ROWS.iter().enumerate() {
        let row = index + 1;
        spec.verify_check(Check::TextEquals(row_id_default_invoice(row), invoice))
            .await;
        spec.verify_check(Check::TextEquals(row_id_default_tag(row), status))
            .await;
        spec.verify_check(Check::TextEquals(row_id_default_method(row), method))
            .await;
        spec.verify_check(Check::TextEquals(row_id_default_amount(row), amount))
            .await;
        spec.verify_check(Check::TextEquals(row_id_default_date(row), date))
            .await;
    }

    spec.verify_check(Check::TagSemanticColor(1, "green")).await;
    spec.verify_check(Check::TagSemanticColor(2, "amber")).await;
    spec.verify_check(Check::TagSemanticColor(3, "red")).await;

    let status_bounds = spec.bounds("table-header-shared").await;
    let method_bounds = spec.bounds("table-default-row-1-method").await;
    assert!(
        status_bounds.right() >= method_bounds.right() - 2.0,
        "Status header must span across Method column: {status_bounds:?} vs {method_bounds:?}"
    );

    let r3 = spec.bounds("table-default-row-3").await;
    let r4 = spec.bounds("table-default-row-4").await;
    assert!(
        r4.height > r3.height,
        "Multiline INV004 row must be taller than INV003: {r4:?} vs {r3:?}"
    );

    let total_amount = spec.bounds("table-default-total-amount").await;
    let row1_date = spec.bounds("table-default-row-1-date").await;
    assert!(
        (total_amount.right() - row1_date.right()).abs() <= 2.0,
        "Total amount must align to the right edge of Date: {total_amount:?} vs {row1_date:?}"
    );

    for (index, (invoice, _, method, amount, date)) in EXPECTED_ROWS[..6].iter().enumerate() {
        let row = index + 1;
        spec.verify_check(Check::TextEquals(row_id_bordered_invoice(row), invoice))
            .await;
        spec.verify_check(Check::TextEquals(row_id_bordered_method(row), method))
            .await;
        spec.verify_check(Check::TextEquals(row_id_bordered_amount(row), amount))
            .await;
        spec.verify_check(Check::TextEquals(row_id_bordered_date(row), date))
            .await;
    }
}

pub(super) async fn run_size_menu_and_density_scaling<D: LiveTablePanel>(driver: &mut D) {
    let mut spec = LiveTableSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::TextEquals("table-size", "Size: Medium"))
        .await;

    let initial_def = spec.bounds("table-default-row-1").await.height;
    let initial_brd = spec.bounds("table-bordered-row-1").await.height;
    let initial_tag = spec.bounds("table-default-row-1-tag").await.height;

    let transitions = [
        (
            MEDIUM_MENU_ENTRIES,
            SizeChoice::XSmall,
            "Size: XSmall",
            false,
        ),
        (XSMALL_MENU_ENTRIES, SizeChoice::Small, "Size: Small", true),
        (SMALL_MENU_ENTRIES, SizeChoice::Medium, "Size: Medium", true),
        (MEDIUM_MENU_ENTRIES, SizeChoice::Large, "Size: Large", true),
        (
            LARGE_MENU_ENTRIES,
            SizeChoice::Medium,
            "Size: Medium",
            false,
        ),
    ];

    let mut prev_def = initial_def;
    let mut prev_brd = initial_brd;

    for (menu_entries, choice, expected_label, taller) in transitions {
        spec.perform(Input::OpenSizeMenu).await;
        spec.verify_check(Check::ElementPresent("table-size-menu", true))
            .await;
        spec.verify_check(Check::MenuChecked(
            "table-size-menu",
            SIZE_MENU_IDS,
            menu_entries,
        ))
        .await;

        spec.perform(Input::ChooseSize(choice)).await;
        spec.verify_check(Check::ElementPresent("table-size-menu", false))
            .await;
        spec.verify_check(Check::TextEquals("table-size", expected_label))
            .await;
        spec.verify_check(Check::TextEquals("table-default-total-amount", "$2,250.00"))
            .await;

        let def_h = spec.bounds("table-default-row-1").await.height;
        let brd_h = spec.bounds("table-bordered-row-1").await.height;
        if taller {
            assert!(
                def_h > prev_def && brd_h > prev_brd,
                "Expected taller rows for {choice:?}: def {def_h} vs {prev_def}, brd {brd_h} vs {prev_brd}"
            );
        } else {
            assert!(
                def_h < prev_def && brd_h < prev_brd,
                "Expected shorter rows for {choice:?}: def {def_h} vs {prev_def}, brd {brd_h} vs {prev_brd}"
            );
        }
        if choice == SizeChoice::Large {
            let tag_h = spec.bounds("table-default-row-1-tag").await.height;
            assert!(
                (tag_h - initial_tag).abs() <= 1.5,
                "Status tag must keep fixed extra-small height: {tag_h} vs {initial_tag}"
            );
        }
        prev_def = def_h;
        prev_brd = brd_h;
    }

    assert!(
        (prev_def - initial_def).abs() <= 1.5,
        "Returning to Medium must restore default row height: {prev_def} vs {initial_def}"
    );
}

pub(super) async fn run_stripes_and_hover<D: LiveTablePanel>(driver: &mut D) {
    let mut spec = LiveTableSpec::new(driver);
    spec.perform(Input::HoverAway).await;
    spec.verify_check(Check::BorderedRowsStriped).await;

    if spec.supports_hover() {
        spec.perform(Input::HoverRow(TableSection::Default, 4))
            .await;
        spec.verify_check(Check::HoveredRowHighlighted(TableSection::Default, 4))
            .await;
        spec.verify_check(Check::UnhoveredRowRestored(TableSection::Default, 1))
            .await;

        spec.perform(Input::HoverRow(TableSection::Bordered, 2))
            .await;
        spec.verify_check(Check::UnhoveredRowRestored(TableSection::Default, 4))
            .await;
        spec.verify_check(Check::HoveredRowHighlighted(TableSection::Bordered, 2))
            .await;

        spec.perform(Input::HoverAway).await;
        spec.verify_check(Check::UnhoveredRowRestored(TableSection::Bordered, 2))
            .await;
    }
}

pub(super) async fn run_theme_toggle<D: LiveTablePanel>(driver: &mut D) {
    LiveTableSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Table` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    RowsStatusAndBorderedContent,
    SizeMenuAndDensityScaling,
    StripesAndHover,
    ThemeToggle,
}

/// Execute one shared `Table` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveTablePanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::RowsStatusAndBorderedContent => {
            run_rows_status_and_bordered_content(driver).await;
        }
        Scenario::SizeMenuAndDensityScaling => run_size_menu_and_density_scaling(driver).await,
        Scenario::StripesAndHover => run_stripes_and_hover(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}

const fn row_id_default_invoice(row: usize) -> &'static str {
    match row {
        1 => "table-default-row-1-invoice",
        2 => "table-default-row-2-invoice",
        3 => "table-default-row-3-invoice",
        4 => "table-default-row-4-invoice",
        5 => "table-default-row-5-invoice",
        6 => "table-default-row-6-invoice",
        7 => "table-default-row-7-invoice",
        _ => unreachable!(),
    }
}

const fn row_id_default_tag(row: usize) -> &'static str {
    match row {
        1 => "table-default-row-1-tag",
        2 => "table-default-row-2-tag",
        3 => "table-default-row-3-tag",
        4 => "table-default-row-4-tag",
        5 => "table-default-row-5-tag",
        6 => "table-default-row-6-tag",
        7 => "table-default-row-7-tag",
        _ => unreachable!(),
    }
}

const fn row_id_default_method(row: usize) -> &'static str {
    match row {
        1 => "table-default-row-1-method",
        2 => "table-default-row-2-method",
        3 => "table-default-row-3-method",
        4 => "table-default-row-4-method",
        5 => "table-default-row-5-method",
        6 => "table-default-row-6-method",
        7 => "table-default-row-7-method",
        _ => unreachable!(),
    }
}

const fn row_id_default_amount(row: usize) -> &'static str {
    match row {
        1 => "table-default-row-1-amount",
        2 => "table-default-row-2-amount",
        3 => "table-default-row-3-amount",
        4 => "table-default-row-4-amount",
        5 => "table-default-row-5-amount",
        6 => "table-default-row-6-amount",
        7 => "table-default-row-7-amount",
        _ => unreachable!(),
    }
}

const fn row_id_default_date(row: usize) -> &'static str {
    match row {
        1 => "table-default-row-1-date",
        2 => "table-default-row-2-date",
        3 => "table-default-row-3-date",
        4 => "table-default-row-4-date",
        5 => "table-default-row-5-date",
        6 => "table-default-row-6-date",
        7 => "table-default-row-7-date",
        _ => unreachable!(),
    }
}

const fn row_id_bordered_invoice(row: usize) -> &'static str {
    match row {
        1 => "table-bordered-row-1-invoice",
        2 => "table-bordered-row-2-invoice",
        3 => "table-bordered-row-3-invoice",
        4 => "table-bordered-row-4-invoice",
        5 => "table-bordered-row-5-invoice",
        6 => "table-bordered-row-6-invoice",
        _ => unreachable!(),
    }
}

const fn row_id_bordered_method(row: usize) -> &'static str {
    match row {
        1 => "table-bordered-row-1-method",
        2 => "table-bordered-row-2-method",
        3 => "table-bordered-row-3-method",
        4 => "table-bordered-row-4-method",
        5 => "table-bordered-row-5-method",
        6 => "table-bordered-row-6-method",
        _ => unreachable!(),
    }
}

const fn row_id_bordered_amount(row: usize) -> &'static str {
    match row {
        1 => "table-bordered-row-1-amount",
        2 => "table-bordered-row-2-amount",
        3 => "table-bordered-row-3-amount",
        4 => "table-bordered-row-4-amount",
        5 => "table-bordered-row-5-amount",
        6 => "table-bordered-row-6-amount",
        _ => unreachable!(),
    }
}

const fn row_id_bordered_date(row: usize) -> &'static str {
    match row {
        1 => "table-bordered-row-1-date",
        2 => "table-bordered-row-2-date",
        3 => "table-bordered-row-3-date",
        4 => "table-bordered-row-4-date",
        5 => "table-bordered-row-5-date",
        6 => "table-bordered-row-6-date",
        _ => unreachable!(),
    }
}
