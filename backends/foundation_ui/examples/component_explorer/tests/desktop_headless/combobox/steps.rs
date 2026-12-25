//! Compare saved gallery observations to the approved examples.
use super::{
    driver::{Gallery, Page, Reading},
    protocol::{
        Key,
        Picker::{self, *},
        Rect, Report, SurfaceFrame,
    },
    sections::SECTIONS,
};

pub(super) struct Steps {
    gallery: Gallery,
    page: Page,
    original_header: Option<(f32, f32)>,
    opening: Option<[SurfaceFrame; 3]>,
    settled: Option<SurfaceFrame>,
    selection: Option<super::driver::FoodSelection>,
    food: Option<Vec<String>>,
}
const FRAMEWORKS: &[&str] = &["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
const MANY: &[&str] = &[
    "React", "Nextjs", "Angular", "VueJS", "Django", "Astro", "Remix", "Svelte", "SolidJS", "Qwik",
];
const FOOD: &[&str] = &[
    "Apples", "Bananas", "Cherries", "Carrots", "Broccoli", "Spinach", "Tea", "Coffee", "Juice",
];
const SCHOOLS: &[&str] = &["Harvard University", "MIT", "Stanford", "Cambridge"];
const INDUSTRIES: &[&str] = &[
    "Information Technology",
    "Healthcare",
    "Finance",
    "Education",
    "Entertainment",
];

const MENU_BAR_HEIGHT: f32 = 32.;

impl Steps {
    pub(super) fn new(gallery: Gallery) -> Self {
        Self {
            gallery,
            page: Page::default(),
            original_header: None,
            opening: None,
            settled: None,
            selection: None,
            food: None,
        }
    }
    fn capture(&mut self) {
        self.page = self.gallery.observe_page();
    }
    fn rect(item: &Reading) -> Rect {
        let r = item.bounds();
        assert!(r.w > 0. && r.h > 0., "{item:?}");
        r
    }
    fn read(item: &Reading, value: &str) {
        Self::rect(item);
        assert_eq!(item.text.as_deref(), Some(value), "{item:?}");
    }
    fn absent(item: &Reading) {
        assert!(item.area.is_none(), "Unexpected {item:?}");
    }
    fn icon(item: &Reading, file: &str) {
        Self::rect(item);
        assert_eq!(item.symbol.as_deref(), Some(file), "{item:?}");
    }
    fn above(a: &Reading, b: &Reading) {
        Self::rect(a);
        Self::rect(b);
        assert!(a.above(b), "{a:?} above {b:?}");
    }
    fn before(a: &Reading, b: &Reading) {
        Self::rect(a);
        Self::rect(b);
        assert!(a.leads(b), "{a:?} before {b:?}");
    }
    fn rows(&self, p: Picker, names: &[&str], checked: &[usize], disabled: &[usize]) {
        let choices = &self.page.sections[&p].choices;
        assert_eq!(choices.len(), names.len(), "{p:?}");
        for (i, (choice, label)) in choices.iter().zip(names).enumerate() {
            Self::read(&choice.label, label);
            if i > 0 {
                let previous = &choices[i - 1].entry;
                Self::above(previous, &choice.entry);
                if p != Groups {
                    assert_eq!(previous.pitch_to(&choice.entry), 31., "{p:?} {label}");
                }
            }
            assert_eq!(choice.checked, Some(checked.contains(&i)), "{p:?} {label}");
            assert_eq!(
                choice.unavailable,
                Some(disabled.contains(&i)),
                "{p:?} {label}"
            );
        }
    }
    fn report(&self, r: Report, labels: &[&str]) {
        let name = match r {
            Report::Basic => "basic",
            Report::Grouped => "grouped",
            Report::Badges => "multi_badges",
            Report::Count => "multi_count",
        };
        Self::read(&self.page.reports[&r], &format!("{name}: {labels:?}"));
    }

    pub(super) fn given_the_card_is_visible(&mut self) {
        assert!(self.gallery.reveal_card());
    }
    pub(super) fn when_i_open_the_combobox_card(&mut self) {
        assert!(self.gallery.open_card());
        self.capture();
    }
    pub(super) fn then_the_gallery_is_complete(&self) {
        Self::read(self.page.title(), "Combobox");
        assert_eq!(
            self.page.frames,
            SECTIONS
                .iter()
                .map(|entry| Some(entry.0))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            self.page.lines,
            [
                Report::Basic,
                Report::Grouped,
                Report::Badges,
                Report::Count
            ]
            .map(Some)
        );
    }
    pub(super) fn then_empty_search_stays_active(&self) {
        assert_eq!(self.page.error, None);
        self.then_search_has_focus(Footer);
        self.then_empty_schools();
        self.then_university_trigger("Harvard University");
        self.then_reports_align();
        self.report(Report::Badges, &["React", "Angular"]);
        self.report(Report::Count, &MANY[..6]);
    }
    pub(super) fn then_list_is_above_trigger(&self) {
        assert_eq!(self.gallery.upper_gap(), Some(6.));
    }
    pub(super) fn given_combobox_is_open(&mut self) {
        self.given_the_card_is_visible();
        self.when_i_open_the_combobox_card();
        Self::read(self.page.title(), "Combobox");
    }
    pub(super) fn when_i_open(&mut self, p: Picker) {
        assert!(self.gallery.show_choices(p));
        self.capture();
        if p == Default {
            self.settled = Some(self.gallery.popup_frame());
        }
    }
    pub(super) fn when_i_click_the_background(&mut self) {
        assert!(self.gallery.click_background());
        self.capture();
    }
    pub(super) fn when_i_click_the_trigger(&mut self, p: Picker) {
        assert!(self.gallery.show_choices(p));
        self.capture();
    }
    pub(super) fn then_the_search_precedes_the_choices(&self, p: Picker) {
        let section = &self.page.sections[&p];
        Self::read(&section.prompt, "Search…");
        Self::above(&section.search, &section.choices[0].entry);
    }
    pub(super) fn when_i_add_the_university(&mut self) {
        assert!(self.gallery.add_university());
        self.capture();
    }
    pub(super) fn when_i_remove_the_first_badge(&mut self) {
        assert!(self.gallery.remove_badge());
        self.capture();
    }
    pub(super) fn when_i_press(&mut self, key: Key) {
        self.gallery.key(key);
        self.capture();
    }
    pub(super) fn when_i_search(&mut self, q: &str) {
        self.gallery.type_query(q);
        self.capture();
    }
    pub(super) fn then_query_is(&self, p: Picker, q: &str) {
        assert_eq!(self.page.sections[&p].query.as_deref(), Some(q));
    }
    pub(super) fn when_i_choose(&mut self, p: Picker, label: &str) {
        assert!(self.gallery.choose(p, label));
        self.capture();
    }
    pub(super) fn when_i_open_from_keyboard(&mut self, p: Picker) {
        assert!(self.gallery.open_by_keyboard(p));
        self.capture();
    }
    pub(super) fn then_search_has_focus(&self, p: Picker) {
        assert!(
            self.page.sections[&p].search_focused,
            "Search should have focus in {p:?}"
        );
    }
    pub(super) fn given_header_position(&mut self) {
        self.original_header = Some(Self::rect(self.page.title()).center());
    }
    pub(super) fn when_i_scroll_to_the_lower_examples(&mut self) {
        self.gallery.scroll_one_page();
        self.capture();
    }
    pub(super) fn then_lower_examples_match(&self) {
        assert_eq!(
            Some(Self::rect(self.page.title()).center()),
            self.original_header
        );
        for (p, y) in [
            (Badges, 226.),
            (Maximum, 383.),
            (Pinned, 540.),
            (Rich, 697.),
            (Overflow, 854.),
            (Count, 1011.),
            (Values, 1168.),
        ] {
            let frame = Self::rect(&self.page.sections[&p].frame);
            assert_eq!(
                (frame.x, frame.y, frame.right()),
                (271., y + MENU_BAR_HEIGHT, 1125.),
                "{p:?}"
            );
            if !matches!(p, Values) {
                let trigger = Self::rect(&self.page.sections[&p].trigger);
                assert_eq!(
                    (trigger.x, trigger.y),
                    (558., y + MENU_BAR_HEIGHT + 17.),
                    "{p:?}"
                );
            }
        }
    }
    pub(super) fn then_layout_matches(&self) {
        for (i, &(p, _, _, label)) in (0u16..).zip(SECTIONS.iter()) {
            let frame = Self::rect(&self.page.sections[&p].frame);
            assert_eq!(
                (frame.x, frame.y, frame.w),
                (271., 203. + MENU_BAR_HEIGHT + 157. * f32::from(i), 854.),
                "{p:?}"
            );
            assert_eq!(self.page.insets(p), (16., 16.));
            if matches!(p, Values) {
                assert_eq!(frame.h, 162.);
                Self::absent(&self.page.sections[&p].trigger);
                continue;
            }
            assert_eq!(frame.h, 66.);
            let trigger = Self::rect(&self.page.sections[&p].trigger);
            assert_eq!((trigger.w, trigger.h), (280., 32.));
            assert_eq!(trigger.center(), frame.center());
            Self::absent(&self.page.sections[&p].search);
            if !label.is_empty() {
                Self::read(&self.page.sections[&p].label, label);
            }
            let caret = &self.page.sections[&p].caret;
            if matches!(p, Count | Overflow) {
                Self::absent(caret);
            } else {
                Self::icon(caret, "chevron-down");
                Self::rect(caret);
                assert_eq!(
                    self.page.sections[&p].caret_alignment(),
                    (19., trigger.center().1)
                );
            }
        }
        assert_eq!(self.page.viewport_origin(), 255.);
    }
    pub(super) fn then_page_description_matches(&self) {
        Self::read(
            self.page.description(),
            "An autocomplete input paired with a searchable dropdown list.",
        );
        Self::above(self.page.title(), self.page.description());
        Self::above(self.page.description(), &self.page.sections[&Default].title);
    }
    pub(super) fn then_headings_match(&self) {
        let mut last = self.page.title();
        for &(p, title, desc, _) in SECTIONS {
            let (t, d, f) = (
                &self.page.sections[&p].title,
                &self.page.sections[&p].description,
                &self.page.sections[&p].frame,
            );
            Self::read(t, title);
            Self::read(d, desc);
            Self::above(last, t);
            Self::above(t, d);
            Self::above(d, f);
            assert_eq!(Self::rect(t).x, Self::rect(f).x);
            assert_eq!(Self::rect(d).x, Self::rect(f).x);
            last = f;
        }
    }
    pub(super) fn then_frameworks_match(&self, p: Picker, selected: &[usize], disabled: &[usize]) {
        self.rows(p, FRAMEWORKS, selected, disabled);
    }
    pub(super) fn then_framework_match_is(&self, val: &str, previous: &[&str]) {
        self.rows(Default, &[val], &[], &[]);
        self.report(Report::Basic, previous);
    }
    pub(super) fn then_committed(&self, val: &str) {
        Self::absent(&self.page.sections[&Default].search);
        Self::read(&self.page.sections[&Default].label, val);
        self.report(Report::Basic, &[val]);
    }
    pub(super) fn then_multiple_is_independent(&self) {
        self.then_frameworks_match(Multiple, &[0, 3], &[]);
        Self::read(&self.page.sections[&Multiple].label, "Next.js, Remix");
        Self::read(&self.page.sections[&Default].label, "Select framework...");
        self.report(Report::Basic, &[]);
    }
    pub(super) fn then_groups_have_headings(&self) {
        self.rows(Groups, FOOD, &[0], &[4, 7]);
        for (i, title) in ["Fruits", "Vegetables", "Beverages"].iter().enumerate() {
            let h = &self.page.sections[&Groups].headings[i];
            Self::read(h, title);
            if i > 0 {
                Self::above(&self.page.sections[&Groups].choices[3 * i - 1].entry, h);
            }
            Self::above(h, &self.page.sections[&Groups].choices[3 * i].entry);
        }
        Self::absent(&self.page.sections[&Groups].headings[3]);
    }
    pub(super) fn then_filtered_food_is(
        &self,
        rows: &[&str],
        checked: &[usize],
        disabled: &[usize],
        headings: [Option<usize>; 3],
    ) {
        self.rows(Groups, rows, checked, disabled);
        self.then_food_is("Apples");
        for (i, title) in ["Fruits", "Vegetables", "Beverages"].iter().enumerate() {
            let heading = &self.page.sections[&Groups].headings[i];
            if let Some(first) = headings[i] {
                Self::read(heading, title);
                Self::above(heading, &self.page.sections[&Groups].choices[first].entry);
                if first > 0 {
                    Self::above(
                        &self.page.sections[&Groups].choices[first - 1].entry,
                        heading,
                    );
                }
            } else {
                Self::absent(heading);
            }
        }
    }
    pub(super) fn then_food_is(&self, val: &str) {
        Self::read(&self.page.sections[&Groups].label, val);
        self.report(Report::Grouped, &[val]);
    }
    pub(super) fn then_disabled_order_matches(&self) {
        Self::read(&self.page.sections[&Disabled].label, "Select item...");
        self.rows(Disabled, &FOOD[..5], &[], &[1, 4]);
    }
    pub(super) fn then_closed(&self, p: Picker) {
        Self::absent(&self.page.sections[&p].search);
    }
    pub(super) fn then_industry_art_matches(&self) {
        for (i, file) in ["cpu", "heart", "globe", "book-open", "star"]
            .iter()
            .enumerate()
        {
            let symbol = &self.page.sections[&Icons].choices[i].symbol;
            Self::icon(symbol, file);
            Self::before(symbol, &self.page.sections[&Icons].choices[i].label);
        }
    }
    pub(super) fn then_industry_trigger_is(&self, label: &str, file: &str) {
        Self::read(&self.page.sections[&Icons].label, label);
        Self::icon(&self.page.sections[&Icons].symbol, file);
        Self::before(
            &self.page.sections[&Icons].symbol,
            &self.page.sections[&Icons].label,
        );
        assert_eq!(
            self.page.sections[&Icons]
                .symbol
                .gap_to(&self.page.sections[&Icons].label),
            8.
        );
    }
    pub(super) fn then_healthcare_checked(&self) {
        self.rows(Icons, INDUSTRIES, &[1], &[]);
        Self::icon(&self.page.sections[&Icons].choices[1].symbol, "heart");
    }
    pub(super) fn then_mark_only_on_remix(&self) {
        self.then_frameworks_match(Check, &[3], &[]);
        Self::icon(
            &self.page.sections[&Check].choices[3].selected_mark,
            "circle-check",
        );
        for i in [0, 1, 2, 4] {
            Self::absent(&self.page.sections[&Check].choices[i].selected_mark);
        }
    }
    pub(super) fn then_university_trigger(&self, label: &str) {
        Self::read(&self.page.sections[&Footer].label, label);
        Self::icon(&self.page.sections[&Footer].caret, "chevron-down");
        Self::before(
            &self.page.sections[&Footer].label,
            &self.page.sections[&Footer].caret,
        );
        Self::absent(&self.page.sections[&Footer].clear_selection);
    }
    pub(super) fn then_schools(&self, new: Option<&str>) {
        let mut schools = SCHOOLS.to_vec();
        schools.extend(new);
        self.rows(Footer, &schools, &[if new.is_none() { 0 } else { 4 }], &[]);
        self.then_university_action();
        Self::above(
            &self.page.sections[&Footer].choices[schools.len() - 1].entry,
            &self.page.sections[&Footer].add,
        );
    }
    fn then_university_action(&self) {
        Self::read(&self.page.sections[&Footer].new_label, "New university");
        Self::icon(&self.page.sections[&Footer].plus, "plus");
        Self::before(
            &self.page.sections[&Footer].plus,
            &self.page.sections[&Footer].new_label,
        );
    }
    pub(super) fn then_empty_schools(&self) {
        assert!(self.page.sections[&Footer].choices.is_empty());
        Self::icon(&self.page.sections[&Footer].empty, "inbox");
        let b = Self::rect(&self.page.sections[&Footer].empty);
        assert_eq!((b.w, b.h), (28., 28.));
        Self::above(
            &self.page.sections[&Footer].search,
            &self.page.sections[&Footer].empty,
        );
        Self::above(
            &self.page.sections[&Footer].empty,
            &self.page.sections[&Footer].add,
        );
        self.then_university_action();
        self.then_university_trigger("Harvard University");
    }
    pub(super) fn then_university_creation_cancelled(&self) {
        self.then_closed(Footer);
        Self::absent(&self.page.sections[&Footer].empty);
        self.then_university_trigger("Harvard University");
    }
    pub(super) fn then_university_added(&self, label: &str) {
        self.rows(Footer, &[label], &[], &[]);
        Self::absent(&self.page.sections[&Footer].empty);
        self.then_university_trigger("Select university");
        assert_eq!(self.page.sections[&Footer].query.as_deref(), Some(label));
        Self::above(
            &self.page.sections[&Footer].choices[0].entry,
            &self.page.sections[&Footer].add,
        );
        self.then_university_action();
    }
    pub(super) fn then_palette_trigger(&self, name: &str) {
        Self::read(&self.page.sections[&Custom].label, name);
        Self::icon(&self.page.sections[&Custom].symbol, "palette");
        Self::before(
            &self.page.sections[&Custom].symbol,
            &self.page.sections[&Custom].label,
        );
        Self::icon(&self.page.sections[&Custom].caret, "chevron-down");
        Self::before(
            &self.page.sections[&Custom].label,
            &self.page.sections[&Custom].caret,
        );
    }
    pub(super) fn then_badges_match(&self) {
        Self::read(&self.page.sections[&Badges].label, "React");
        Self::icon(&self.page.sections[&Badges].remove_badge, "close");
        Self::read(&self.page.sections[&Badges].summary, "+1");
        Self::before(
            &self.page.sections[&Badges].label,
            &self.page.sections[&Badges].remove_badge,
        );
        Self::before(
            &self.page.sections[&Badges].remove_badge,
            &self.page.sections[&Badges].summary,
        );
        Self::absent(&self.page.sections[&Badges].remove_summary);
        self.report(Report::Badges, &["React", "Angular"]);
    }
    pub(super) fn then_angular_badge_remains(&self) {
        Self::read(&self.page.sections[&Badges].label, "Angular");
        Self::absent(&self.page.sections[&Badges].summary);
        Self::icon(&self.page.sections[&Badges].remove_badge, "close");
        self.then_closed(Badges);
        self.report(Report::Badges, &["Angular"]);
    }
    pub(super) fn then_maximum_checks(&self, label: &str, selected: &[usize], disabled: &[usize]) {
        Self::read(&self.page.sections[&Maximum].label, label);
        self.rows(Maximum, MANY, selected, disabled);
    }
    pub(super) fn then_pinned_checks(&self, chosen: bool) {
        let (label, checked): (&str, &[usize]) = if chosen {
            ("Nuxt.js", &[0, 1, 2])
        } else {
            ("Select framework...", &[0, 1])
        };
        Self::read(&self.page.sections[&Pinned].label, label);
        self.then_frameworks_match(Pinned, checked, &[0, 1]);
    }
    pub(super) fn then_nuxt_only_in_trigger(&self) {
        self.then_closed(Pinned);
        Self::read(&self.page.sections[&Pinned].label, "Nuxt.js");
    }
    pub(super) fn then_featured(&self, chosen: bool) {
        self.then_frameworks_match(Rich, if chosen { &[0] } else { &[] }, &[]);
        Self::read(&self.page.sections[&Rich].choices[0].badge, "Featured");
        if chosen {
            Self::icon(&self.page.sections[&Rich].choices[0].selected_mark, "check");
            Self::before(
                &self.page.sections[&Rich].choices[0].label,
                &self.page.sections[&Rich].choices[0].selected_mark,
            );
            Self::before(
                &self.page.sections[&Rich].choices[0].selected_mark,
                &self.page.sections[&Rich].choices[0].badge,
            );
            Self::read(&self.page.sections[&Rich].label, "Next.js");
            Self::icon(&self.page.sections[&Rich].caret, "chevron-down");
        } else {
            Self::before(
                &self.page.sections[&Rich].choices[0].label,
                &self.page.sections[&Rich].choices[0].badge,
            );
            Self::absent(&self.page.sections[&Rich].choices[0].selected_mark);
        }
        for choice in &self.page.sections[&Rich].choices[1..5] {
            Self::absent(&choice.badge);
        }
    }
    pub(super) fn then_overflow(&self, first: &str, second: &str, more: &str) {
        Self::read(&self.page.sections[&Overflow].first, first);
        Self::read(&self.page.sections[&Overflow].second, second);
        Self::read(&self.page.sections[&Overflow].summary, more);
        Self::before(
            &self.page.sections[&Overflow].first,
            &self.page.sections[&Overflow].second,
        );
        Self::before(
            &self.page.sections[&Overflow].second,
            &self.page.sections[&Overflow].summary,
        );
        Self::absent(&self.page.sections[&Overflow].remove_summary);
    }
    pub(super) fn then_overflow_rows(&self) {
        self.rows(Overflow, MANY, &[0, 2, 5, 8, 9], &[]);
    }
    pub(super) fn then_count_reports(&self, names: &[&str]) {
        Self::read(&self.page.sections[&Count].count, &names.len().to_string());
        self.report(Report::Count, names);
        Self::read(&self.page.sections[&Count].label, "frameworks selected");
        Self::before(
            &self.page.sections[&Count].count,
            &self.page.sections[&Count].label,
        );
        assert_eq!(self.page.sections[&Count].counter_fill, Some(0xdc26_26ff));
        assert_eq!(
            self.page.sections[&Count].number_color.as_deref(),
            Some("#ffffff")
        );
        let circle = Self::rect(&self.page.sections[&Count].counter);
        assert_eq!((circle.w, circle.h), (16., 16.));
        assert_eq!(
            circle.center(),
            Self::rect(&self.page.sections[&Count].count).center()
        );
    }
    pub(super) fn then_initial_count(&self) {
        self.then_count_reports(&MANY[..6]);
    }
    pub(super) fn then_remaining_count(&self, len: usize) {
        self.then_count_reports(&MANY[..len]);
    }
    pub(super) fn then_reports_align(&self) {
        self.report(Report::Basic, &[]);
        self.report(Report::Grouped, &["Apples"]);
        let base = Self::rect(&self.page.reports[&Report::Basic]);
        for (n, offset) in [
            (Report::Grouped, 34.),
            (Report::Badges, 68.),
            (Report::Count, 102.),
        ] {
            let line = Self::rect(&self.page.reports[&n]);
            assert_eq!(
                (
                    line.x,
                    self.page.reports[&Report::Basic].top_delta(&self.page.reports[&n])
                ),
                (base.x, offset)
            );
        }
    }
    pub(super) fn then_vegetables(&self, highlight: usize) {
        self.rows(Groups, &["Carrots", "Broccoli", "Spinach"], &[], &[1]);
        self.then_food_is("Apples");
        assert_eq!(
            self.page.sections[&Groups].query.as_deref(),
            Some("Vegetables")
        );
        for (i, choice) in self.page.sections[&Groups].choices.iter().enumerate() {
            assert_eq!(choice.fill == Some(0xf5f5_f5ff), i == highlight);
        }
    }
    pub(super) fn then_spinach_has_focus(&self) {
        self.then_closed(Groups);
        self.then_food_is("Spinach");
        assert!(self.page.sections[&Groups].trigger_focused);
    }
    pub(super) fn then_search_preserves_rows(&self, p: Picker) {
        Self::rect(&self.page.sections[&p].clear_query);
        match p {
            Maximum => self.rows(p, MANY, &[], &[]),
            Pinned => self.then_pinned_checks(false),
            Rich => self.then_featured(false),
            _ => panic!("Expected a custom list"),
        }
    }
}

impl Steps {
    pub(super) fn given_food_preview(&mut self) {
        assert!(self.gallery.reveal_food());
    }
    pub(super) fn when_i_filter_food(&mut self, query: &str) {
        assert!(self.gallery.filter_food(query));
        self.food = Some(self.gallery.food_results());
    }
    pub(super) fn then_only_broccoli_is_visible(&self) {
        assert_eq!(self.food.as_deref().expect("Read results"), ["broccoli"]);
    }
    pub(super) fn given_motion_is_enabled(&mut self) {
        self.gallery.allow_motion();
    }
    pub(super) fn then_open_popup_is_aligned(&self) {
        Self::check_settled_surface(self.settled.expect("Opened the default list"));
    }
    fn check_settled_surface(frame: SurfaceFrame) {
        assert_eq!(frame.offset, (0., 6.));
        assert_eq!(frame.width, 280.);
        assert_eq!(frame.opacity, 1.);
        assert!((frame.shadow - 0.1).abs() < 0.001, "{frame:?}");
    }

    pub(super) fn when_the_popup_opens(&mut self) {
        self.opening = Some(self.gallery.observe_opening());
    }
    pub(super) fn then_surface_approaches_trigger_gap(&self) {
        let [start, middle, end] = self.opening.expect("Sampled the opening motion");
        assert_eq!(start.offset, (0., -2.));
        assert_eq!(start.opacity, 0.);
        assert_eq!(start.shadow, 0.);
        assert!((2.0..6.0).contains(&middle.offset.1), "{middle:?}");
        assert!((0.5..1.).contains(&middle.opacity), "{middle:?}");
        assert!(
            middle.shadow > 0. && middle.shadow < end.shadow * middle.opacity,
            "{middle:?}"
        );
        Self::check_settled_surface(end);
    }
}

impl Steps {
    pub(super) fn when_i_try_broccoli(&mut self) {
        self.selection = Some(self.gallery.try_broccoli());
    }
    pub(super) fn then_the_field_has_no_selection(&self) {
        let result = self.selection.as_ref().expect("Broccoli selection");
        assert!(result.reachable);
        assert_eq!(result.enabled, Some(false));
        assert_eq!(result.field_enabled, Some(true));
        assert_eq!(result.committed, None);
    }
}
