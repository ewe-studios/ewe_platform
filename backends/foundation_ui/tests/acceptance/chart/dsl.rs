//! Compare only the saved readings.
#[cfg(feature = "web-acceptance")]
use super::protocol::{ChartFamilyAudit, ChartInteractionState, ChartSurface, ChartVisualProbe};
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

#[cfg(feature = "web-acceptance")]
pub(super) struct ChartSurfaceSteps<D> {
    surface: D,
    hover_state: Option<ChartInteractionState>,
    leave_state: Option<ChartInteractionState>,
    home_state: Option<ChartInteractionState>,
    next_state: Option<ChartInteractionState>,
    escape_state: Option<ChartInteractionState>,
    visual_probe: Option<ChartVisualProbe>,
    replay_probe: Option<ChartVisualProbe>,
    family_audits: Vec<ChartFamilyAudit>,
}

#[cfg(feature = "web-acceptance")]
impl<D: ChartSurface> ChartSurfaceSteps<D> {
    pub(super) fn new(surface: D) -> Self {
        Self {
            surface,
            hover_state: None,
            leave_state: None,
            home_state: None,
            next_state: None,
            escape_state: None,
            visual_probe: None,
            replay_probe: None,
            family_audits: Vec::new(),
        }
    }

    pub(super) fn given_interactive_charts_are_mounted(&mut self) {
        self.surface.mount_interactive_charts();
    }

    pub(super) fn when_i_hover_the_first_bar_and_leave(&mut self) {
        self.hover_state = Some(self.surface.hover_bar_datum(0));
        self.leave_state = Some(self.surface.leave_bar_chart());
    }

    pub(super) fn then_the_floating_tooltip_shows_and_clears(&self) {
        let hovered = self.hover_state.as_ref().expect("Hover state");
        assert!(
            hovered.tooltip_visible,
            "Expected floating .ewe-chart-tooltip to become visible on pointer hover, got: {hovered:?}"
        );
        assert!(
            hovered.tooltip_text.contains("January") && hovered.tooltip_text.contains("9000"),
            "Expected tooltip text to contain 'January' and '9000', got: {:?}",
            hovered.tooltip_text
        );
        assert!(
            hovered.aria_description.contains("January"),
            "Expected aria-description to describe hovered datum, got: {:?}",
            hovered.aria_description
        );

        let left = self.leave_state.as_ref().expect("Leave state");
        assert!(
            !left.tooltip_visible,
            "Expected floating tooltip to hide on pointerleave, got: {left:?}"
        );
        assert!(
            left.aria_description.is_empty(),
            "Expected aria-description to clear on pointerleave, got: {:?}",
            left.aria_description
        );
    }

    pub(super) fn when_i_navigate_guides_with_keyboard(&mut self) {
        let focused = self.surface.focus_bar_chart();
        assert_eq!(
            focused.tabindex.as_deref(),
            Some("0"),
            "Expected chart canvas to be focusable with tabindex='0', got: {focused:?}"
        );
        self.home_state = Some(self.surface.press_bar_chart_key("Home"));
        self.next_state = Some(self.surface.press_bar_chart_key("ArrowRight"));
        self.escape_state = Some(self.surface.press_bar_chart_key("Escape"));
    }

    pub(super) fn then_keyboard_guides_update_aria_and_tooltip(&self) {
        let home = self.home_state.as_ref().expect("Home state");
        assert!(
            home.tooltip_visible && home.aria_description.contains("January"),
            "Expected Home key to select first datum (January), got: {home:?}"
        );
        let next = self.next_state.as_ref().expect("ArrowRight state");
        assert!(
            next.tooltip_visible && next.aria_description.contains("June"),
            "Expected ArrowRight key to advance to second datum (June), got: {next:?}"
        );
        let escaped = self.escape_state.as_ref().expect("Escape state");
        assert!(
            !escaped.tooltip_visible && escaped.aria_description.is_empty(),
            "Expected Escape key to clear tooltip and aria-description, got: {escaped:?}"
        );
    }

    pub(super) fn when_i_inspect_grid_and_area_gradient(&mut self) {
        self.visual_probe = Some(self.surface.probe_grid_and_gradient());
    }

