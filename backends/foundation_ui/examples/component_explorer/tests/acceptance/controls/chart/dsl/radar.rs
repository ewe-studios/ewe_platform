//! Compare the observed radar profiles with the independent review table.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::{Profile, RadarCard};
use num_traits::ToPrimitive;

const LABELS: [&str; 6] = [
    "Performance",
    "Reliability",
    "Security",
    "Usability",
    "Docs",
    "Support",
];
const ALPHA: [u8; 6] = [88, 81, 76, 92, 70, 64];
const BETA: [u8; 6] = [72, 90, 84, 68, 79, 86];
const GRADES: [&str; 6] = ["A", "B", "B", "A", "B", "C"];
const ALPHA_INK: u32 = 0x3B82_F6FF;
const BETA_INK: u32 = 0x1D4E_D8FF;
impl<D: ChartPanel> GallerySteps<D> {
    fn read_radar(&mut self, example: Example) {
        self.radar = Some(
            self.gallery
                .inspect_radar_card(example)
                .expect("Inspect the radar card"),
        );
    }
    pub(in crate::chart) fn when_i_inspect_product_score(&mut self) {
        self.read_radar(Example::Radar);
    }
    pub(in crate::chart) fn when_i_inspect_alpha_vs_beta(&mut self) {
        self.read_radar(Example::TwoWeekRadar);
    }
    pub(in crate::chart) fn when_i_inspect_review_grades(&mut self) {
        self.read_radar(Example::RadarWithDots);
    }
    pub(in crate::chart) fn when_i_inspect_beta_profile(&mut self) {
        self.read_radar(Example::RadarWithLines);
    }

