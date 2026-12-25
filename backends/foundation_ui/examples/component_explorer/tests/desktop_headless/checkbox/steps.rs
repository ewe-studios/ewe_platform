//! Compare recorded outcomes with the approved files, choices and Kit examples.
use super::{domain::*, driver::*};
use Choice::*;
pub(super) struct Steps {
    d: Driver,
    setting: Option<String>,
    contained: Option<[bool; 6]>,
    view: Option<Panel>,
    hit: Option<Hit>,
    preview: Option<PreviewState>,
    rows: Option<[Row; 4]>,
    layout: Option<Layout>,
    paint: Option<[Option<Paint>; 12]>,
}
const LABELS: [&str; 12] = [
    "Product updates",
    "Remember this device",
    "Select item",
    "All files",
    "README.md",
    "Cargo.toml",
    "main.rs",
    "Checked",
    "Unchecked",
    "Automatic updates",
    "Notify me when a new device signs in to my account",
    "Accept the terms",
];
const START: [bool; 12] = [
    false, true, false, false, true, false, false, true, false, false, false, false,
];
impl Steps {
    pub(super) async fn start(server: bool) -> Self {
        Self {
            d: Driver::open(server).await,
            setting: None,
            contained: None,
            view: None,
            hit: None,
            preview: None,
            rows: None,
            layout: None,
            paint: None,
        }
    }
    fn panel(&self) -> &Panel {
        self.view.as_ref().expect("Open example")
    }
    fn hit(&self) -> &Hit {
        self.hit.as_ref().expect("Send input")
    }
    fn capture(&mut self, h: Hit) {
        self.hit = Some(h);
        self.view = Some(self.d.panel());
    }
    pub(super) fn when_i_open_checkbox(&mut self) {
        let h = self.d.open_card();
        self.capture(h);
    }
    pub(super) fn given_checkbox_is_open(&mut self) {
        self.when_i_open_checkbox();
        self.then_initial_values();
    }
    pub(super) fn then_initial_values(&self) {
        let p = self.panel();
        assert!(self.hit().reachable);
        assert_eq!(p.title.as_deref(), Some("Checkbox"));
        assert_eq!(p.size.as_deref(), Some("Size: Medium"));
        self.selection(START, State::Mixed);
        self.then_no_link();
    }
    fn selection(&self, expected: [bool; 12], parent: State) {
        let p = self.panel();
        assert_eq!(p.checks.len(), 12, "{:?}", p.checks);
        for (i, v) in p.values.iter().enumerate() {
            let label = LABELS[i];
            let state = if i == All as usize {
                parent
            } else if expected[i] {
                State::Checked
            } else {
                State::Clear
            };
            let matching = p
                .checks
                .iter()
                .filter(|(n, _)| n == label)
                .map(|(_, s)| *s)
                .collect::<Vec<_>>();
            assert_eq!(matching, [Some(state)], "{label}, {:?}", p.checks);
            if i != All as usize || parent != State::Mixed {
                assert_eq!(v.checked, Some(expected[i]), "{label}");
            }
            assert_eq!(
                v.disabled,
                Some(matches!(CHOICES[i], Checked | Unchecked)),
                "{label}"
            );
            if i == Bare as usize {
                assert_eq!(v.label.as_deref().unwrap_or_default(), "");
            } else {
                assert_eq!(v.label.as_deref(), Some(label));
            }
        }
    }
    pub(super) fn when_i_activate(&mut self, c: Choice, a: Activation) {
        let h = self.d.activate(c, a);
        self.capture(h);
    }
    pub(super) fn when_i_resize(&mut self, w: Window) {
        self.d.resize(w);
    }
    pub(super) fn then_the_option_is_reachable(&self) {
        let h = self.hit();
        assert!(h.visible && h.reachable, "{h:?}");
    }
    pub(super) fn then_only_this_option_changed(&self, c: Choice) {
        let mut expected = START;
        expected[c as usize] = !expected[c as usize];
        assert!(self.hit().delivered);
        self.selection(expected, State::Mixed);
        self.then_no_link();
    }
    pub(super) fn then_the_files_are(&self, files: [bool; 3], parent: State) {
        let mut expected = START;
        expected[3] = parent == State::Checked;
        expected[4..7].copy_from_slice(&files);
        assert!(self.hit().delivered);
        self.selection(expected, parent);
        self.then_no_link();
    }
    pub(super) fn then_enter_is_refused(&self) {
        assert!(!self.hit().delivered);
    }
    pub(super) fn then_the_values_are_unchanged(&self) {
        self.selection(START, State::Mixed);
        self.then_no_link();
    }
    pub(super) fn when_i_tab_from_main(&mut self) {
        let h = self.d.next();
        self.capture(h);
    }
    pub(super) fn then_focus_skips_disabled(&self) {
        assert!(self.hit().delivered);
        assert_eq!(self.panel().focused, Some(Automatic));
    }
    pub(super) fn then_the_option_is_focused(&self, c: Choice) {
        assert_eq!(self.panel().focused, Some(c));
    }
    pub(super) fn when_i_follow_the_link(&mut self, keyboard: bool) {
        let h = self.d.link(keyboard);
        self.capture(h);
    }
    fn then_no_link(&self) {
        assert_eq!(self.panel().requests, Vec::<String>::new());
    }
    pub(super) fn then_terms_are_unchanged(&self, accepted: bool) {
        let mut values = START;
        values[Terms as usize] = accepted;
        self.selection(values, State::Mixed);
        assert_eq!(self.panel().requests, ["https://github.com"]);
    }
    pub(super) fn then_help_is_readable(&self) {
        assert_eq!(
            self.panel().help.as_deref(),
            Some("Download updates when the application is idle.")
        );
    }
    pub(super) fn then_terms_include_a_separate_link(&self) {
        let p = self.panel();
        assert_eq!(
            p.terms.each_ref().map(|v| v.as_deref()),
            [
                Some("Read the"),
                Some("terms of service"),
                Some("before continuing.")
            ]
        );
        assert_eq!(
            p.links
                .iter()
                .filter(|s| s.as_str() == "terms of service")
                .count(),
            1
        );
    }
    pub(super) fn when_i_open_size(&mut self) {
        self.hit = Some(self.d.open_sizes());
        self.rows = Some(self.d.menu());
    }
    pub(super) fn then_only_this_size_is_marked(&self, current: Size) {
        let mut previous = None;
        for (size, r) in SIZES.into_iter().zip(self.rows.as_ref().unwrap()) {
            assert_eq!(r.label, Some(format!("{size:?}")));
            assert_eq!(r.selected, Some(current == size));
            assert_eq!(r.symbol.as_deref(), (current == size).then_some("✓"));
            assert!(previous.is_none_or(|y| r.y > y));
            previous = Some(r.y);
        }
    }
    pub(super) fn when_i_choose(&mut self, size: Size) {
        let h = self.d.choose(size);
        self.capture(h);
    }
    pub(super) fn then_size_is(&self, size: Size) {
        assert!(self.hit().delivered);
        assert_eq!(self.panel().size, Some(format!("Size: {size:?}")));
        assert!(self.panel().closed);
    }
    pub(super) fn when_i_go_back(&mut self) {
        self.hit = Some(self.d.back());
        self.preview = Some(self.d.preview());
    }
    pub(super) fn given_the_preview_is_ready(&mut self) {
        self.preview = Some(self.d.preview());
    }
    pub(super) fn when_i_use_preview(&mut self, c: Preview, key: bool) {
        self.hit = Some(self.d.preview_action(c, key));
        self.preview = Some(self.d.preview());
    }
    pub(super) fn then_the_preview_shows(&self, notes: bool, count: usize) {
        let p = self.preview.as_ref().unwrap();
        assert_eq!(
            p.values,
            [Some(false), Some(notes), Some(false), Some(true)],
            "{p:?}"
        );
        assert_eq!(p.count, Some(format!("Checkbox activations: {count}")));
        assert_eq!(p.locked, Some(true));
        assert_eq!(
            p.mixed,
            Some(if notes { State::Mixed } else { State::Clear })
        );
    }
    pub(super) fn when_i_inspect_layout(&mut self) {
        self.layout = Some(self.d.layout());
    }
    pub(super) fn when_i_switch_theme(&mut self) {
        let h = self.d.theme();
        self.capture(h);
    }
    pub(super) fn when_i_inspect_the_marks(&mut self) {
        self.paint = Some(self.d.paint());
    }
    pub(super) fn then_the_copy_matches(&self) {
        let l = self.layout.as_ref().unwrap();
        let expected = [
            "Checkbox",
            "Select one or more independent options.",
            "Default",
            "Checked and unchecked options can be mixed freely.",
            "Without label",
            "The label can be supplied by surrounding content.",
            "Indeterminate",
            "A group checkbox shows a dash while only some items are checked.",
            "Disabled",
            "Both checked and unchecked values remain visible.",
            "Labels",
            "Labels can wrap and include supporting content.",
        ];
        assert_eq!(l.labels.len(), expected.len());
        let mut bottom = 0.;
        for (line, text) in l.labels.iter().zip(expected) {
            assert_eq!(line.0, text);
            assert!(
                line.1 >= bottom && line.2 > line.1 && line.3 > 0.,
                "{line:?}"
            );
            bottom = line.2;
        }
    }
    pub(super) fn then_layout_matches(&self, dark: bool) {
        let l = self.layout.as_ref().unwrap();
        assert_eq!(l.dark, dark);
        assert_eq!(
            l.frames,
            [
                (271., 271., 854., 51.),
                (271., 409., 854., 50.),
                (271., 546., 854., 126.),
                (271., 759., 854., 51.),
                (271., 897., 854., 180.)
            ],
            "{l:?}"
        );
        assert_eq!(l.gaps, [16., 24.]);
        assert_eq!(l.boxes[0].1, l.boxes[1].1);
        assert_eq!(l.boxes[7].1, l.boxes[8].1);
        assert!(l.disjoint);
        assert_eq!(l.folder, [(24., 8.); 3]);
        for i in 9..=11 {
            assert_eq!(l.boxes[i].2, 320.);
            assert_eq!(l.boxes[i].0, l.boxes[9].0);
        }
        assert!(l.boxes[10].3 >= 32.);
        assert_eq!(l.label_gaps, [20., 20.]);
        assert!(l.centers.iter().all(|gap| *gap <= 1.), "{l:?}");
    }
    pub(super) fn then_icons_match(&self, size: Size, dark: bool) {
        let (edge, icon) = match size {
            Size::XSmall => (12., 8.),
            Size::Small => (14., 10.),
            Size::Medium => (16., 12.),
            Size::Large => (18., 14.),
        };
        for (choice, reading) in CHOICES.into_iter().zip(self.paint.as_ref().unwrap()) {
            let p = reading
                .as_ref()
                .unwrap_or_else(|| panic!("Missing {choice:?}"));
            assert_eq!((p.side, p.height), (edge, edge), "{choice:?} {p:?}");
            assert_eq!(p.borders, [1.; 4]);
            assert!(p.corners.iter().all(|n| *n > 0. && *n <= 4.));
            let marked = matches!(choice, Remember | All | Readme | Checked);
            assert_eq!(p.icons.len(), usize::from(marked), "{choice:?} {p:?}");
            for (w, h, x, y) in &p.icons {
                assert_eq!((*w, *h), (icon, icon));
                assert!(*x <= 1. && *y <= 1., "{choice:?} {p:?}");
            }
            if marked && choice != Checked {
                assert_eq!(p.fill, Some(if dark { 0xfafa_faff } else { 0x1717_17ff }));
            }
        }
    }
}
impl Steps {
    pub(super) fn when_i_check_the_preview_list(&mut self) {
        self.d.filter_catalog();
        self.preview = Some(self.d.preview());
    }
    pub(super) fn then_both_preview_files_are_selected(&self) {
        let p = self.preview.as_ref().unwrap();
        assert_eq!(p.total.as_deref(), Some("Selected 2 of 2"));
        assert_eq!(p.values, [Some(true); 4]);
    }
    pub(super) fn then_the_preview_count_is(&self, total: &str) {
        assert_eq!(self.preview.as_ref().unwrap().total.as_deref(), Some(total));
    }
    pub(super) fn when_i_change_the_related_preference(&mut self) {
        self.setting = self.d.change_related_setting();
    }
    pub(super) fn then_settings_records_one_change(&self) {
        assert_eq!(self.setting.as_deref(), Some("Accepted changes: 1"));
    }
    pub(super) fn when_i_leave_settings(&mut self) {
        let hit = self.d.leave_settings();
        self.capture(hit);
    }
    pub(super) fn then_the_filter_and_focus_return(&self) {
        let p = self.preview.as_ref().unwrap();
        assert_eq!(p.search.as_deref(), Some("check"));
        assert!(p.card_focus);
    }
    pub(super) fn when_i_measure_the_options(&mut self) {
        self.contained = Some(self.d.options_inside_panel());
    }
    pub(super) fn then_each_option_fits(&self) {
        assert_eq!(self.contained, Some([true; 6]));
    }
}
impl Steps {
    pub(super) fn then_bare_and_cargo_are_checked(&self) {
        let mut expected = START;
        expected[Bare as usize] = true;
        expected[Cargo as usize] = true;
        self.selection(expected, State::Mixed);
    }
    pub(super) fn then_bare_size_is(&self, size: Size) {
        let s = match size {
            Size::XSmall => 12.,
            Size::Small => 14.,
            Size::Medium => 16.,
            Size::Large => 18.,
        };
        let p = self.paint.as_ref().unwrap()[Bare as usize]
            .as_ref()
            .unwrap();
        assert_eq!((p.side, p.height), (s, s));
    }
}
