//! Place named streams between a directed set of stages.

mod captions;

use alloc::{
    borrow::Cow,
    collections::{BTreeMap, VecDeque},
    format,
    string::ToString,
    vec,
    vec::Vec,
};

use foundation_ui_traits::{
    drawing::{DrawingCommand, DrawingFit, DrawingMark},
    Html, HtmlText,
};

use super::{color, coordinate, drawing_index, polygon, ChartCategory, Header, Reading};

/// A named stage in a flow chart.
#[derive(Clone, Debug)]
pub struct SankeyNode(ChartCategory, Option<u32>);

impl SankeyNode {
    /// Set the stage identity and label.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self(ChartCategory::new(name, label), None)
    }

    /// Set the node fill and the source color of its outgoing ribbons.
    /// The bytes specify red, green, blue and alpha in this order.
    #[must_use]
    pub fn with_color(mut self, ink: u32) -> Self {
        self.1 = Some(ink);
        self
    }
}

/// One named flow between two stages.
#[derive(Clone, Debug)]
pub struct SankeyLink {
    name: Cow<'static, str>,
    source: Cow<'static, str>,
    target: Cow<'static, str>,
    value: f64,
}

impl SankeyLink {
    /// Set a stable link name, source and destination names, and its weight.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        source: impl Into<Cow<'static, str>>,
        target: impl Into<Cow<'static, str>>,
        value: f64,
    ) -> Self {
        Self {
            name: name.into(),
            source: source.into(),
            target: target.into(),
            value,
        }
    }
}

/// A flow chart that preserves named stage and link geometry.
#[derive(Clone, Debug)]
pub struct SankeyChart(Header, Option<captions::Layout>);

