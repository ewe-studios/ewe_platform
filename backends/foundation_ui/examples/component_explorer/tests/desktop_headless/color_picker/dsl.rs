//! Compare captured values with the approved color examples.
use super::{
    expected::{DARK, LIGHT, SHADES},
    protocol::{BoxReading, Choice, Page, Picker, Popup, Size, Swatch},
};
const INDIGO: &str = "#6366F1";
const RED: &str = "#EF4444";
const GREEN: &str = "#22C55E";
const PURE: &str = "#FF0000";
pub(super) struct Steps<'a, D> {
    driver: &'a mut D,
    page: Option<Page>,
}
impl<'a, D: Picker> Steps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver, page: None }
    }
    fn page(&self) -> &Page {
        self.page.as_ref().expect("Read the current picker")
    }
    fn observe(&mut self) {
        self.page = Some(self.driver.read());
    }
    fn act(&mut self, choice: Choice) {
        self.driver
            .perform(choice)
            .expect("Operate the visible picker");
        self.observe();
    }
    pub(super) fn given_components(&mut self) {
        self.driver
            .find_picker()
            .expect("Locate the visible ColorPicker card");
    }
    pub(super) fn then_popup_closed(&self) {
        closed(self.page());
    }
    pub(super) fn when_open_accent(&mut self) {
        self.act(Choice::Accent);
    }
    pub(super) fn then_empty_popup(&self) {
        let p = &self.page().popup;
        opened(p);
        assert_eq!(p.draft, None);
        assert!(!p.preview.visible && !p.input);
    }
    pub(super) fn then_committed_draft(&self) {
        opened(&self.page().popup);
        assert_eq!(self.page().popup.draft.as_deref(), Some(PURE));
    }
    pub(super) fn then_first_popup(&self) {
        opened(&self.page().popup);
    }
    pub(super) fn then_three_initial_colors(&self) {
        closed(self.page());
        self.three_colors();
        size(self.page(), "Medium", 32., 32., 16.);
    }
    pub(super) fn when_searching_for_pickers(&mut self) {
        self.act(Choice::SearchPickers);
    }
    pub(super) fn when_selecting_the_color_picker_row(&mut self) {
        self.act(Choice::SelectPicker);
    }
    pub(super) fn then_both_picker_titles_match(&self) {
        assert_eq!(self.page().matches, ["ColorPicker", "DatePicker", "Picker"]);
        assert_eq!(self.page().query.as_deref(), Some("picker"));
    }
    pub(super) fn then_the_sidebar_and_body_agree(&self) {
        let p = self.page();
        assert_eq!(p.query.as_deref(), Some("picker"));
        assert_eq!(p.selected, Some(true));
        assert_eq!(p.status.as_deref(), Some("ColorPicker"));
        text(&p.title, "ColorPicker");
        text(&p.label, "Accent color");
        values(p, INDIGO, INDIGO, None);
    }
    pub(super) fn then_reopening_shows_the_saved_accent(&self) {
        let p = self.page();
        opened(&p.popup);
        assert_eq!(p.popup.draft.as_deref(), Some(RED));
        fill(&p.popup.preview, Some(RED));
        values(p, RED, INDIGO, None);
    }
    pub(super) fn then_cancelling_restores_the_accent(&self) {
        closed(self.page());
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_initial_page(&self) {
        let p = self.page();
        closed(p);
        values(p, INDIGO, INDIGO, None);
        assert_eq!(p.selected, Some(true));
        corners(p);
        size(p, "Medium", 32., 32., 16.);
        text(&p.label, "Accent color");
        text(&p.help, "Used for primary actions and highlights.");
        text(&p.selected_label, "Selected color");
        self.page_order();
        order(&[&p.label, &p.help, &p.sample, &p.selected_label]);
        assert_eq!(
            (
                p.card.width,
                p.result.width,
                p.sample.width,
                p.sample.height
            ),
            (440., 406., 404., 96.)
        );
        assert_eq!(p.card_insets, [17., 17., 17., 17., 16.]);
        assert_eq!((p.text_inset, p.help_inset), (17., 17.));
        assert!(p.card.framed && p.result.framed);
        assert!(
            p.selected_label.right < p.selected_value.left
                && p.selected_value.right <= p.sample.right
        );
        assert!(!p.accent_caret);
    }
    pub(super) fn then_only_accent_changes(&self) {
        closed(self.page());
        values(self.page(), RED, INDIGO, None);
        corners(self.page());
    }
    pub(super) fn then_indigo_picker_opens(&self) {
        let p = self.page();
        opened(&p.popup);
        assert_eq!(p.popup.draft.as_deref(), Some(INDIGO));
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_only_first_changes(&self) {
        closed(self.page());
        values(self.page(), INDIGO, GREEN, None);
    }
    pub(super) fn when_choose_featured_red(&mut self) {
        self.act(Choice::FeaturedRed);
    }
    pub(super) fn when_reopen_the_second_field(&mut self) {
        self.act(Choice::SecondText);
    }
    pub(super) fn when_preview_blue(&mut self) {
        self.act(Choice::PreviewBlue);
    }
    pub(super) fn then_only_second_featured_red(&self) {
        closed(self.page());
        values(self.page(), INDIGO, INDIGO, Some("#DC2626"));
    }
    pub(super) fn then_red_is_saved(&self) {
        opened(&self.page().popup);
        assert_eq!(self.page().popup.draft.as_deref(), Some("#DC2626"));
    }
    pub(super) fn then_blue_is_temporary(&self) {
        let p = &self.page().popup;
        assert_eq!(p.draft.as_deref(), Some("#60A5FA"));
        fill(&p.preview, Some("#60A5FA"));
        values(self.page(), INDIGO, INDIGO, Some("#DC2626"));
    }
    pub(super) fn then_blue_channels(&self) {
        let p = &self.page().popup;
        for (item, copy) in p.readings.iter().zip(["213", "94", "68", "100"]) {
            text(item, copy);
        }
        values(self.page(), INDIGO, INDIGO, Some("#DC2626"));
    }
    fn three_colors(&self) {
        values(self.page(), INDIGO, GREEN, Some(PURE));
    }
    fn resized(&self, start: Size, label: &str, square: f32, height: f32, swatch: f32) {
        assert_eq!(self.page().menu_marks, [(start, String::from("✓"))]);
        self.three_colors();
        size(self.page(), label, square, height, swatch);
    }
    pub(super) fn then_large_with_all_colors(&self) {
        self.resized(Size::Medium, "Large", 44., 44., 20.);
    }
    pub(super) fn then_small_with_all_colors(&self) {
        self.resized(Size::Large, "Small", 20., 24., 14.);
    }
    pub(super) fn then_extra_small_with_all_colors(&self) {
        self.resized(Size::Small, "XSmall", 16., 20., 12.);
    }
    pub(super) fn then_medium_with_all_colors(&self) {
        self.resized(Size::XSmall, "Medium", 32., 32., 16.);
    }
    pub(super) fn then_page_description(&self) {
        text(
            &self.page().description,
            "Choose and preview a color value.",
        );
    }
    pub(super) fn then_heading_copy(&self) {
        let p = self.page();
        text(&p.title, "ColorPicker");
        text(&p.theme.heading, "Theme Color");
        text(
            &p.theme.description,
            "Select a color and preview the resulting value.",
        );
        text(&p.select.heading, "Color Select");
        text(
            &p.select.description,
            "A framed field for forms: the whole field opens the picker, like a Select.",
        );
    }
    pub(super) fn then_page_order(&self) {
        self.page_order();
    }
    fn page_order(&self) {
        let p = self.page();
        order(&[
            &p.title,
            &p.description,
            &p.size,
            &p.theme.heading,
            &p.theme.description,
            &p.theme.frame,
            &p.select.heading,
            &p.select.description,
            &p.select.frame,
        ]);
    }
    pub(super) fn then_aligned_sections(&self) {
        let p = self.page();
        let top = &p.theme.frame;
        assert_eq!((top.left, top.width), (271., 854.));
        assert_eq!(
            (top.left, top.width),
            (p.select.frame.left, p.select.frame.width)
        );
        assert_eq!(p.size.right, top.right);
        assert_eq!(p.section_gap, 48.);
        for s in [&p.theme, &p.select] {
            assert!(s.frame.visible && s.frame.framed);
            assert_eq!(s.frame.left, s.heading.left);
            assert_eq!(s.frame.left, s.description.left);
            assert_eq!(s.top_inset, 17.);
            assert!(s.center_offset.abs() <= 1.);
        }
    }
    pub(super) fn then_blank_field_layout(&self) {
        let p = self.page();
        values(self.page(), INDIGO, INDIGO, None);
        size(p, "Medium", 32., 32., 16.);
        for f in &p.fields {
            assert!(
                f.frame.framed && f.swatch.framed && f.caret.visible,
                "Frame {:?}, swatch {:?}, caret {:?}",
                f.frame,
                f.swatch,
                f.caret
            );
            assert!(
                f.icon
                    .as_deref()
                    .is_some_and(|s| s.ends_with("chevron-down.svg") || s == "chevron-down"),
                "{:?}",
                f.icon
            );
            assert_eq!(f.caret.center_y, f.frame.center_y);
            assert_eq!(f.text_gap, 8.);
            assert!(
                f.frame.left < f.swatch.left
                    && f.text.right <= f.caret.left
                    && f.caret.right < f.frame.right
            );
            assert!(!f.clear);
        }
        assert_eq!(p.fields[0].frame.left, p.fields[1].frame.left);
        assert_eq!((p.field_gap, p.lower_inset), (12., 17.));
        assert!(!p.third);
    }
    pub(super) fn then_blank_palette(&self) {
        let p = self.page();
        let popup = &p.popup;
        opened(popup);
        assert!(popup.draft.is_none() && !popup.preview.visible && !popup.input);
        palette(&popup.featured, if p.dark { &DARK } else { &LIGHT });
        palette(&popup.shades, &SHADES.concat());
        assert!(popup.shades[0].tile.top > popup.featured[0].tile.top + 24.);
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_channel_labels(&self) {
        let p = &self.page().popup;
        assert!(p.panel.visible && p.shades.is_empty());
        for (item, copy) in p
            .sliders
            .iter()
            .zip(["Hue", "Saturation", "Lightness", "Alpha"])
        {
            text(item, copy);
        }
        order(&p.sliders.iter().collect::<Vec<_>>());
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_temporary_red(&self) {
        let p = &self.page().popup;
        assert_eq!(p.draft.as_deref(), Some(RED));
        fill(&p.preview, Some(RED));
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_accent_unchanged(&self) {
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_selection_unchanged(&self) {
        closed(self.page());
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_red_draft(&self) {
        let p = &self.page().popup;
        assert!(p.editing);
        assert_eq!(p.draft.as_deref(), Some(PURE));
        values(self.page(), INDIGO, INDIGO, None);
    }
    pub(super) fn then_only_second_red(&self) {
        closed(self.page());
        values(self.page(), INDIGO, INDIGO, Some(PURE));
    }
    pub(super) fn then_committed_red_unchanged(&self) {
        values(self.page(), INDIGO, INDIGO, Some(PURE));
    }
    pub(super) fn then_invalid_or_filtered(&self) {
        let p = &self.page().popup;
        assert!(
            p.editing && matches!(p.draft.as_deref(), Some(PURE | "#GG0000")),
            "Draft {:?}",
            p.draft
        );
        values(self.page(), INDIGO, INDIGO, Some(PURE));
    }
    pub(super) fn when_open_the_picker(&mut self) {
        self.act(Choice::Gallery);
    }
    pub(super) fn when_click_the_first_text(&mut self) {
        self.act(Choice::FirstText);
    }
    pub(super) fn when_click_the_caret(&mut self) {
        self.act(Choice::FirstCaret);
    }
    pub(super) fn when_choose_green(&mut self) {
        self.act(Choice::ChooseGreen);
    }
    pub(super) fn when_choose_red(&mut self) {
        self.act(Choice::ChooseRed);
    }
    pub(super) fn when_preview_red(&mut self) {
        self.act(Choice::PreviewRed);
    }
    pub(super) fn when_leave_red(&mut self) {
        self.act(Choice::LeaveRed);
    }
    pub(super) fn when_click_the_placeholder(&mut self) {
        self.act(Choice::SecondText);
    }
    pub(super) fn when_cancel(&mut self) {
        self.act(Choice::Escape);
    }
    pub(super) fn when_confirm(&mut self) {
        self.act(Choice::Confirm);
    }
    pub(super) fn when_choose_channels(&mut self) {
        self.act(Choice::Channels);
    }
    pub(super) fn when_edit_to_red(&mut self) {
        self.act(Choice::TypeRed);
    }
    pub(super) fn when_edit_invalid(&mut self) {
        self.act(Choice::TypeInvalid);
    }
    pub(super) fn when_choose_large(&mut self) {
        self.act(Choice::Resize(Size::Large));
    }
    pub(super) fn when_choose_small(&mut self) {
        self.act(Choice::Resize(Size::Small));
    }
    pub(super) fn when_choose_extra_small(&mut self) {
        self.act(Choice::Resize(Size::XSmall));
    }
    pub(super) fn when_choose_medium(&mut self) {
        self.act(Choice::Resize(Size::Medium));
    }
    pub(super) fn when_read_the_description(&mut self) {
        self.observe();
    }
    pub(super) fn when_read_the_headings(&mut self) {
        self.observe();
    }
    pub(super) fn when_read_the_page(&mut self) {
        self.observe();
    }
    pub(super) fn when_compare_sections(&mut self) {
        self.observe();
    }
    pub(super) fn when_compare_fields(&mut self) {
        self.observe();
    }
}
fn closed(p: &Page) {
    let popup = &p.popup;
    assert!(
        !popup.panel.visible
            && !popup.palette.visible
            && !popup.channels.visible
            && !popup.input
            && !popup.preview.visible
    );
}
fn opened(p: &Popup) {
    text(&p.palette, "Palette");
    text(&p.channels, "HSLA");
    assert!(p.panel.visible);
    assert_eq!(p.panel.width, 288.);
    assert_eq!(
        (p.palette.top, p.palette.width),
        (p.channels.top, p.channels.width)
    );
    assert!(p.palette.right <= p.channels.left);
}
fn text(b: &BoxReading, expected: &str) {
    assert!(b.visible, "Missing {expected} {b:?}");
    assert_eq!(b.text.as_deref(), Some(expected));
}
fn fill(b: &BoxReading, expected: Option<&str>) {
    assert!(b.visible, "Missing color {b:?}");
    assert_eq!(b.color.as_deref(), expected, "{b:?}");
}
fn values(p: &Page, theme: &str, form: &str, blank: Option<&str>) {
    text(&p.selected_value, theme);
    fill(&p.accent, Some(theme));
    fill(&p.sample, Some(theme));
    for (f, color) in p.fields.iter().zip([Some(form), blank]) {
        assert_eq!(f.value.as_deref(), color);
        text(&f.text, color.unwrap_or("Pick a color"));
        fill(&f.swatch, color);
    }
}
fn corners(p: &Page) {
    assert_eq!(p.result.radii, [8.; 4]);
    assert_eq!(p.sample.radii, [8., 8., 0., 0.]);
    assert_eq!(p.clip_insets, [1.; 4]);
    assert_eq!(p.sample_insets, [1.; 3]);
    assert!(p.sample.bottom < p.result.bottom);
}
fn order(items: &[&BoxReading]) {
    for pair in items.windows(2) {
        assert!(
            pair[0].visible && pair[1].visible && pair[0].bottom <= pair[1].top,
            "Order {pair:?}"
        );
    }
}
fn size(p: &Page, label: &str, square: f32, height: f32, swatch: f32) {
    text(&p.size, &format!("Size: {label}"));
    assert_eq!((p.accent.width, p.accent.height), (square, square));
    assert_eq!(p.label.left, p.help.left);
    assert_eq!(p.help_gap, 4.);
    assert!(p.label.center_y < p.accent.center_y && p.accent.center_y < p.help.center_y);
    assert!(
        p.accent_offset.abs() <= 0.5,
        "{label} offset {}",
        p.accent_offset
    );
    assert!(p.accent_clearance >= 16.);
    assert_eq!(p.accent.right, p.result.right);
    for f in &p.fields {
        assert!(f.frame.visible && f.swatch.visible);
        assert_eq!((f.frame.width, f.frame.height), (440., height));
        assert_eq!((f.swatch.width, f.swatch.height), (swatch, swatch));
        let caret = swatch.min(16.);
        assert_eq!((f.caret.width, f.caret.height), (caret, caret));
        assert_eq!(f.swatch.center_y, f.frame.center_y);
    }
}
fn palette(tiles: &[Swatch], colors: &[&str]) {
    assert_eq!(tiles.len(), colors.len());
    for (index, (item, color)) in (0_u16..).zip(tiles.iter().zip(colors)) {
        let b = &item.tile;
        assert_eq!((b.width, b.height), (20., 20.));
        fill(b, Some(color));
        assert_eq!(
            (item.delta_x, item.delta_y),
            (24. * f32::from(index % 11), 24. * f32::from(index / 11))
        );
    }
}
