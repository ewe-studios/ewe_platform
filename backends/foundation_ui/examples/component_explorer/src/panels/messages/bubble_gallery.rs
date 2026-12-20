//! Compare fixed messages without changing the editable reply in the catalog.
use super::{input_error, sample_actions, ActionError, ErrorTrace, Html, Samples, Update};
use foundation_ui::components::{messages::Bubble, overlays::Popover, visuals::Icon, Button};

#[derive(Debug, Default)]
pub(super) struct Gallery {
    expanded: bool,
    error_open: bool,
}

impl Gallery {
    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "toggle-details" => self.expanded = !self.expanded,
            "show-error" => self.error_open = !self.error_open,
            "like" | "open-report" | "delivery-details" | "documentation-link" => {
                return Ok(Update::None)
            }
            _ => return Err(input_error("Choose a visible message action")),
        }
        Ok(Update::Replace)
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let groups = vec![
            section(1, "Variants", "Semantic variants match the Base UI bubble treatments.", "16", variants()),
            section(2, "Alignment", "Use the same alignment value as Message.", "12", alignment()),
            section(3, "Reactions", "Use action for integrated Button controls; child keeps emoji and arbitrary reactions composable.", "32", reactions::<SERVER>()),
            section(4, "Group", "Group consecutive bubbles using the shared spacing scale.", "20", group()),
            section(5, "Links and buttons", "Compose external links and application actions inside a bubble.", "12", links::<SERVER>()),
            section(6, "Collapsible content", "Keep long responses readable with an explicit disclosure action.", "0", vec![review::<SERVER>(self.expanded)]),
            section(7, "Tooltip", "Label icon-only reaction controls with their concrete meaning.", "0", vec![delivery::<SERVER>()]),
            section(8, "Popover", "Use a semantic popover for contextual failure details.", "0", vec![failure::<SERVER>()]),
            section(9, "Rich content", "Any GPUI element can be placed directly in the surface.", "12", rich()),
            section(10, "Custom style", "Caller refinements override the surface defaults.", "0", vec![message("bubble-success", "Custom semantic color", "bubble-success").render()]),
        ];
        let popup = self.error_open.then(error_details);
        foundation_ui_runtime::html! {
            <Stack id="bubble-demo" class="example-block" spacing="40">{groups}{popup}</Stack>
        }
    }
}

fn section(
    index: usize,
    heading: &'static str,
    caption: &'static str,
    gap: &'static str,
    body: Vec<Html>,
) -> Html {
    let title = format!("bubble-heading-{index}");
    let description = format!("bubble-caption-{index}");
    let frame = format!("bubble-frame-{index}");
    let column = format!("bubble-column-{index}");
    let class = match index {
        3 => "bubble-column bubble-reaction-space",
        7 | 8 => "bubble-column bubble-indicator-space",
        _ => "bubble-column",
    };
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={title} class="att-heading">{heading}</Text>
            <Text id={description} class="att-caption">{caption}</Text>
            <Stack id={frame} class="att-frame" align="center">
                <Stack id={column} class={class} spacing={gap}>{body}</Stack>
            </Stack>
        </Stack>
    }
}

fn message(id: &'static str, label: &'static str, style: &'static str) -> Bubble {
    Bubble::new(id, label).class(format!("bubble-surface {style}"))
}

fn button<const SERVER: bool>(
    key: &'static str,
    label: &'static str,
    class: &'static str,
) -> Button {
    sample_actions::button::<SERVER, Samples<SERVER>>("Bubble", key, label)
        .with_utility_classes(format!("bubble-button {class}"))
}

fn icon(key: &str, name: &str) -> Html {
    let mut node = Icon::new(format!("bubble-{key}-icon"), "")
        .with_utility_classes("icon-tint bubble-ink")
        .render(format!("/explorer-media/{name}.svg"));
    for dim in ["width", "height"] {
        node.attributes.push((dim.into(), "14".into()));
    }
    node
}

fn variants() -> Vec<Html> {
    [
        message(
            "bubble-variant-1",
            "A strong primary bubble.",
            "bubble-dark",
        ),
        message(
            "bubble-variant-2",
            "The neutral secondary bubble.",
            "bubble-muted",
        ),
        message(
            "bubble-variant-3",
            "A lower-emphasis muted bubble.",
            "bubble-muted",
        ),
        message(
            "bubble-variant-4",
            "A softly tinted primary bubble.",
            "bubble-tinted",
        ),
        message(
            "bubble-variant-5",
            "A bordered bubble for rich content.",
            "bubble-outline",
        ),
        message(
            "bubble-variant-6",
            "A failed action with its reason in text.",
            "bubble-error",
        ),
        Bubble::new(
            "bubble-variant-7",
            "Ghost content is unframed and can use the full row width.",
        )
        .class("bubble-ghost"),
    ]
    .iter()
    .map(Bubble::render)
    .collect()
}

fn alignment() -> Vec<Html> {
    vec![
        message("bubble-incoming", "Incoming message", "bubble-muted").render(),
        message(
            "bubble-outgoing",
            "Outgoing message",
            "bubble-dark bubble-out",
        )
        .render(),
    ]
}

fn pill(key: &str, hint: &'static str, control: Html) -> Html {
    let id = format!("bubble-{key}-tooltip");
    foundation_ui_runtime::html! {
        <Stack class="hover-group bubble-pill bubble-bottom">
            {control}
            <Text id={id} class="hover-tooltip att-tooltip">{hint}</Text>
        </Stack>
    }
}

