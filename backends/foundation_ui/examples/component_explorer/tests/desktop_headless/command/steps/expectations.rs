//! Compare the gallery, command lists and reports with the approved examples.
use super::{Reading, Steps};

fn rows(read: &Reading, expected: &[(&str, &str)]) {
    assert_eq!(read.items.len(), expected.len(), "{:?}", read.items);
    for (item, (name, icon)) in read.items.iter().zip(expected) {
        assert_eq!(item.label, *name);
        assert_eq!(item.icon.as_deref(), Some(*icon));
    }
}
fn current(read: &Reading, expected: &str) {
    let labels: Vec<_> = read
        .items
        .iter()
        .filter(|i| i.selected)
        .map(|i| i.label.as_str())
        .collect();
    assert_eq!(labels, [expected]);
}
fn result(read: &Reading, value: &str) {
    let page = &read.page;
    assert_eq!(page.last.as_deref(), Some(value));
    assert_eq!(page.report_count, 1);
    assert!(page.report_gap.is_some_and(|gap| gap > 0.));
    assert_eq!(
        page.report_description.as_deref(),
        Some("The value reported by the last on_confirm callback.")
    );
}
fn close(actual: f32, ideal: f32) {
    assert!((actual - ideal).abs() <= 2., "{actual} versus {ideal}");
}
impl<D> Steps<D> {
    pub(in crate::command) fn then_six_sections_appear(&self) {
        let p = &self.now.page;
        assert_eq!(p.title.as_deref(), Some("Command"));
        assert!(p.last.is_none());
        assert_eq!(p.report_count, 0);
        assert_eq!(p.sections.len(), 6, "{p:?}");
        for (section, (name, top, height, width)) in p.sections.iter().zip([
            ("Inline", 203., 358., 380.),
            ("Dialog", 660., 66., 97.),
            ("Quick actions", 825., 149., 380.),
            ("Scrollable", 1073., 289., 380.),
            ("Variable-height rows", 1461., 210., 380.),
            ("Search panel", 1770., 66., 115.),
        ]) {
            assert_eq!(section.title, name);
            close(section.left, 271.);
            close(section.top, top);
            close(section.width, 854.);
            close(section.height, height);
            close(section.content_width, width);
            close(section.center_offset, 0.);
        }
    }
    pub(in crate::command) fn then_descriptions_match(&self) {
        let p = &self.now.page;
        assert_eq!(
            p.description.as_deref(),
            Some("A searchable list of commands and quick actions.")
        );
        let actual: Vec<_> = p
            .sections
            .iter()
            .map(|s| (s.title.as_str(), s.description.as_str()))
            .collect();
        assert_eq!(actual,[
        ("Inline","A palette rendered in place, with groups, icons and shortcuts."),
        ("Dialog","A dialog palette with its search field focused, a live match count and key hints."),
        ("Quick actions","A no-search palette focused on arrow-key navigation."),
        ("Scrollable","More commands than fit, capped at 220px."),
        ("Variable-height rows","Each custom row keeps its own intrinsic height while the list remains virtualized."),
        ("Search panel",r#"A palette used as a search panel whose custom filter checks symbols before company names — try "a", "hk" or "tesla"."#)
        ]);
    }
    pub(in crate::command) fn then_suggestions_are_visible(&self) {
        assert_eq!(self.now.groups, ["Suggestions", "Settings"]);
        rows(
            &self.now,
            &[
                ("Calendar", "calendar.svg"),
                ("Search Emoji", "search.svg"),
                ("Calculator", "frame.svg"),
                ("Profile", "user.svg"),
                ("Billing", "circle-user.svg"),
                ("Settings", "settings.svg"),
            ],
        );
        current(&self.now, "Calendar");
        for (item, key) in self.now.items[3..]
            .iter()
            .zip(if cfg!(target_os = "macos") {
                ["⌘P", "⌘B", "⌘S"]
            } else {
                ["Ctrl+P", "Ctrl+B", "Ctrl+S"]
            })
        {
            assert_eq!(item.hint.as_deref(), Some(key));
        }
    }
    pub(in crate::command) fn then_emoji_is_selected(&self) {
        rows(&self.now, &[("Search Emoji", "search.svg")]);
        current(&self.now, "Search Emoji");
    }
    pub(in crate::command) fn then_emoji_checked(&self) {
        self.then_suggestions_are_visible();
        let checked: Vec<_> = self
            .now
            .items
            .iter()
            .filter(|item| item.checked)
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(checked, ["Search Emoji"]);
        assert_eq!(self.now.items[2].enabled, Some(false));
    }
    pub(in crate::command) fn then_dialog_focused(&self) {
        assert!(self.now.search_focused);
        assert_eq!(self.now.title.as_deref(), Some("Commands"));
        assert_eq!(self.now.count.as_deref(), Some("6 matches"));
        let hints = self.now.hints.as_deref().expect("Read key hints");
        assert_eq!(
            hints.split_whitespace().collect::<Vec<_>>(),
            if cfg!(target_os = "macos") {
                ["↑", "↓", "Navigate", "⏎", "Select", "⎋", "Close"]
            } else {
                ["Up", "Down", "Navigate", "Enter", "Select", "Esc", "Close"]
            }
        );
    }
    pub(in crate::command) fn then_empty_menu(&self) {
        assert_eq!(self.now.query.as_deref(), Some(""));
        assert_eq!(
            self.now.placeholder.as_deref(),
            Some("Type a command or search...")
        );
        assert_eq!(self.now.count.as_deref(), Some("6 matches"));
    }
    pub(in crate::command) fn then_calculator_only(&self) {
        rows(&self.now, &[("Calculator", "frame.svg")]);
        assert_eq!(self.now.items[0].enabled, Some(false));
        assert_eq!(self.now.count.as_deref(), Some("1 matches"));
    }
    pub(in crate::command) fn then_disabled_retains_result(&self) {
        self.then_calculator_only();
        result(&self.before, "section 0, row 0");
        self.then_first_result();
    }
    pub(in crate::command) fn then_calendar_closes_menu(&self) {
        current(&self.before, "Calendar");
        assert!(self.now.title.is_none() && self.now.height.is_none());
        self.then_first_result();
    }
    pub(in crate::command) fn then_confirmation_survives(&self) {
        result(&self.before, "section 0, row 0");
        self.then_first_result();
        assert!(self.now.title.is_none() && self.now.height.is_none());
    }
    pub(in crate::command) fn then_first_result(&self) {
        result(&self.now, "section 0, row 0");
    }
    pub(in crate::command) fn then_second_result(&self) {
        result(&self.now, "section 0, row 1");
    }
    pub(in crate::command) fn then_three_actions(&self) {
        rows(
            &self.now,
            &[
                ("New File", "plus.svg"),
                ("Duplicate", "copy.svg"),
                ("Move to Trash", "delete.svg"),
            ],
        );
        assert!(self.now.query.is_none());
        current(&self.now, "New File");
    }
    pub(in crate::command) fn then_duplicate_is_current(&self) {
        current(&self.before, "New File");
        current(&self.now, "Duplicate");
        assert_eq!(self.now.focused_action.as_deref(), Some("Duplicate"));
        assert!(self.now.query.is_none());
        result(&self.before, "section 0, row 0");
        self.then_first_result();
    }
    pub(in crate::command) fn then_globe_stays_visible(&self) {
        current(&self.before, "Home");
        current(&self.now, "Globe");
        let globe = self.now.items.last().expect("Read final row");
        assert!(
            globe.visible
                && !self
                    .before
                    .items
                    .last()
                    .expect("Read initial row positions")
                    .visible,
            "Globe {:?} -> {:?}, list {:?} -> {:?}, offset {:?} -> {:?}",
            self.before.items.last().and_then(|row| row.edges),
            globe.edges,
            self.before.list_edges,
            self.now.list_edges,
            self.before.list_offset,
            self.now.list_offset
        );
        assert_eq!(self.before.list_edges, self.now.list_edges);
        assert_eq!(self.before.outer_offset, self.now.outer_offset);
        assert!(
            self.now.list_offset.expect("Read final offset")
                < self.before.list_offset.expect("Read initial offset")
        );
        assert!(self.now.page_top.is_some());
        assert_eq!(self.now.page_top, self.before.page_top);
    }
    pub(in crate::command) fn then_four_groups(&self) {
        assert_eq!(
            self.now.groups,
            ["Navigation", "Actions", "Account", "Tools"]
        );
        rows(
            &self.now,
            &[
                ("Home", "layout-dashboard.svg"),
                ("Inbox", "inbox.svg"),
                ("Documents", "file.svg"),
                ("Folders", "folder.svg"),
                ("New File", "plus.svg"),
                ("Copy", "copy.svg"),
                ("Delete", "delete.svg"),
                ("Profile", "user.svg"),
                ("Notifications", "bell.svg"),
                ("Help & Support", "info.svg"),
                ("Palette", "palette.svg"),
                ("Terminal", "square-terminal.svg"),
                ("Globe", "globe.svg"),
            ],
        );
    }
    pub(in crate::command) fn then_two_intrinsic_heights(&self) {
        current(&self.before, "Compact custom row");
        current(&self.now, "Expanded custom row");
        let [small, big] = self.now.items.as_slice() else {
            panic!("Read two custom rows")
        };
        assert!(small.visible && big.visible && small.height > 0. && small.height < big.height);
        assert_eq!(
            big.detail.as_deref(),
            Some("Its extra detail gives this row a different height.")
        );
    }
}
impl<D> Steps<D> {
    pub(in crate::command) fn then_section_one_row_zero(&self) {
        result(&self.now, "section 1, row 0");
    }
    pub(in crate::command) fn then_section_one_row_one(&self) {
        result(&self.now, "section 1, row 1");
    }
    pub(in crate::command) fn then_section_one_row_two(&self) {
        result(&self.now, "section 1, row 2");
    }
    pub(in crate::command) fn then_documents(&self) {
        result(&self.now, "section 0, row 2");
    }
    pub(in crate::command) fn then_folders(&self) {
        result(&self.now, "section 0, row 3");
    }
    pub(in crate::command) fn then_query_shortens(&self) {
        assert_eq!(self.before.query.as_deref(), Some("ho"));
        assert_eq!(self.now.query.as_deref(), Some("h"));
        assert!(self.now.page.last.is_none());
    }
    pub(in crate::command) fn then_calendar_focused(&self) {
        assert_eq!(self.now.query.as_deref(), Some(""));
        assert_eq!(self.now.focused_action.as_deref(), Some("Calendar"));
    }
    pub(in crate::command) fn then_pending_closed(&self) {
        assert!(self.now.height.is_none());
        result(&self.now, "section 0, row 0");
    }
}
fn editor(read: &Reading, focused: bool) {
    let field = read.field.as_ref().expect("Read search field and icon");
    assert_eq!(read.search_focused, focused);
    let color = if read.page.dark {
        0xfafa_faff
    } else {
        0x0a0a_0aff
    };
    let marks = field
        .marks
        .iter()
        .filter(|m| m.ink == color && (m.width - 1.).abs() < 0.1)
        .collect::<Vec<_>>();
    assert_eq!(marks.len(), usize::from(focused), "{field:?}");
    if focused {
        let caret = marks[0];
        assert!(
            (caret.height - 14.).abs() <= 1. && caret.center_error.abs() <= 1.,
            "{caret:?}"
        );
        if read.query.as_deref().is_some_and(|s| !s.is_empty()) {
            assert!(caret.inset > 2. && caret.text_gap.abs() <= 3., "{caret:?}");
        } else {
            assert!(caret.inset.abs() <= 2., "{caret:?}");
        }
    }
    assert!((field.height - 32.).abs() <= 1., "{field:?}");
    assert!(
        field.icon_size.iter().all(|v| (*v - 16.).abs() <= 1.),
        "{field:?}"
    );
    assert!(field.center_error.abs() <= 2., "{field:?}");
    assert!(
        field.text_center_error.is_some_and(|v| v.abs() <= 2.),
        "{field:?}"
    );
    assert!(
        field.borders.iter().flatten().all(|width| *width == 0.),
        "{field:?}"
    );
    assert!(field.shadows.iter().all(|alpha| *alpha == 0.), "{field:?}");
}
impl<D> Steps<D> {
    pub(in crate::command) fn then_idle_editor(&self) {
        editor(&self.now, false);
    }
    pub(in crate::command) fn then_typed_editor(&self) {
        editor(&self.before, true);
        editor(&self.now, true);
        assert_eq!(self.now.query.as_deref(), Some("smile"));
    }
    pub(in crate::command) fn then_dialog_dismissed(&self) {
        assert!(self.now.title.is_none() && self.now.height.is_none());
        assert!(!self.now.search_focused);
        assert!(self.now.field.is_none());
        assert_eq!(self.now.page.last, self.before.page.last);
    }
    pub(in crate::command) fn then_open_editor(&self) {
        editor(&self.now, true);
    }
}
