//! Compare the English page and every note with the reviewed two-column example.
use super::GallerySteps;
use crate::chart::protocol::{Columns, Example, GalleryWidth, PageControl, ReadGallery};

impl<D: ReadGallery> GallerySteps<D> {
    pub(in crate::chart) fn when_i_read_the_introduction_and_controls(&mut self) {
        self.introduction = Some(
            self.gallery
                .read_intro()
                .expect("Read the Chart introduction"),
        );
    }
    pub(in crate::chart) fn then_i_read_the_chart_description_below_its_title(&self) {
        let page = self.introduction.as_ref().expect("Read the introduction");
        assert_eq!(page.title.as_deref(), Some("Chart"));
        assert_eq!(
            page.description.as_deref(),
            Some("Beautiful Charts & Graphs."),
            "Controls {:?}, gap {}",
            page.controls,
            page.gap
        );
        assert!(
            (0.0..=4.0).contains(&page.gap),
            "Description gap {}",
            page.gap
        );
    }
    pub(in crate::chart) fn then_the_gallery_excludes_editing_and_zoom(&self) {
        let page = self.introduction.as_ref().expect("Read the controls");
        let actions: Vec<_> = page
            .controls
            .iter()
            .map(|control| match control {
                PageControl::Action(label) => label.as_str(),
                PageControl::Editor(label) => panic!("Unexpected editor {label}"),
            })
            .collect();
        assert_eq!(
            actions,
            ["Back to components", "Replay", "Open related story"]
        );
    }
    pub(in crate::chart) fn given_i_set_the_panel_width(&mut self, width: u16) {
        self.cards = Some(
            self.gallery
                .arrange_cards(GalleryWidth::Panel(width))
                .expect("Set the panel width"),
        );
    }
    pub(in crate::chart) fn when_i_scroll_through_the_card_footers(&mut self) {
        self.columns = Some(
            self.gallery
                .read_columns(self.cards.as_ref().expect("Set the width"))
                .expect("Read each footer"),
        );
    }
    fn column_observations(&self) -> &Columns {
        self.columns.as_ref().expect("Scroll through the groups")
    }
    pub(in crate::chart) fn then_visitors_and_diagonal_orders_span_both_columns(&self) {
        self.then_every_card_fits_its_row(2);
        let cards = &self.cards.as_ref().expect("Set the width").cards;
        assert!((self.column_observations().width - 608.).abs() < 0.5);
        for item in [Example::StackedArea, Example::DiagonalGradient] {
            let card = cards
                .iter()
                .find(|card| card.example == Some(item))
                .expect("Find the single card");
            assert_eq!(card.row_size, 1);
            assert!((card.width - 576.).abs() < 0.5, "{card:?}");
        }
    }
    pub(in crate::chart) fn then_each_note_follows_its_own_headline(&self) {
        let readings = &self.column_observations().footers;
        assert_eq!(readings.len(), CAPTIONS.len());
        let mut differences = Vec::new();
        for (footer, &(finding, note)) in readings.iter().zip(CAPTIONS) {
            if footer.finding != finding
                || footer.note != note
                || !(0.0..=4.0).contains(&footer.gap)
            {
                differences.push((footer.example, footer, finding, note));
            }
        }
        assert!(
            differences.is_empty(),
            "Unexpected footers: {differences:#?}"
        );
    }
    pub(in crate::chart) fn then_six_rules_separate_the_later_groups(&self) {
        let page = self.column_observations();
        let mut groups = page.breaks.iter();
        let (second, first_gap) = groups.next().expect("Find the gap after Visitors");
        assert_eq!(*second, Example::Pie);
        assert!(first_gap.is_empty(), "{first_gap:?}");
        let later = [
            Example::Radar,
            Example::Bar,
            Example::SmoothLine,
            Example::SmoothArea,
            Example::Candles,
            Example::Annual(crate::chart::protocol::AnnualReport::Year2025),
        ];
        assert_eq!(groups.len(), later.len());
        for ((group, rules), next) in groups.zip(later) {
            assert_eq!(*group, next);
            assert_eq!(rules.len(), 1, "Before {group:?}: {rules:?}");
            let rule = &rules[0];
            assert!(
                (rule.width - 576.).abs() <= 1. && (rule.height - 1.).abs() < 0.5,
                "{rule:?}"
            );
            assert!(
                (rule.above - 16.).abs() <= 1. && (rule.below - 16.).abs() <= 1.,
                "{rule:?}"
            );
            assert_eq!(rule.ink, if page.dark { 0x4040_40ff } else { 0xe5e5_e5ff });
        }
    }
}

