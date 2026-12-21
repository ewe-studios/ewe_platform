use super::{
    dsl::{Editor, MARKS, SOURCE},
    protocol::{Panel, Tab, Tab::*},
};

impl<D: Panel> Editor<D> {
    pub fn layout(&mut self) {
        self.active(Code);
        self.document(Code, SOURCE);
        let mut previous = None;
        let field = self.0.bounds("content");
        for (name, label) in [
            ("code", "Code"),
            ("decorations", "Decorations"),
            ("completions", "Completions"),
            ("options", "Options"),
        ] {
            assert_eq!(self.0.label(name), label);
            let r = self.0.bounds(name);
            assert!(
                r.left < r.right && r.top < r.bottom && r.bottom < field.top,
                "{r:?} {field:?}"
            );
            if let Some((right, center)) = previous {
                assert!(
                    right <= r.left && r.top < center && center < r.bottom,
                    "{r:?}"
                );
            }
            previous = Some((r.right, f32::midpoint(r.top, r.bottom)));
        }
        let tabs = self.0.bounds("tabs");
        let options = self.0.bounds("options");
        assert!(
            tabs.right - tabs.left <= 421. && tabs.right <= options.left,
            "{tabs:?}"
        );
        assert!(
            (tabs.left - field.left).abs() <= 2. && (options.right - field.right).abs() <= 2.,
            "{field:?} {tabs:?} {options:?}"
        );
        assert!(field.bottom - field.top > 900., "{field:?}");
    }
    pub fn description(&mut self) {
        let tree = self.0.accessible();
        assert_eq!(
            tree.matches("Code editor with theme-aware syntax highlighting and folding.")
                .count(),
            1
        );
    }
    pub fn reference_bounds(&self) {
        // Bounds exclude the last edge. Pixel 1353 is the last painted row.
        // Allow two pixels for rounded image edges.
        for (name, expected) in [
            ("content", [271., 200., 1125., 1354.]),
            ("options", [1056., 158., 1125., 182.]),
        ] {
            let r = self.0.bounds(name);
            for (actual, target) in [r.left, r.top, r.right, r.bottom].into_iter().zip(expected) {
                assert!(
                    (actual - target).abs() <= 2.,
                    "{name} {r:?} expected {expected:?}"
                );
            }
        }
    }
    pub fn paste_progress(&mut self) {
        self.select(Code, SOURCE, "72");
        self.query("prefix", "84");
        self.0.key("all");
        assert_eq!(self.0.copy(), "84");
        self.tab(Code);
        self.0.focus(Code);
        self.0.key("paste");
        self.document(Code, &SOURCE.replacen("72", "84", 1));
        self.0.key("x");
        self.document(Code, &SOURCE.replacen("72", "84x", 1));
    }
    pub fn comment(&mut self) {
        self.select(Code, SOURCE, "Self { progress: 72. }");
        self.0.key("right");
        self.type_text(" // ready");
        self.document(Code, &SOURCE.replace("72. }", "72. } // ready"));
    }
    pub fn fold_function(&mut self) {
        self.select(Code, SOURCE, "new");
        self.0.key("right");
        let draft = self.0.draft(Code);
        assert_eq!(
            &draft.lines().collect::<Vec<_>>()[9..11],
            &["        Self { progress: 72. }", "    }"]
        );
        assert_eq!(self.0.toggle_fold(9), ("Expand line 9".to_owned(), true));
        self.document(Code, SOURCE);
        assert_eq!(self.0.toggle_fold(9), ("Fold line 9".to_owned(), false));
        self.document(Code, SOURCE);
        self.0.focus(Code);
        self.0.key("x");
        self.document(Code, &SOURCE.replacen("new()", "newx()", 1));
        self.0.key("undo");
        self.document(Code, SOURCE);
    }
    pub fn select_comment(&mut self) {
        self.comment();
        for _ in "// ready".chars() {
            self.0.key("shift-left");
        }
        assert_eq!(self.0.copy(), "// ready");
        self.0.key("backspace");
        self.document(Code, &SOURCE.replace("72. }", "72. } "));
        self.0.key("undo");
        self.document(Code, &SOURCE.replace("72. }", "72. } // ready"));
    }
    fn check_marks(&mut self) {
        let draft = self.0.draft(Decorations);
        let paint = self.0.paint();
        let at = |part: &str| self.0.position(draft.find(part).expect("Find marked text"));
        let green = [0, 201, 80];
        let red = [255, 44, 53];
        for (part, color) in [
            ("Italic", [243, 154, 0]),
            ("Underline", green),
            ("Fill:", red),
        ] {
            let (x, y) = at(part);
            for (alpha, left) in [(1., true), (0.6, false)] {
                let hits: Vec<_> = paint
                    .iter()
                    .filter(|p| {
                        p.rgb == color
                            && (p.alpha - alpha).abs() < 0.01
                            && (p.rect.left < x) == left
                    })
                    .collect();
                assert_eq!(hits.len(), 1, "{part} {alpha} {hits:?}");
                let r = &hits[0].rect;
                let center = f32::midpoint(r.top, r.bottom);
                let expected = if part == "Fill:" { y - 10. } else { y };
                assert!((center - expected).abs() < 2., "{part} {r:?} {expected}");
            }
        }
        for (part, color) in [("Added:", green), ("Removed:", red)] {
            let hits: Vec<_> = paint
                .iter()
                .filter(|p| p.rgb == color && (p.alpha - 0.12).abs() < 0.01)
                .collect();
            assert_eq!(
                hits.len(),
                usize::from(draft.contains(part)),
                "{part} {hits:?}"
            );
            if let Some(hit) = hits.first() {
                let (x, y) = at(part);
                assert!(
                    hit.rect.left < x
                        && hit.rect.right > x
                        && hit.rect.top <= y
                        && hit.rect.bottom >= y
                );
            }
        }
        // The renderer clips a solid outline into four strips.
        for (prefix, color, count) in [("Fill: ", [229; 3], 1), ("Frame: ", [37; 3], 4)] {
            let start = draft.find(prefix).unwrap() + prefix.len();
            let end = start + draft[start..].find('\n').unwrap();
            let (x, y) = self.0.position(start);
            let (right, _) = self.0.position(end);
            let hits: Vec<_> = paint
                .iter()
                .filter(|p| {
                    p.rgb == color
                        && p.rect.left >= x - 1.
                        && p.rect.right <= right + 1.
                        && p.rect.top >= y - 12.
                        && p.rect.bottom <= y + 12.
                })
                .collect();
            assert_eq!(hits.len(), count, "{prefix} {x} {right} {y} {hits:?}");
            assert!(hits
                .iter()
                .any(|p| (p.rect.left - x).abs() < 1. && (p.rect.right - right).abs() < 1.));
            if count == 4 {
                assert_eq!(
                    hits.iter()
                        .filter(|p| (p.rect.right - p.rect.left - 1.).abs() < 0.1)
                        .count(),
                    2
                );
                assert_eq!(
                    hits.iter()
                        .filter(|p| (p.rect.bottom - p.rect.top - 1.).abs() < 0.1)
                        .count(),
                    2
                );
            }
        }
    }
    pub fn shift_marked_rows(&mut self) {
        self.tab(Decorations);
        self.check_marks();
        self.select(Decorations, MARKS, "Decoration styles");
        self.0.key("left");
        self.0.key("enter");
        self.document(Decorations, &format!("\n{MARKS}"));
        self.check_marks();
        let draft = self.0.draft(Decorations);
        let lines: Vec<_> = draft.lines().collect();
        for (line, text) in [
            (4, "Italic adds emphasis."),
            (5, "Underline marks review text."),
            (7, "Fill: marks a tracked range."),
            (9, "Frame: outlines a tracked range."),
            (11, "Added: a line background and a gutter icon."),
            (12, "Removed: asked again on every frame."),
            (13, "Bookmark: a gutter icon alone."),
        ] {
            assert_eq!(lines[line - 1], text, "Line {line}");
        }
        self.0.key("undo");
        self.document(Decorations, MARKS);
        self.check_marks();
    }
    pub fn history(&mut self) {
        self.select(Code, SOURCE, "72");
        self.type_text("84");
        let changed = SOURCE.replacen("72", "84", 1);
        self.document(Code, &changed);
        self.option("font-size-20");
        self.0.focus(Code);
        self.0.key("undo");
        self.document(Code, SOURCE);
        self.menu_checks("font-default", "font-size-20", "highlight-prefix", false);
        self.0.focus(Code);
        self.0.key("redo");
        self.document(Code, &changed);
        self.0.key("undo");
        self.document(Code, SOURCE);
        self.0.key("x");
        self.document(Code, &SOURCE.replacen("72", "x72", 1));
    }
    pub fn selection(&mut self) {
        self.select(Code, SOURCE, "72");
        self.tab(Decorations);
        self.document(Decorations, MARKS);
        self.tab(Completions);
        self.document(Completions, "");
        self.tab(Code);
        self.document(Code, SOURCE);
        self.0.focus(Code);
        self.0.key("9");
        self.document(Code, &SOURCE.replacen("72", "9", 1));
    }
    pub fn decoration_edits(&mut self) {
        self.select(Code, SOURCE, "72");
        self.type_text("84");
        self.tab(Decorations);
        self.select(Decorations, MARKS, "Added:");
        self.0.key("left");
        self.0.key("enter");
        let shifted = MARKS.replace("Added:", "\nAdded:");
        self.document(Decorations, &shifted);
        self.check_marks();
        self.select(Decorations, &shifted, "Added:");
        self.0.key("backspace");
        self.document(Decorations, &shifted.replace("Added:", ""));
        self.check_marks();
        self.tab(Code);
        self.document(Code, &SOURCE.replacen("72", "84", 1));
    }
    pub fn readonly(&mut self, tab: Tab) {
        let (text, part) = match tab {
            Code => (SOURCE, "72"),
            Decorations => {
                self.tab(tab);
                (MARKS, "Color")
            }
            Completions => {
                self.query("prefix", "fl");
                self.0.key("escape");
                ("fl", "fl")
            }
        };
        self.option("readonly");
        self.menu_checks("font-default", "font-size-13", "highlight-prefix", true);
        self.select(tab, text, part);
        self.0.key("9");
        self.document(tab, text);
        self.option("readonly");
        self.menu_checks("font-default", "font-size-13", "highlight-prefix", false);
        self.select(tab, text, part);
        self.0.key("9");
        self.document(tab, &text.replacen(part, "9", 1));
    }
    pub fn fonts(&mut self) {
        self.select(Code, SOURCE, "72");
        for family in ["font-menlo", "font-consolas", "font-monaco", "font-default"] {
            self.option(family);
            self.menu_checks(family, "font-size-13", "highlight-prefix", false);
            self.document(Code, SOURCE);
            self.0.focus(Code);
            self.0.key("9");
            self.document(Code, &SOURCE.replacen("72", "9", 1));
            self.0.key("undo");
            self.select(Code, SOURCE, "72");
        }
        for size in [
            "font-size-11",
            "font-size-20",
            "font-size-16",
            "font-size-13",
        ] {
            self.option(size);
            self.menu_checks("font-default", size, "highlight-prefix", false);
            self.document(Code, SOURCE);
        }
    }
    pub fn clipboard(&mut self) {
        self.select(Code, SOURCE, "ProjectOverview");
        self.tab(Completions);
        self.0.focus(Completions);
        self.0.key("paste");
        self.document(Completions, "ProjectOverview");
    }
    pub fn indentation(&mut self) {
        self.select(Code, SOURCE, "Self { progress: 72. }");
        self.0.key("left");
        self.0.key("tab");
        self.document(
            Code,
            &SOURCE.replace("Self { progress", "    Self { progress"),
        );
        self.0.key("shift-tab");
        self.document(Code, SOURCE);
    }
    pub fn caret(&mut self) {
        self.select(Code, SOURCE, "72");
        self.0.key("left");
        self.0.key("right");
        self.document(Code, SOURCE);
        self.0.key("x");
        self.document(Code, &SOURCE.replacen("72", "7x2", 1));
    }
    pub fn find(&mut self) {
        self.0.focus(Code);
        self.0.key("find");
        self.type_text("Open tasks");
        self.0.key("enter");
        self.0.key("escape");
        self.document(Code, SOURCE);
        assert_eq!(self.0.copy(), "Open tasks");
        self.type_text("Remaining tasks");
        self.document(Code, &SOURCE.replace("Open tasks", "Remaining tasks"));
    }
    pub fn change_mode(&mut self) {
        self.query("prefix", "fl");
        self.matches(&["flag"]);
        self.option("highlight-characters");
        self.document(Completions, "fl");
        self.matches(&["flag", "profile", "file_loader", "fallback"]);
    }
    pub fn cancel(&mut self) {
        self.query("prefix", "fl");
        self.matches(&["flag"]);
        self.0.key("escape");
        self.matches(&[]);
        self.document(Completions, "fl");
    }
    pub fn unmatched(&mut self) {
        self.query("prefix", "fl");
        self.matches(&["flag"]);
        self.type_text("zzz");
        self.matches(&[]);
        self.document(Completions, "flzzz");
        self.0.key("enter");
        assert!(matches!(
            self.0.draft(Completions).as_str(),
            "flzzz" | "flzzz\n"
        ));
        self.matches(&[]);
    }
    pub fn accept(&mut self, keys: &[&str], word: &str) {
        if word == "flag" {
            self.query("prefix", "fl");
            self.matches(&["flag"]);
        } else {
            self.query("contains", "log");
            self.matches(&["dialog_log", "catalog"]);
        }
        for key in keys {
            self.0.key(key);
            self.document(Completions, "log");
        }
        if keys.is_empty() && word == "catalog" {
            self.0.click_word(word);
        } else {
            self.0.key("enter");
        }
        self.document(Completions, word);
        self.matches(&[]);
        self.0.key("x");
        self.document(Completions, &format!("{word}x"));
    }
}

pub(super) fn exact_menu(labels: &[String]) {
    assert_eq!(
        labels,
        [
            "Readonly",
            "Font family",
            "Theme default",
            "Menlo",
            "Consolas",
            "Monaco",
            "Font size",
            "11",
            "13",
            "16",
            "20",
            "Completion highlight",
            "Prefix",
            "Contains",
            "Characters"
        ]
    );
}
