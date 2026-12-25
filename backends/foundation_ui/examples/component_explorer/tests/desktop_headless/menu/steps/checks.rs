//! Compare saved menu values with the approved examples.
use super::{Page, Steps};
use crate::menu::protocol::{Item, Panel, Side};
pub(super) fn labels(panel: &Panel) -> Vec<&str> {
    panel.rows.iter().map(|r| r.name.as_str()).collect()
}
pub(super) fn row<'a>(panel: &'a Panel, label: &str) -> &'a Item {
    panel
        .rows
        .iter()
        .find(|r| r.name == label)
        .unwrap_or_else(|| panic!("Missing {label} in {:?}", labels(panel)))
}
pub(super) fn root(p: &Page) -> &Panel {
    p.panels.first().expect("Read the open menu")
}
fn report(p: &Page, expected: &str) {
    assert_eq!(p.report.as_deref(), Some(expected));
}
fn done(p: &Page, expected: &str) {
    report(p, expected);
    assert_eq!(p.panels.len(), 0);
}
fn checks(p: &Page, state: &str, side: Option<Side>) {
    report(p, &format!("You have used check at side: {state}"));
    let panel = root(p);
    let option = row(panel, &format!("Check Side {state}"));
    let custom = panel
        .rows
        .iter()
        .find(|r| r.detail == "checked")
        .expect("Read the custom check");
    assert_eq!(option.mark, side);
    assert_eq!(custom.mark, side);
}
fn measured(actual: [f32; 4], expected: [f32; 4]) {
    for (a, b) in actual.into_iter().zip(expected) {
        assert!((a - b).abs() <= 2., "{actual:?} expected {expected:?}");
    }
}
const MENU_BAR_HEIGHT: f32 = 32.;

impl<D> Steps<D> {
    pub(in crate::menu) fn then_sections(&self) {
        let p = &self.now;
        assert_eq!(p.report.as_deref(), Some(""));
        assert_eq!(p.sections.len(), 3);
        for ((title, _, rect), (label, y, h)) in p.sections.iter().zip([
            ("Popup Menu", 203., 66.),
            ("Context Menu", 368., 311.),
            ("Scrollable", 778., 66.),
        ]) {
            assert_eq!(title, label);
            measured(*rect, [271., y + MENU_BAR_HEIGHT, 854., h]);
        }
        for ((title, rect), (label, x, y, width)) in p.triggers.iter().zip([
            ("Edit", 584., 220., 47.),
            ("Destructive Actions", 647., 220., 149.),
            ("Scrollable Menu (100 items)", 494., 795., 203.),
            ("Scrollable Menu (5 items)", 713., 795., 188.),
        ]) {
            assert_eq!(title, label);
            measured(*rect, [x, y + MENU_BAR_HEIGHT, width, 32.]);
        }
        for ((title, rect), (label, y, h)) in p.regions.iter().zip([
            ("Right click to open ContextMenu", 385., 85.),
            ("Here is another area with context menu.", 486., 80.),
            ("ContextMenu area 1", 582., 80.),
        ]) {
            assert_eq!(title, label);
            measured(*rect, [378., y + MENU_BAR_HEIGHT, 640., h]);
        }
        assert_eq!(
            p.hint,
            "You can right click anywhere in this area to open the context menu."
        );
    }
    pub(in crate::menu) fn then_titles(&self) {
        let p = &self.now;
        assert_eq!(p.title, "Menu");
        assert_eq!(p.description, "Popup menu and context menu");
        assert_eq!(p.sections.iter().map(|(t,d,_)|(t.as_str(),d.as_str())).collect::<Vec<_>>(),[
 ("Popup Menu","Supports actions, links, checks, icons, destructive items, custom rows, and nested menus."),
 ("Context Menu","Different regions can provide their own right-click actions."),
 ("Scrollable","Long menus constrain their height while short menus stay compact.")]);
    }
    pub(in crate::menu) fn then_copied(&self) {
        done(&self.now, "You have clicked copy");
    }
    pub(in crate::menu) fn then_cut(&self) {
        done(&self.now, "You have clicked cut");
    }
    pub(in crate::menu) fn then_pasted(&self) {
        done(&self.now, "You have clicked paste");
    }
    pub(in crate::menu) fn then_handled(&self) {
        done(&self.now, "You have clicked Handle Click");
    }
    pub(in crate::menu) fn then_custom(&self) {
        done(&self.now, "You have clicked on custom element");
    }
    pub(in crate::menu) fn then_leaf(&self) {
        done(&self.now, "You have clicked info: 2");
    }
    pub(in crate::menu) fn then_renamed(&self) {
        done(&self.now, "You have clicked Rename");
    }
    pub(in crate::menu) fn then_duplicate(&self) {
        done(&self.now, "You have clicked info: 99");
    }
    pub(in crate::menu) fn then_search(&self) {
        report(&self.now, "You have clicked search all");
    }
    pub(in crate::menu) fn then_unchanged(&self) {
        report(&self.before, "You have clicked Rename");
        assert_eq!(self.now.report, self.before.report);
    }
    pub(in crate::menu) fn then_shared(&self) {
        report(&self.now, "You have used check at side: Some(Left)");
        assert_eq!(
            row(root(&self.now), "Check Side Some(Left)").mark,
            Some(Side::Left)
        );
    }
    pub(in crate::menu) fn then_trigger_keeps_focus(&self) {
        assert!(self.before.edit_focused, "Toggle must return focus to Edit");
        assert!(self.now.edit_focused, "The shortcut must keep Edit focused");
    }
    pub(in crate::menu) fn then_left(&self) {
        checks(&self.now, "Some(Left)", Some(Side::Left));
    }
    pub(in crate::menu) fn then_right(&self) {
        checks(&self.now, "Some(Right)", Some(Side::Right));
    }
    pub(in crate::menu) fn then_none(&self) {
        checks(&self.now, "None", None);
    }
    pub(in crate::menu) fn then_exact(&self) {
        let p = &self.now;
        assert_eq!(p.selected, "Menu");
        assert_eq!(p.title, "Menu");
        assert_eq!(p.status, "Menu");
        assert_eq!(p.query, "menu");
        assert_eq!(p.sections[0].0, "Popup Menu");
    }
}