// The 38 pairs follow the approved card order in the Chart, Pie, Radar and Sankey stories.
const CAPTIONS: &[(&str, &str)] = &[
    (
        "Trending down by 19.4% this week",
        "37K visitors over the last three months",
    ),
    (
        "Organic Search brings 42% of traffic",
        "16K visitors across five channels",
    ),
    (
        "Chrome leads by 44 points",
        "Share of sessions by browser family",
    ),
    (
        "31% of accounts are on a paid plan",
        "9.3K accounts in total",
    ),
    (
        "$225K of $334K comes from the two largest regions",
        "Recognized revenue, in US dollars",
    ),
    (
        "Scores 78 on average",
        "Six review dimensions, scored out of 100",
    ),
    (
        "Beta leads by 8 points overall",
        "Alpha wins on usability, Beta on reliability",
    ),
    ("Two dimensions graded A", "A from 85, B from 70, C below"),
    (
        "Strongest on reliability and support",
        "Outline only, five grid rings",
    ),
    (
        "Trending up by 6.6% this month",
        "$582K recognized this year",
    ),
    ("N. America ahead of Europe by $32K", "One shade per region"),
    (
        "4.0K visitors in eight days",
        "Stacked by device, a custom Plot",
    ),
    (
        "Trending down by 15.5% this month",
        "5.3K new accounts this year; fully rounded bars",
    ),
    (
        "Trending down by 11.3% this month",
        "Bottom aligned: bars grow up from the axis",
    ),
    (
        "Trending down by 41.1% this month",
        "Top aligned: bars hang from the axis",
    ),
    (
        "Pro plan outsells the next product by 830",
        "Left aligned: labels beside horizontal bars",
    ),
    (
        "/pricing is the most visited page",
        "Right aligned: bars grow leftward",
    ),
    (
        "$88K net for the year",
        "Revenue less expenses; the axis sits at zero",
    ),
    (
        "Trending up by 13.2% this month",
        "Shaded across the width, not along the length",
    ),
    (
        "Trending down by 41.1% this month",
        "The shading stays with the bar as it hangs",
    ),
    (
        "52K views across the top five pages",
        "Horizontal bars shade top to bottom",
    ),
    (
        "9.7K units across the catalogue",
        "The same shading on right-aligned bars",
    ),
    (
        "Trending down by 6.3% this month",
        "Fully rounded bars keep their shading",
    ),
    (
        "Trending down by 11.3% this month",
        "One diagonal gradient across all bars",
    ),
    (
        "Trending up by 3.7% this month",
        "$53K MRR in December, up from $39K in January",
    ),
    (
        "Trending down by 3.2% this month",
        "Visitors who signed up; straight segments",
    ),
    (
        "Trending up by 1.7% this month",
        "Counts change on renewal day; step after",
    ),
    (
        "Trending up by 16.7% this month",
        "360 production deploys this year",
    ),
    (
        "Trending up by 1.3% this month",
        "Monthly active users; a flat fill",
    ),
    (
        "Trending down by 6.3% this month",
        "Straight segments between months",
    ),
    (
        "Trending up by 37.2% year over year",
        "Gradient fills fade to the baseline",
    ),
    (
        "Trending up by 1.1% since the open",
        "A pinned y axis, and room for the minutes still to come",
    ),
    (
        "Trending up by 2.5% over 40 sessions",
        "Closed at $185.97; ranged $180.87 – $206.92",
    ),
    (
        "Trending up by 2.5% over 40 sessions",
        "Closed at $185.97; ranged $180.87 – $206.92",
    ),
    (
        "Trending up by 2.5% over 40 sessions",
        "Closed at $185.97; ranged $180.87 – $206.92",
    ),
    (
        "Trending up by 2.5% over 40 sessions",
        "Closed at $185.97; ranged $180.87 – $206.92",
    ),
    (
        "$82056.0M of revenue, down 6.3% year over year",
        "How revenue flows into profit and expenses",
    ),
    (
        "$87604.0M of revenue, down 3.5% year over year",
        "How revenue flows into profit and expenses",
    ),
];