fn reactions<const SERVER: bool>() -> Vec<Html> {
    let mut like = button::<SERVER>("like", "👍 2", "bubble-like").render(true);
    let (_, label) = like
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("a11y_label"))
        .expect("A button supplies an accessible label");
    *label = "Like this message".into();
    let sparkle = foundation_ui_runtime::html! {
        <Text id="bubble-sparkle" class="bubble-pill bubble-top">{"✨ 1"}</Text>
    };
    vec![
        message(
            "bubble-message",
            "This bubble has reaction feedback.",
            "bubble-outline",
        )
        .with_reaction(pill("like", "Like this message", like))
        .render(),
        message(
            "bubble-edges",
            "Reactions can attach to any edge.",
            "bubble-dark bubble-out",
        )
        .with_reaction(sparkle)
        .render(),
    ]
}

fn group() -> Vec<Html> {
    let incoming = message(
        "bubble-group-1",
        "Can you tell me what changed?",
        "bubble-muted",
    )
    .render();
    let answer = message(
        "bubble-group-2",
        "The registry route was stale.",
        "bubble-muted",
    )
    .render();
    let sent = message(
        "bubble-group-3",
        "I removed the stale route.",
        "bubble-dark bubble-out",
    )
    .render();
    let ready = message(
        "bubble-group-4",
        "The updated registry is ready to review.",
        "bubble-dark bubble-out",
    )
    .render();
    let received = foundation_ui_runtime::html! {<Stack class="example-block" spacing="8">{incoming}{answer}</Stack>};
    let outgoing = foundation_ui_runtime::html! {<Stack class="example-block" spacing="8">{sent}{ready}</Stack>};
    vec![received, outgoing]
}

fn links<const SERVER: bool>() -> Vec<Html> {
    let link = button::<SERVER>(
        "documentation-link",
        "Open the component documentation",
        "external-link skip-tab bubble-link",
    )
    .render(true);
    let open = button::<SERVER>("open-report", "Open report", "bubble-small").render(true);
    let guide = foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Text id="bubble-guide">The implementation guide is available online.</Text>
            {link}
        </Stack>
    };
    let report = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="12" class="bubble-wrap">
            <Text id="bubble-report">The generated report is ready.</Text>{open}
        </Stack>
    };
    vec![
        Bubble::rich("bubble-guide-surface", guide)
            .class("bubble-surface bubble-outline")
            .render(),
        Bubble::rich("bubble-report-surface", report)
            .class("bubble-surface bubble-muted")
            .render(),
    ]
}

fn review<const SERVER: bool>(expanded: bool) -> Html {
    let text = if expanded { "Show less" } else { "Show more" };
    let glyph = icon("toggle-details", "chevrons-up-down");
    let face = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="4">{glyph}<Text>{text}</Text></Stack>
    };
    let toggle = button::<SERVER>("toggle-details", text, "bubble-small bubble-center")
        .render_with_content(face, true);
    let details = expanded.then(|| foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Text id="bubble-focus-rings">Dialog and sheet controls already keep their focus rings visible.</Text>
            <Text id="bubble-menu-advice">Update the menu focus token separately from its pointer hover state.</Text>
        </Stack>
    });
    let body = foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Text id="bubble-review">The accessibility review found two focus states that need more contrast.</Text>
            {details}{toggle}
        </Stack>
    };
    Bubble::rich("bubble-review-surface", body)
        .class("bubble-surface bubble-muted")
        .render()
}

fn indicator<const SERVER: bool>(key: &'static str, hint: &'static str, glyph: &str) -> Html {
    let style = if key == "show-error" {
        "bubble-indicator activate-on-press"
    } else {
        "bubble-indicator"
    };
    let control = button::<SERVER>(key, hint, style).render_with_content(icon(key, glyph), true);
    pill(key, hint, control)
}

fn delivery<const SERVER: bool>() -> Html {
    message(
        "bubble-delivery",
        "The updated registry route is live.",
        "bubble-dark bubble-out",
    )
    .with_reaction(indicator::<SERVER>(
        "delivery-details",
        "Read today at 4:32 PM",
        "circle-check",
    ))
    .render()
}

fn failure<const SERVER: bool>() -> Html {
    message(
        "bubble-failure",
        "The build command could not finish.",
        "bubble-error",
    )
    .with_reaction(indicator::<SERVER>(
        "show-error",
        "Show error details",
        "info",
    ))
    .render()
}

fn error_details() -> Html {
    let mut popup = Popover::new("bubble-error-popover", "Build command failed")
        .with_anchor("bubble-show-error");
    popup.open();
    let content = foundation_ui_runtime::html! {
        <Stack width="238" spacing="8">
            <Text id="bubble-error-title">Build command failed</Text>
            <Text id="bubble-error-reason">The workspace lockfile could not be found.</Text>
        </Stack>
    };
    sample_actions::with_class(
        popup.render(content).expect("The failure details are open"),
        "dismiss-on-trigger",
    )
}

fn rich() -> Vec<Html> {
    let file = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="12">
            <Stack id="bubble-preview" class="bubble-preview"/>
            <Stack class="bubble-file-copy" spacing="0">
                <Text id="bubble-file" class="bubble-file-name">{"design-notes.pdf"}</Text>
                <Text id="bubble-metadata" class="bubble-metadata">{"2.4 MB · PDF"}</Text>
            </Stack>
        </Stack>
    };
    vec![
        Bubble::rich("bubble-tile", file).class("bubble-surface bubble-dark bubble-tile").render(),
        message("bubble-paragraph", "A longer message wraps naturally within the bubble's available width, preserving the shared text scale, comfortable reading rhythm, and leading alignment.", "bubble-muted").render(),
    ]
}
