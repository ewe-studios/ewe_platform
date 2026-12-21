//! Display one signed amount per month. Keep the axis fixed across both themes.
use super::{BarChart, Html};

#[derive(Default)]
pub(in crate::panels::visual_information) struct CashFlow {
    shades: Vec<u32>,
    columns: Vec<Html>,
}

impl CashFlow {
    pub(super) fn column(&mut self, name: &str, month: &str, net: i64, text: &str) {
        let value = i32::try_from(net).expect("The monthly net fits the signed axis");
        let positive = value >= 0;
        let style = if positive { "cash-gain" } else { "cash-loss" };
        self.shades
            .push(if positive { 0x16a3_4aff } else { 0xdc26_26ff });
        let amount = foundation_ui_runtime::html! {<Text id={format!("{name}-value")} class={format!("cash-value {style} draw-with-chart-bar-negative-plot")}>{text.to_owned()}</Text>};
        let tick = foundation_ui_runtime::html! {<Text id={format!("{name}-month")} class="cash-month">{month.to_owned()}</Text>};
        // Each quarter of the plot represents ten thousand dollars.
        let (above, below) = if positive {
            let gap = format!("{:.4}%", 100. * f64::from(value) / 30_000.);
            (
                foundation_ui_runtime::html! {<Stack height="75%" class="solid-trailing" align="center">{amount}<Stack height={gap}/></Stack>},
                foundation_ui_runtime::html! {<Stack height="25%" align="center">{tick}</Stack>},
            )
        } else {
            (
                foundation_ui_runtime::html! {<Stack height="75%" class="solid-trailing" align="center">{tick}</Stack>},
                foundation_ui_runtime::html! {<Stack height="25%" align="center"><Stack height={format!("{:.4}%",100.*f64::from(-value)/10_000.)}/>{amount}</Stack>},
            )
        };
        self.columns.push(foundation_ui_runtime::html!{<Stack class="solid-column" align="center">{above}{below}</Stack>});
    }

    pub(super) fn apply(&self, chart: BarChart) -> BarChart {
        chart
            .with_signed_axis(-10_000, 30_000)
            .expect("The signed axis spans zero")
            .with_bar_palette(self.shades.clone())
    }

    pub(in crate::panels::visual_information) fn field(self, plot: Html) -> Html {
        let ticks=[30000,20000,10000,0,-10000].into_iter().map(|amount|{
            foundation_ui_runtime::html!{<Text id={format!("chart-bar-negative-axis-{amount}")} class="cash-tick">{amount.to_string()}</Text>}
        }).collect::<Vec<_>>();
        let lines = (0..5)
            .map(|i| {
                let class = if i == 3 { "cash-zero" } else { "cash-grid" };
                foundation_ui_runtime::html! {<Stack class={class}/>}
            })
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {
            <Stack class="solid-field">
                <Stack axis="horizontal" width="100%" align="center">
                    <Stack class="cash-axis">{ticks}</Stack>
                    <Stack class="solid-canvas" height="212">
                        <Stack class="solid-overlay cash-lines">{lines}</Stack>
                        <Stack class="solid-overlay" axis="horizontal">{self.columns}</Stack>
                        {plot}
                    </Stack>
                </Stack>
            </Stack>
        }
    }
}

pub(in crate::panels::visual_information) fn legend() -> Html {
    let items=[("gain","Surplus"),("loss","Deficit")].into_iter().map(|(kind,name)|{
        foundation_ui_runtime::html!{
            <Stack axis="horizontal" align="center" spacing="4">
                <Stack id={format!("chart-bar-negative-{kind}-swatch")} class={format!("cash-chip cash-{kind}-chip")}/>
                <Text id={format!("chart-bar-negative-{kind}-key")} class="cash-key">{name.to_owned()}</Text>
            </Stack>
        }
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="solid-legend" axis="horizontal">{items}</Stack>}
}
