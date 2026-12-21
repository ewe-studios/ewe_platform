//! Compare only the saved readings.
use super::protocol::{Inputs, Reading, Report};

pub(super) struct ReportSteps<D> {
    report: D,
    original: Option<Inputs>,
    before: Option<Reading>,
    readings: Option<[Reading; 2]>,
}

impl<D: Report> ReportSteps<D> {
    pub(super) fn new(report: D) -> Self {
        Self {
            report,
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
