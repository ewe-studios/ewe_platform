//! Compare the observed page with the gallery examples.
use super::super::protocol::{Face, Pair, Popup};
use super::{Page, SplitButtons, Steps};

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected} within one pixel, observed {actual}"
    );
}
fn closed(page: &Page) {
    assert!(
        page.menus.iter().all(Option::is_none),
        "Unexpected menu {:?}",
        page.menus
    );
}
fn result(page: &Page, expected: &str) {
    closed(page);
    assert_eq!(page.last, expected);
}
fn labels(page: &Page) {
    let headings = ["Basic split", "Inner button options", "Inherited styling"];
    let actions = ["Export", "Save", "Open latest"];
    for ((pair, title), action) in page.pairs.iter().zip(headings).zip(actions) {
        assert_eq!(pair.heading.text, title);
        assert_eq!(pair.primary.text, action);
        assert!(pair.heading.top < pair.frame.top);
    }
}
fn shape(pair: &Pair, height: f32, icon: f32, padding: f32) {
    let Pair {
        primary,
        arrow,
        frame,
        caret,
        ..
    } = pair;
    assert_eq!(
        pair.icon.as_deref(),
        Some("/explorer-media/chevron-down.svg")
    );
    near(frame.height, height + 34.);
    near(primary.height, height);
    near(arrow.width, height);
    near(arrow.height, height);
    near(primary.top, frame.top + 17.);
    near(arrow.top, primary.top);
    near(primary.right, arrow.left);
    near(pair.midpoint, frame.center_x);
    near(caret.height, icon);
    near(caret.width, icon);
    near(caret.center_x, arrow.center_x);
    near(caret.center_y, arrow.center_y);
    assert_eq!(primary.padding, Some(padding));
}
fn presentation(page: &Page) {
    labels(page);
    let [export, save, recent] = &page.pairs;
    shape(export, 32., 16., 10.);
    shape(save, 32., 16., 10.);
    shape(recent, 24., 14., 8.);
    for pair in [export, save, recent] {
        near(pair.frame.width, 854.);
        near(pair.frame.left, export.frame.left);
        near(pair.frame.top, pair.heading.bottom + 12.);
        assert_eq!(pair.frame.border, [1.; 4]);
    }
    near(save.frame.top, export.frame.bottom + 80.);
    near(recent.frame.top, save.frame.bottom + 80.);
    for half in [&export.primary, &export.arrow] {
        assert_eq!(half.fill, Some(0x1717_17ff), "{half:?}");
    }
    for half in [&save.primary, &save.arrow] {
        assert_eq!(half.fill, Some(0xffff_ffff), "{half:?}");
        assert!(half.border.contains(&1.), "Missing outline {half:?}");
    }
    for half in [&recent.primary, &recent.arrow] {
        assert_eq!(half.fill, None, "Ghost treatment {half:?}");
        assert_eq!(half.border, [0.; 4]);
    }
}
fn commands<'a>(page: &'a Page, index: usize, expected: [&str; 2]) -> &'a Popup {
    assert_eq!(page.menus.iter().flatten().count(), 1);
    let menu = page.menus[index].as_ref().expect("Open the expected menu");
    assert_eq!(
        menu.items
            .iter()
            .map(|i| i.text.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    assert!(menu.items[0].top < menu.items[1].top);
    menu
}
fn export_menu(page: &Page) -> &Popup {
    commands(
        page,
        0,
        ["Export all rows (.csv)", "Download report (.pdf)"],
    )
}
fn save_menu(page: &Page) -> &Popup {
    commands(page, 1, ["Save as new file…", "Save as template…"])
}
fn recent_menu(page: &Page) -> &Popup {
    commands(page, 2, ["Quarterly Report.gpui", "Watchlist Layout.gpui"])
}
fn choices(options: &[(Face, Option<String>)], labels: &[&str], check: Option<usize>) {
    assert_eq!(options.len(), labels.len(), "{options:?}");
    for (i, ((item, mark), label)) in options.iter().zip(labels).enumerate() {
        assert_eq!(item.text, *label);
        assert_eq!(mark.as_deref(), (Some(i) == check).then_some("✓"));
        if i > 0 {
            assert!(options[i - 1].0.top < item.top);
        }
    }
}
fn options(page: &Page, shadow: bool) {
    choices(
        &page.settings,
        &["Disabled", "Loading", "Selected", "Compact", "Shadow"],
        shadow.then_some(4),
    );
}
fn popup_shadow(page: &Page) {
    let menu = export_menu(page);
    let arrow = &page.pairs[0].arrow;
    near(menu.frame.right, arrow.right);
    near(menu.frame.top, arrow.bottom + 4.);
    assert_eq!(menu.frame.fill, Some(0xffff_ffff));
    assert_eq!(menu.shadows.len(), 3, "{:?}", menu.shadows);
    for [down, blur, spread] in [[0., 0., 1.], [4., 3., -1.], [2., 2., -2.]] {
        assert!(
            menu.shadows.iter().any(|s| {
                (s[0] - down).abs() < 0.51
                    && (s[1] - blur).abs() < 0.01
                    && (s[2] - spread).abs() < 0.51
                    && (s[3] - 0.1).abs() < 0.01
            }),
            "Missing layer {down}, {blur}, {spread} in {:?}",
            menu.shadows
        );
    }
}
fn compare_shadow<D: SplitButtons>(steps: &Steps<D>, count: usize) {
    assert_eq!(steps.resting.len(), count);
    assert_eq!(steps.opened.len(), count);
    assert_eq!(steps.settings.len(), count);
    for i in 0..count {
        options(&steps.settings[i], i != 1);
        let page = &steps.resting[i];
        result(page, "Saved document");
        labels(page);
        assert_eq!(page.pairs, steps.resting[0].pairs);
        let open = &steps.opened[i];
        assert_eq!(open.last, "Saved document");
        popup_shadow(open);
        assert_eq!(open.menus, steps.opened[0].menus);
    }
}
impl<D: SplitButtons> Steps<D> {
    pub(in super::super) fn then_default_gallery(&self) {
        let p = &self.now;
        assert_eq!(p.size.text, "Size: Medium");
        assert_eq!(p.options.text, "Options");
        near(p.size.right, p.options.left);
        near(p.size.top, p.options.top);
        assert_eq!(p.prefix, "Last action:");
        result(p, "Nothing yet");
        labels(p);
    }
    pub(in super::super) fn then_current_view_exported(&self) {
        result(&self.now, "Exported current view");
    }
    pub(in super::super) fn then_csv_exported(&self) {
        export_menu(&self.before);
        result(&self.now, "Exported as CSV");
    }
    pub(in super::super) fn then_pdf_exported(&self) {
        export_menu(&self.before);
        result(&self.now, "Exported as PDF");
    }
    pub(in super::super) fn then_pdf_with_original_label(&self) {
        export_menu(&self.before);
        result(&self.now, "Exported as PDF");
        assert_eq!(self.now.pairs[0].primary.text, "Export");
    }
    pub(in super::super) fn then_document_saved(&self) {
        result(&self.now, "Saved document");
    }
    pub(in super::super) fn then_new_file_saved(&self) {
        save_menu(&self.before);
        result(&self.now, "Saved as a new file");
    }
    pub(in super::super) fn then_template_saved(&self) {
        save_menu(&self.before);
        result(&self.now, "Saved as a template");
    }
    pub(in super::super) fn then_latest_opened(&self) {
        result(&self.now, "Opened latest file");
    }
    pub(in super::super) fn then_report_opened(&self) {
        recent_menu(&self.before);
        result(&self.now, "Opened Quarterly Report.gpui");
    }
    pub(in super::super) fn then_watchlist_opened(&self) {
        recent_menu(&self.before);
        result(&self.now, "Opened Watchlist Layout.gpui");
    }
    pub(in super::super) fn then_disabled_export_unchanged(&self) {
        assert_eq!(self.now.pairs[0].arrow.enabled, Some(false));
        result(&self.now, "Nothing yet");
    }
    pub(in super::super) fn then_only_save_busy(&self) {
        let p = &self.now;
        assert_eq!(p.busy, [false, true, false]);
        assert_eq!(p.pairs[1].arrow.enabled, Some(true));
        for i in [0, 2] {
            assert_eq!(p.pairs[i].primary.enabled, Some(true));
            assert_eq!(p.pairs[i].arrow.enabled, Some(true));
        }
        result(p, "Nothing yet");
    }
    pub(in super::super) fn then_only_shadow_checked(&self) {
        options(&self.now, true);
    }
    pub(in super::super) fn then_shadow_change_keeps_faces(&self) {
        compare_shadow(self, 2);
        result(&self.now, "Saved document");
    }
    pub(in super::super) fn then_shadow_clear(&self) {
        compare_shadow(self, 2);
        options(&self.now, false);
        assert_eq!(self.now.last, "Saved document");
    }
    pub(in super::super) fn then_shadow_restored(&self) {
        compare_shadow(self, 3);
        options(&self.now, true);
        assert_eq!(self.now.last, "Saved document");
    }
    pub(in super::super) fn then_descriptions(&self) {
        assert_eq!(self.now.title, "DropdownButton");
        assert_eq!(
            self.now.description,
            "A button with an attached dropdown menu for additional options."
        );
        labels(&self.now);
    }
    pub(in super::super) fn then_three_treatments(&self) {
        presentation(&self.now);
    }
    pub(in super::super) fn then_save_commands(&self) {
        assert!(self.before.busy[1]);
        save_menu(&self.now);
    }
    pub(in super::super) fn then_save_tip(&self) {
        assert_eq!(self.now.tip.as_deref(), Some("Save the current document"));
    }
    pub(in super::super) fn then_export_commands(&self) {
        export_menu(&self.now);
        assert_eq!(self.now.last, "Nothing yet");
    }
    pub(in super::super) fn then_recent_closed(&self) {
        recent_menu(&self.before);
        result(&self.now, "Nothing yet");
    }
    pub(in super::super) fn then_export_closed(&self) {
        export_menu(&self.before);
        result(&self.now, "Nothing yet");
    }
    pub(in super::super) fn then_wider_controls(&self) {
        choices(
            &self.settings[0].sizes,
            &["XSmall", "Small", "Medium", "Large"],
            Some(2),
        );
        assert_eq!(self.now.size.text, "Size: Large");
        for i in [0, 1] {
            let pair = &self.now.pairs[i];
            assert!(pair.primary.width > self.before.pairs[i].primary.width);
            shape(pair, 32., 16., 12.);
        }
        assert_eq!(self.now.pairs[2], self.before.pairs[2]);
    }
    pub(in super::super) fn then_selected_controls(&self) {
        for (i, expected) in [true, false, true].into_iter().enumerate() {
            let p = &self.now.pairs[i];
            assert_eq!(p.primary.selected.unwrap_or_default(), expected);
            assert_eq!(p.arrow.selected.unwrap_or_default(), expected);
            assert_eq!(
                p.primary.fill != self.before.pairs[i].primary.fill,
                expected
            );
            assert_eq!(p.arrow.fill != self.before.pairs[i].arrow.fill, expected);
        }
    }
    pub(in super::super) fn then_compact_controls(&self) {
        for i in [0, 1] {
            let pair = &self.now.pairs[i];
            assert!(pair.primary.width < self.before.pairs[i].primary.width);
            shape(pair, 32., 16., 8.);
        }
        assert_eq!(self.now.pairs[2], self.before.pairs[2]);
    }
    pub(in super::super) fn then_all_disabled(&self) {
        for p in &self.now.pairs {
            assert_eq!(p.primary.enabled, Some(false));
            assert_eq!(p.arrow.enabled, Some(false));
        }
        assert_eq!(self.opened.len(), 3);
        assert_eq!(self.resting.len(), 3);
        for state in self.opened.iter().chain(&self.resting) {
            result(state, "Nothing yet");
        }
    }
    pub(in super::super) fn then_distinct_arrow(&self) {
        let pair = &self.now.pairs[0];
        assert_eq!(self.now.focus.as_deref(), Some("dropdown-export-arrow"));
        assert_eq!(pair.primary.text, "Export");
        assert!(pair.primary.width > pair.arrow.width);
        shape(pair, 32., 16., 10.);
        result(&self.now, "Nothing yet");
    }
    pub(in super::super) fn then_selected_gallery_entry(&self) {
        let p = &self.now;
        assert_eq!(self.before.alternative.as_deref(), Some("Button"));
        assert_eq!(p.highlighted, Some(true));
        assert_eq!(p.title, "DropdownButton");
        assert_eq!(p.status, "DropdownButton");
        assert_eq!(p.search, "button");
        labels(p);
    }

    pub(in super::super) fn then_selected_focus_returns(&self) {
        export_menu(&self.before);
        result(&self.now, "Nothing yet");
        assert_eq!(self.now.focus.as_deref(), Some("dropdown-export-arrow"));
        assert_eq!(self.now.pairs[0].primary.selected, Some(true));
    }
    pub(in super::super) fn then_shared_ghost(&self) {
        assert_eq!(self.before.ghost.fill, None);
        assert_eq!(self.resting.len(), 2);
        for state in self.resting.iter().chain([&self.now]) {
            assert_eq!(state.ghost.fill, Some(0xf5f5_f5ff), "{:?}", state.ghost);
            near(state.ghost.width, state.pairs[2].width);
        }
        recent_menu(&self.now);
        assert_eq!(self.now.last, "Nothing yet");
    }
}