    pub(super) fn then_plot_grid_and_area_gradient_are_rendered(&self) {
        let probe = self.visual_probe.as_ref().expect("Visual probe");
        assert!(
            !probe.plot_grid_intervals.is_empty(),
            "Expected --ewe-plot-grid-intervals CSS custom property to be emitted, got empty"
        );
        assert!(
            !probe.bar_corners.is_empty() && !probe.bar_radius.is_empty(),
            "Expected --ewe-bar-corners and --ewe-bar-radius CSS custom properties, got corners={:?} radius={:?}",
            probe.bar_corners,
            probe.bar_radius
        );
        assert!(
            probe.grid_line_alpha > 0,
            "Expected non-transparent background plot grid line pixel, got alpha={}",
            probe.grid_line_alpha
        );
        assert!(
            probe.area_top_alpha > probe.area_bottom_alpha && probe.area_top_alpha > 20,
            "Expected smooth vertical area-fade gradient (top alpha > bottom alpha), got top={} bottom={}",
            probe.area_top_alpha,
            probe.area_bottom_alpha
        );
    }

    pub(super) fn when_i_trigger_replay_entrance(&mut self) {
        self.replay_probe = Some(self.surface.trigger_replay_entrance());
    }

    pub(super) fn then_replay_entrance_completes_cleanly(&self) {
        let probe = self.replay_probe.as_ref().expect("Replay probe");
        assert!(
            probe.replay_settled_ink_pixels > 100,
            "Expected chart to paint visible ink after Replay entrance completes, got {} pixels",
            probe.replay_settled_ink_pixels
        );
    }

    pub(super) fn when_i_interact_with_every_chart_family(&mut self) {
        self.family_audits = self.surface.audit_all_chart_families();
    }

    pub(super) fn then_every_chart_family_supports_hover_and_keyboard(&self) {
        assert_eq!(
            self.family_audits.len(),
            8,
            "Expected all 8 chart families to be audited"
        );
        let mut failures = Vec::new();
        for audit in &self.family_audits {
            if let Some(blocker) = &audit.pointer_blocked_by {
                failures.push(format!(
                    "{} ({}): pointer blocked by overlay {blocker}",
                    audit.family, audit.plot_id
                ));
            }
            if !audit.hover_first.tooltip_visible || audit.hover_first.tooltip_text.is_empty() {
                failures.push(format!(
                    "{} ({}): first hover did not show tooltip (got {:?})",
                    audit.family, audit.plot_id, audit.hover_first
                ));
            }
            if !audit.hover_second.tooltip_visible || audit.hover_second.tooltip_text.is_empty() {
                failures.push(format!(
                    "{} ({}): second hover did not show tooltip (got {:?})",
                    audit.family, audit.plot_id, audit.hover_second
                ));
            }
            if !audit.hover_first.tooltip_text.is_empty()
                && audit.hover_first.tooltip_text == audit.hover_second.tooltip_text
            {
                failures.push(format!(
                    "{} ({}): hover tooltip did not update between two points (stayed {:?})",
                    audit.family, audit.plot_id, audit.hover_first.tooltip_text
                ));
            }
            if audit.hover_leave.tooltip_visible || !audit.hover_leave.aria_description.is_empty() {
                failures.push(format!(
                    "{} ({}): pointerleave did not clear tooltip/aria (got {:?})",
                    audit.family, audit.plot_id, audit.hover_leave
                ));
            }
            if audit.key_home.tabindex.as_deref() != Some("0") {
                failures.push(format!(
                    "{} ({}): missing tabindex='0' (got {:?})",
                    audit.family, audit.plot_id, audit.key_home.tabindex
                ));
            }
            if !audit.key_home.tooltip_visible || audit.key_home.aria_description.is_empty() {
                failures.push(format!(
                    "{} ({}): Home key did not activate guide (got {:?})",
                    audit.family, audit.plot_id, audit.key_home
                ));
            }
            if !audit.key_right.tooltip_visible
                || audit.key_right.aria_description == audit.key_home.aria_description
            {
                failures.push(format!(
                    "{} ({}): ArrowRight did not advance guide (home={:?}, right={:?})",
                    audit.family,
                    audit.plot_id,
                    audit.key_home.aria_description,
                    audit.key_right.aria_description
                ));
            }
            if audit.key_left.aria_description != audit.key_home.aria_description {
                failures.push(format!(
                    "{} ({}): ArrowLeft did not return to Home guide (home={:?}, left={:?})",
                    audit.family,
                    audit.plot_id,
                    audit.key_home.aria_description,
                    audit.key_left.aria_description
                ));
            }
            if audit.key_escape.tooltip_visible || !audit.key_escape.aria_description.is_empty() {
                failures.push(format!(
                    "{} ({}): Escape did not clear guide (got {:?})",
                    audit.family, audit.plot_id, audit.key_escape
                ));
            }
        }
        assert!(
            failures.is_empty(),
            "Chart family interaction failures ({}):\n  - {}",
            failures.len(),
            failures.join("\n  - ")
        );
    }
}
