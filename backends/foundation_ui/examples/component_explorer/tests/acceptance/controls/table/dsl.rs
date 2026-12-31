//! Provide Given, When, and Then steps for the Table gallery scenarios.

use super::protocol::{Input, Rect, Size, TablePanel, TableSection};

pub(super) struct TableDsl<'a, D>(&'a mut D);

impl<'a, D: TablePanel> TableDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self(driver)
    }

    pub(super) async fn given_table_is_open(&mut self) {
        assert!(self.0.act(Input::OpenTable).await, "Open Table");
    }

    pub(super) async fn when_i_open_size_menu(&mut self) {
        assert!(self.0.act(Input::OpenSizeMenu).await, "Open size menu");
    }

    pub(super) async fn when_i_choose_size(&mut self, size: Size) {
        assert!(self.0.act(Input::ChooseSize(size)).await, "Choose {size:?}");
    }

    pub(super) async fn when_i_hover_row(&mut self, section: TableSection, row: usize) {
        assert!(
            self.0.act(Input::HoverRow(section, row)).await,
            "Hover {section:?} row {row}"
        );
    }

    pub(super) async fn when_i_move_pointer_away(&mut self) {
        assert!(self.0.act(Input::HoverAway).await, "Move pointer away");
    }

    pub(super) async fn then_text(&mut self, name: &str, expected: &str) {
        assert_eq!(self.0.text(name).await.as_deref(), Some(expected), "{name}");
    }

    pub(super) async fn then_absent(&mut self, name: &str) {
        assert!(!self.0.has_node(name).await, "Expected {name} to be absent");
    }

    pub(super) async fn then_bounds(&mut self, name: &str) -> Rect {
        self.0
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn then_only_size_checked(&mut self, active: Size) {
        for size in [Size::XSmall, Size::Small, Size::Medium, Size::Large] {
            assert_eq!(
                self.0.menu_checked(size).await,
                Some(size == active),
                "Menu check state for {size:?}"
            );
        }
    }

    pub(super) async fn then_row_fill(
        &mut self,
        section: TableSection,
        row: usize,
        expected: [u8; 3],
    ) {
        let actual = self
            .0
            .row_fill(section, row)
            .await
            .unwrap_or_else(|| panic!("Read fill for {section:?} row {row}"));
        for (a, e) in actual.into_iter().zip(expected) {
            assert!(
                a.abs_diff(e) <= 2,
                "{section:?} row {row}: {actual:?} vs {expected:?}"
            );
        }
    }

    pub(super) async fn then_tag_color(&mut self, row: usize, kind: &str) {
        let [r, g, b] = self
            .0
            .tag_outline(row)
            .await
            .unwrap_or_else(|| panic!("Read tag outline on row {row}"));
        match kind {
            "green" => assert!(
                g > r && g > b,
                "Expected green outline on row {row}: {r},{g},{b}"
            ),
            "amber" => assert!(
                r > g && g > b,
                "Expected amber outline on row {row}: {r},{g},{b}"
            ),
            "red" => assert!(
                r > g && r > b,
                "Expected red outline on row {row}: {r},{g},{b}"
            ),
            _ => panic!("Unknown color kind {kind}"),
        }
    }
}
