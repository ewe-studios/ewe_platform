//! Compare only the saved readings.
use super::protocol::{Inputs, Reading, Report};

pub(super) struct ReportSteps<D> {
    report: D,
    axes: Vec<Option<Vec<super::protocol::Column>>>,
    original: Option<Inputs>,
    before: Option<Reading>,
    readings: Option<[Reading; 2]>,
}

impl<D: Report> ReportSteps<D> {
    pub(super) fn new(report: D) -> Self {
        Self {
            report,
            axes: Vec::new(),
            original: None,
            before: None,
            readings: None,
        }
    }

    pub(super) fn given_the_report_has_cash_flow_and_product_scores(&mut self) {
        self.original = Some(self.report.load_report());
        self.before = Some(self.report.read_summaries());
    }

    pub(super) fn given_the_report_has_signed_cash_flow(&mut self) {
        self.original = Some(self.report.load_report());
    }

    pub(super) fn when_the_application_changes_alpha_performance(&mut self) {
        self.report.update_performance(94);
        self.observe_twice();
    }

    pub(super) fn when_i_read_the_report_without_a_pointer(&mut self) {
        self.observe_twice();
    }

    fn observe_twice(&mut self) {
        self.readings = Some([self.report.read_summaries(), self.report.read_summaries()]);
    }

    fn first(&self) -> &Reading {
        &self.readings.as_ref().expect("Read the report")[0]
    }

    pub(super) fn then_only_alpha_performance_changes(&self) {
        let before = self.before.as_ref().expect("Read the initial report");
        let original = self.original.as_ref().expect("Load the report");
        assert_eq!(before.source, *original);
        assert_eq!(original.alpha[0], 88);
        assert_eq!(original.beta[0], 72);
        let mut revised = original.clone();
        revised.alpha[0] = 94;
        assert_eq!(self.first().source, revised);
        assert_eq!(before.products, product_scores(88));
        assert_eq!(self.first().products, product_scores(94));
        assert_eq!(self.first().cash, before.cash);
    }

    pub(super) fn then_the_summary_keeps_surpluses_and_deficits(&self) {
        assert_eq!(
            self.first().source,
            *self.original.as_ref().expect("Load the report")
        );
        assert_eq!(
            self.first().cash,
            "Net Cash Flow. January: 9000. June: -900. August: -600"
        );
    }

    pub(super) fn then_reading_again_preserves_the_report(&self) {
        let [first, second] = self.readings.as_ref().expect("Read twice");
        assert_eq!(first, second);
    }
}

fn product_scores(alpha: u32) -> String {
    format!("Alpha. Performance: {alpha}. Reliability: 81. Security: 76. Usability: 92. Docs: 70. Support: 64. Beta. Performance: 72. Reliability: 90. Security: 84. Usability: 68. Docs: 79. Support: 86.")
}

impl<D: Report> ReportSteps<D> {
    pub(super) fn when_i_compare_automatic_and_explicit_axes(&mut self) {
        self.axes = [
            None,
            Some((-10000, 30000)),
            Some((-1, 1)),
            Some((0, 1)),
            Some((-1, 0)),
            Some((1, -1)),
            Some((-3, -2)),
            Some((1, 2)),
        ]
        .map(|axis| self.report.cash_columns(axis))
        .into();
    }

    pub(super) fn then_the_axis_includes_zero_and_all_values(&self) {
        let [Some(automatic), Some(expanded), Some(small), None, None, None, None, None] =
            self.axes.as_slice()
        else {
            panic!("Unexpected limits: {:?}", self.axes)
        };
        assert_eq!(small, automatic);
        assert_eq!(automatic.len(), 3);
        assert!((automatic[0].start - 1. / 11.).abs() < 0.0001);
        assert!((automatic[0].end - 1.).abs() < 0.0001);
        assert!(automatic[1].end.abs() < 0.0001);
        assert_eq!(expanded.len(), 3);
        for (bar, end) in expanded.iter().zip([0.475, 0.2275, 0.235]) {
            assert!((bar.start - 0.25).abs() < 0.0001);
            assert!((bar.end - end).abs() < 0.0001);
        }
    }

    pub(super) fn then_the_default_palette_does_not_change(&self) {
        for bars in self.axes.iter().flatten() {
            assert_eq!(
                bars.iter().map(|bar| bar.ink).collect::<Vec<_>>(),
                [0x3574_b9ff, 0xbc49_3aff, 0xbc49_3aff]
            );
        }
    }
}