    pub(in crate::chart) fn then_i_read_product_score(&self) {
        let card = self.check_radar(
            "Product Score",
            "Alpha, Q2 review",
            "Scores 78 on average",
            "Six review dimensions, scored out of 100",
            92.8,
            4,
        );
        assert_eq!(card.series.len(), 1);
        check_profile(
            &card.series[0],
            None,
            ALPHA_INK,
            Some(0x3B82_F64D),
            92.8,
            ALPHA,
        );
        for (i, spoke) in card.spokes.iter().enumerate() {
            assert_eq!(
                spoke.guide,
                Some(format!("{}\nAlpha {} / 100", LABELS[i], ALPHA[i]))
            );
            assert_eq!(spoke.dots.len(), 1);
            check_distance(spoke.dots[0].1, 92.8, ALPHA[i]);
        }
    }
    pub(in crate::chart) fn then_i_read_alpha_vs_beta(&self) {
        let card = self.check_radar(
            "Alpha vs Beta",
            "Q2 review",
            "Beta leads by 8 points overall",
            "Alpha wins on usability, Beta on reliability",
            81.6,
            4,
        );
        assert_eq!(card.series.len(), 2);
        check_profile(
            &card.series[0],
            Some("Alpha"),
            ALPHA_INK,
            Some(0x3B82_F640),
            81.6,
            ALPHA,
        );
        check_profile(
            &card.series[1],
            Some("Beta"),
            BETA_INK,
            Some(0x1D4E_D840),
            81.6,
            BETA,
        );
        for (i, spoke) in card.spokes.iter().enumerate() {
            assert_eq!(
                spoke.guide,
                Some(format!(
                    "{}\nAlpha {}\nBeta {}",
                    LABELS[i], ALPHA[i], BETA[i]
                ))
            );
            assert_eq!(spoke.dots.len(), 2);
            check_distance(spoke.dots[0].1, 81.6, ALPHA[i]);
            check_distance(spoke.dots[1].1, 81.6, BETA[i]);
        }
    }
    pub(in crate::chart) fn then_i_read_review_grades(&self) {
        let card = self.check_radar(
            "Review Grades",
            "Alpha, Q2 review",
            "Two dimensions graded A",
            "A from 85, B from 70, C below",
            64.,
            4,
        );
        assert_eq!(card.series.len(), 1);
        check_profile(
            &card.series[0],
            None,
            ALPHA_INK,
            Some(0x3B82_F640),
            64.,
            ALPHA,
        );
        for (i, spoke) in card.spokes.iter().enumerate() {
            assert_eq!(spoke.guide, Some(format!("Alpha {}", ALPHA[i])));
            assert_eq!(spoke.grade.as_deref(), Some(GRADES[i]));
            assert_eq!(spoke.badge, Some((24., 24., 4.)));
            assert!(spoke
                .marker
                .is_some_and(|diameter| (diameter - 8.).abs() < 0.5));
            assert_eq!(spoke.dots.len(), 1);
            check_distance(spoke.dots[0].1, 64., ALPHA[i]);
        }
    }
    pub(in crate::chart) fn then_i_read_beta_profile(&self) {
        let card = self.check_radar(
            "Beta Profile",
            "Q2 review",
            "Strongest on reliability and support",
            "Outline only, five grid rings",
            81.6,
            5,
        );
        assert_eq!(card.series.len(), 1);
        check_profile(&card.series[0], Some("Beta"), BETA_INK, None, 81.6, BETA);
        for (i, spoke) in card.spokes.iter().enumerate() {
            assert_eq!(
                spoke.guide,
                Some(format!("{}\nBeta {}", LABELS[i], BETA[i]))
            );
            assert_eq!(spoke.dots.len(), 1);
            check_distance(spoke.dots[0].1, 81.6, BETA[i]);
        }
    }
    fn check_radar(
        &self,
        title: &str,
        period: &str,
        finding: &str,
        note: &str,
        radius: f32,
        rings: usize,
    ) -> &RadarCard {
        let card = self.radar.as_ref().expect("Read the radar card");
        assert_eq!(card.title.as_deref(), Some(title));
        assert_eq!(card.period.as_deref(), Some(period));
        assert_eq!(card.finding.as_deref(), Some(finding));
        assert_eq!(card.note.as_deref(), Some(note));
        assert_eq!(card.spokes.len(), 6);
        assert_eq!(card.rings.len(), rings);
        for (i, ring) in card.rings.iter().enumerate() {
            let expected = radius * (i + 1).to_f32().unwrap() / rings.to_f32().unwrap();
            assert!(
                (ring - expected).abs() < 0.5,
                "Ring {i}: {ring} vs {expected}"
            );
        }
        for (i, spoke) in card.spokes.iter().enumerate() {
            assert_eq!(spoke.label.as_deref(), Some(LABELS[i]));
            check_angle(spoke.angle, i);
            for &(angle, _) in &spoke.dots {
                check_angle(angle, i);
            }
        }
        card
    }
}
fn check_profile(
    profile: &Profile,
    name: Option<&str>,
    ink: u32,
    fill: Option<u32>,
    radius: f32,
    expected: [u8; 6],
) {
    assert_eq!(profile.legend.as_deref(), name);
    assert_eq!(profile.swatch, name.map(|_| ink));
    assert_eq!(profile.outline, Some(ink));
    assert_eq!(profile.fill, fill);
    assert_eq!(profile.scores.len(), 6);
    for (i, &(angle, distance)) in profile.scores.iter().enumerate() {
        check_angle(angle, i);
        check_distance(distance, radius, expected[i]);
    }
}
fn check_angle(angle: f32, index: usize) {
    let turn = index.to_f32().unwrap() * 60.;
    assert!(
        ((angle - turn + 180.).rem_euclid(360.) - 180.).abs() < 0.5,
        "{} has angle {angle}",
        LABELS[index]
    );
}
fn check_distance(actual: f32, radius: f32, value: u8) {
    let expected = radius * f32::from(value) / 100.;
    assert!(
        (actual - expected).abs() < 0.35,
        "Score {value}: {actual} vs {expected}"
    );
}

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_compare_the_radar_grids_in_both_appearances(&mut self) {
        self.grid_palettes = Some(
            self.gallery
                .compare_radar_appearances()
                .expect("Inspect each radar grid in both appearances"),
        );
    }
    pub(in crate::chart) fn then_each_grid_uses_its_theme_color(&self) {
        let palettes = self
            .grid_palettes
            .as_ref()
            .expect("Read both grid palettes");
        assert_ne!(palettes[0].dark, palettes[1].dark);
        for palette in palettes {
            let ink = if palette.dark {
                0x2626_2699
            } else {
                0xE5E5_E599
            };
            assert_eq!(palette.charts.len(), 4);
            for card in &palette.charts {
                let (count, outlines, fills) = match card.example {
                    Example::Radar => (4, vec![ALPHA_INK], vec![0x3B82_F64D]),
                    Example::TwoWeekRadar => {
                        (4, vec![ALPHA_INK, BETA_INK], vec![0x3B82_F640, 0x1D4E_D840])
                    }
                    Example::RadarWithDots => (4, vec![ALPHA_INK], vec![0x3B82_F640]),
                    Example::RadarWithLines => (5, vec![BETA_INK], vec![]),
                    other => panic!("Unexpected radar card {other:?}"),
                };
                assert_eq!(
                    card.rings,
                    vec![ink; count],
                    "{:?} grid rings",
                    card.example
                );
                assert_eq!(card.spokes, vec![ink; 6], "{:?} spokes", card.example);
                assert_eq!(card.outlines, outlines);
                assert_eq!(card.fills, fills);
            }
        }
    }
}
