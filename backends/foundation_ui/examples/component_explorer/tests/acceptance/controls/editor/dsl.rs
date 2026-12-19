use super::protocol::{Panel, Tab, Tab::*};
pub(super) const SOURCE: &str = include_str!("code.txt");
pub(super) const MARKS: &str = include_str!("decorations.txt");
pub(super) struct Editor<D>(pub D);
impl<D: Panel> Editor<D> {
    pub fn document(&self, tab: Tab, text: &str) {
        assert_eq!(self.0.draft(tab), text, "{tab:?}");
    }
    pub fn tab(&mut self, tab: Tab) {
        self.0.activate(match tab {
            Code => "code",
            Decorations => "decorations",
            Completions => "completions",
        });
        self.active(tab);
    }
    pub fn active(&self, tab: Tab) {
        for (name, t) in [
            ("code", Code),
            ("decorations", Decorations),
            ("completions", Completions),
        ] {
            assert_eq!(self.0.checked(name), Some(tab == t), "{name}");
        }
    }
    pub fn option(&mut self, item: &str) {
        self.0.activate("options");
        self.0.activate(item);
    }
    pub fn type_text(&mut self, text: &str) {
        for ch in text.chars() {
            self.0.key(&ch.to_string());
        }
    }
    pub fn select(&mut self, tab: Tab, text: &str, part: &str) {
        self.document(tab, text);
        self.0.focus(tab);
        self.0.key("all");
        self.0.key("left");
        let start = text.find(part).expect("Locate selection");
        for _ in 0..start {
            self.0.key("right");
        }
        for _ in part.chars() {
            self.0.key("shift-right");
        }
        assert_eq!(self.0.copy(), part);
    }
    pub fn query(&mut self, mode: &str, text: &str) {
        self.tab(Completions);
        self.document(Completions, "");
        if mode != "prefix" {
            self.option(&format!("highlight-{mode}"));
        }
        self.0.focus(Completions);
        self.type_text(text);
        self.document(Completions, text);
    }
    pub fn matches(&mut self, expected: &[&str]) {
        let rows = self.0.suggestions();
        assert_eq!(
            rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
            expected
        );
        for (_, r) in &rows {
            assert!(r.left < r.right && r.top < r.bottom, "{r:?}");
        }
        for pair in rows.windows(2) {
            assert!(pair[0].1.bottom <= pair[1].1.top, "{pair:?}");
        }
    }
    pub fn menu_checks(&mut self, family: &str, size: &str, mode: &str, readonly: bool) {
        self.0.activate("options");
        for (item, label) in [
            ("readonly", "Readonly"),
            ("font-default", "Theme default"),
            ("font-menlo", "Menlo"),
            ("font-consolas", "Consolas"),
            ("font-monaco", "Monaco"),
            ("font-size-11", "11"),
            ("font-size-13", "13"),
            ("font-size-16", "16"),
            ("font-size-20", "20"),
            ("highlight-prefix", "Prefix"),
            ("highlight-contains", "Contains"),
            ("highlight-characters", "Characters"),
        ] {
            assert_eq!(self.0.label(item), label);
            assert_eq!(
                self.0.checked(item),
                Some([family, size, mode].contains(&item) || (readonly && item == "readonly")),
                "{item}"
            );
        }
        self.0.activate("options");
    }
}
