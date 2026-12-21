//! Translate chart reading and input to the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Pixels, Point};
use std::future::{ready, Future};

use crate::chart::protocol::{
    AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input,
};
use crate::chart_desktop::{open, reveal};
use crate::simulated_chart::{
    flow_name, increase_tuesday, node_name, plot_name, reset, summary_name,
};

#[derive(Clone, Copy)]
pub(crate) enum Viewport {
    Default,
    Narrow,
}

pub(crate) struct SimulatedChart {
    host: HeadlessDesktop,
    pointer_target: Option<Point<Pixels>>,
}

impl SimulatedChart {
    pub(crate) async fn setup(server: bool, viewport: Viewport) -> Self {
        let mut host = open(server).await;
        if matches!(viewport, Viewport::Narrow) {
            host.resize(size(px(640.), px(760.)));
        }
        Self {
            host,
            pointer_target: None,
        }
    }
}

impl ChartPanel for SimulatedChart {
    async fn show(&mut self, example: Example) {
        reveal(&mut self.host, &plot_name(example));
    }

    fn focus(&mut self, example: Example) -> impl Future<Output = bool> {
        ready(self.host.focus_named(&plot_name(example)))
    }

    async fn press(&mut self, key: GuideKey) {
        self.host.press_key(match key {
            GuideKey::Home => "home",
            GuideKey::Right => "right",
            GuideKey::Escape => "escape",
        });
    }

    async fn remember_pointer_target(&mut self, example: Example) {
        self.pointer_target = Some(
            self.host
                .plot_mark_points(&plot_name(example), "$guide")
                .expect("Find the visible guide mark")[0],
        );
    }

    async fn hover_over_remembered_target(&mut self) {
        self.host
            .pointer_hover(self.pointer_target.expect("Remember the first guide mark"));
    }

    fn guide(&mut self, example: Example) -> impl Future<Output = Option<String>> {
        ready(self.host.plot_guide_label(&plot_name(example)))
    }

    fn summary(&mut self, example: Example) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text(&summary_name(example)))
    }

    fn accessible_text_contains(&mut self, text: &str) -> impl Future<Output = bool> {
        ready(
            self.host
                .current_accessibility_tree()
                .expect("Read the accessible chart text")
                .contains(text),
        )
    }

    fn adjustment(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text("chart-adjustment"))
    }

    fn income_item(
        &mut self,
        report: AnnualReport,
        item: IncomeItem,
    ) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text(&node_name(report, item)))
    }

    fn report_flow(
        &mut self,
        report: AnnualReport,
        flow: Flow,
    ) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text(&flow_name(report, flow)))
    }

    fn increase_tuesday(&mut self, input: Input) -> impl Future<Output = bool> {
        ready(increase_tuesday(&mut self.host, input))
    }

    fn reset(&mut self) -> impl Future<Output = bool> {
        ready(reset(&mut self.host))
    }

    fn go_back(&mut self) -> impl Future<Output = bool> {
        ready(self.host.enter_named("panel-back"))
    }

    fn preview_tuesday(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text("gallery-chart-tuesday"))
    }
}