impl SankeyChart {
    /// Set the chart identity and title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self(Header::new(name, title), None)
    }

    /// Center the columns and scale weights by their square roots.
    /// Reserve space for the specified number of caption lines at this plot height.
    #[must_use]
    pub fn with_caption_layout(mut self, height: f64, lines: u8) -> Self {
        self.1 = Some(captions::Layout { height, lines });
        self
    }

    /// Draw directed, acyclic flows. Return no view for missing stages or invalid weights.
    #[must_use]
    pub fn render(&self, nodes: &[SankeyNode], links: &[SankeyLink]) -> Option<Html> {
        let names: BTreeMap<_, _> = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.0.name.as_ref(), index))
            .collect();
        if names.len() != nodes.len() || links.is_empty() {
            return None;
        }
        let max = links.iter().map(|link| link.value).fold(0.0, f64::max);
        let flows = links
            .iter()
            .map(|link| {
                if !link.value.is_finite() || link.value <= 0.0 {
                    return None;
                }
                Some(Flow {
                    from: *names.get(link.source.as_ref())?,
                    to: *names.get(link.target.as_ref())?,
                    weight: if self.1.is_some() {
                        libm::sqrt(link.value / max)
                    } else {
                        link.value / max
                    },
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let levels = levels(nodes.len(), &flows)?;
        let mut stages = match &self.1 {
            Some(layout) => layout.arrange(levels, &flows)?,
            None => arrange(&levels, &flows)?,
        };
        let mut marks = Vec::new();
        let mut readings = Vec::new();
        for (link, flow) in links.iter().zip(&flows) {
            let source = stages[flow.from];
            let target = stages[flow.to];
            let leave = coordinate(flow.weight * source.outgoing);
            let arrive = coordinate(flow.weight * target.incoming);
            marks.push(ribbon(
                link.name.to_string(),
                (nodes[flow.from].1.unwrap_or_else(|| color(flow.from)) & 0xffff_ff00) | 0x80,
                source,
                target,
                leave,
                arrive,
            ));
            stages[flow.from].next_out += leave;
            stages[flow.to].next_in += arrive;
            readings.push(Reading {
                name: link.name.to_string(),
                text: vec![
                    nodes[flow.from].0.label.clone(),
                    " to ".into(),
                    nodes[flow.to].0.label.clone(),
                    format!(": {}", link.value).into(),
                ],
            });
        }
        for (index, (node, stage)) in nodes.iter().zip(stages).enumerate() {
            let [left, right] = [stage.left, stage.right];
            let [top, bottom] = [stage.top, stage.bottom];
            marks.push(polygon(
                node.0.name.to_string(),
                node.1.unwrap_or_else(|| color(index)),
                0.0,
                &[[left, top], [right, top], [right, bottom], [left, bottom]],
            ));
            readings.push(Reading {
                name: node.0.name.to_string(),
                text: vec![node.0.label.clone()],
            });
        }
        self.0.render(DrawingFit::Stretch, marks, readings)
    }
}

#[derive(Clone, Copy)]
struct Flow {
    from: usize,
    to: usize,
    weight: f64,
}

fn levels(count: usize, flows: &[Flow]) -> Option<Vec<usize>> {
    let mut pending = vec![0; count];
    let mut successors = vec![Vec::new(); count];
    for flow in flows {
        pending[flow.to] += 1;
        successors[flow.from].push(flow.to);
    }
    let mut ready: VecDeque<_> = pending
        .iter()
        .enumerate()
        .filter_map(|(index, &count)| (count == 0).then_some(index))
        .collect();
    let mut levels = vec![0; count];
    let mut placed = 0;
    while let Some(stage) = ready.pop_front() {
        placed += 1;
        for &next in &successors[stage] {
            levels[next] = levels[next].max(levels[stage] + 1);
            pending[next] -= 1;
            if pending[next] == 0 {
                ready.push_back(next);
            }
        }
    }
    (placed == count).then_some(levels)
}

#[derive(Clone, Copy)]
struct Stage {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    next_in: f32,
    next_out: f32,
    incoming: f64,
    outgoing: f64,
}

fn arrange(levels: &[usize], flows: &[Flow]) -> Option<Vec<Stage>> {
    let last = *levels.iter().max()?;
    let mut incoming = vec![0.0; levels.len()];
    let mut outgoing = vec![0.0; levels.len()];
    for flow in flows {
        incoming[flow.to] += flow.weight;
        outgoing[flow.from] += flow.weight;
    }
    let weight = incoming
        .iter()
        .zip(outgoing)
        .map(|(input, output)| f64::max(*input, output))
        .collect::<Vec<_>>();
    let mut totals = vec![0.0; last + 1];
    let mut counts = vec![0; last + 1];
    for (&level, &weight) in levels.iter().zip(&weight) {
        totals[level] += weight;
        counts[level] += 1;
    }
    let largest_layer = *counts.iter().max()?;
    let gap = 0.1 / f64::from(largest_layer + 1);
    let unit = 0.78 / totals.into_iter().fold(0.0, f64::max);
    let mut next = vec![0.06; last + 1];
    let stages = levels
        .iter()
        .zip(weight)
        .map(|(&level, weight)| {
            let left = 0.05 + 0.86 * (drawing_index(level) / drawing_index(last));
            let top = next[level];
            let bottom = top + (unit * weight).max(gap);
            next[level] = bottom + gap;
            Stage {
                left,
                right: left + 0.04,
                top: coordinate(top),
                bottom: coordinate(bottom),
                next_in: coordinate(top),
                next_out: coordinate(top),
                incoming: unit,
                outgoing: unit,
            }
        })
        .collect();
    Some(stages)
}

fn ribbon(
    name: alloc::string::String,
    color: u32,
    from: Stage,
    to: Stage,
    leave: f32,
    arrive: f32,
) -> DrawingMark {
    let mid = f32::midpoint(from.right, to.left);
    let source_lower = from.next_out + leave;
    let target_lower = to.next_in + arrive;
    DrawingMark {
        name,
        color,
        stroke_width: 0.0,
        commands: vec![
            DrawingCommand::Move([from.right, from.next_out]),
            DrawingCommand::Cubic(
                [mid, from.next_out],
                [mid, to.next_in],
                [to.left, to.next_in],
            ),
            DrawingCommand::Line([to.left, target_lower]),
            DrawingCommand::Cubic(
                [mid, target_lower],
                [mid, source_lower],
                [from.right, source_lower],
            ),
            DrawingCommand::Close,
        ],
    }
}
