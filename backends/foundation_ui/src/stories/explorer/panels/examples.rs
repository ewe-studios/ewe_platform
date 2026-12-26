//! Render named sections in the same order as the component gallery.
use crate::components::{Kbd, KbdStyle};
use foundation_ui_runtime::view::template_types::Html;

pub(super) fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let frame = format!("{id}-frame");
    let group = if id.starts_with("tag-") {
        "kit-tag-section"
    } else {
        "kit-section"
    };
    let heading = if let Some(name) = id.strip_prefix("tag-") {
        format!("tag-heading-{name}")
    } else if id.starts_with("kbd-") {
        format!("{id}-title")
    } else {
        format!("{id}-heading")
    };
    let description_id = if id.starts_with("tooltip-") {
        format!("{id}-caption")
    } else {
        format!("{id}-description")
    };
    let title = title.to_owned();
    let caption = (!description.is_empty()).then(|| {
        let text = description.to_owned();
        foundation_ui_runtime::html! { <Text id={description_id} class="kit-caption">{text}</Text> }
    });
    foundation_ui_runtime::html! {
        <Stack class={group}>
            <Text id={heading} class="kit-title">{title}</Text>
            {caption}
            <Stack id={frame} class="example-frame" align="center">{body}</Stack>
        </Stack>
    }
}

fn keycap(id: &str, apple: &'static str, other: &'static str, outlined: bool) -> Html {
    let id = format!("kbd-{id}");
    let label = if cfg!(target_os = "macos") {
        apple
    } else {
        other
    };
    let style = if outlined {
        KbdStyle::Outlined
    } else {
        KbdStyle::Plain
    };
    let utility = if outlined {
        "explorer-keycap"
    } else {
        "explorer-keycap keycap-plain"
    };
    let utility = if cfg!(target_os = "macos") {
        format!("{utility} {id}-width")
    } else {
        utility.to_owned()
    };
    Kbd::new(id, label)
        .with_style(style)
        .with_utility_classes(utility)
        .render()
}

pub(super) fn keyboard() -> Html {
    let letters = |prefix: &str, outline| {
        [
            keycap(&format!("{prefix}shift-p"), "⇧⌘P", "Shift+Win+P", outline),
            keycap(&format!("{prefix}control-t"), "⌃⌘T", "Ctrl+Win+T", outline),
        ]
    };
    let mut plain = letters("", false).to_vec();
    plain.extend([
        keycap("minus", "⌘-", "Win+-", false),
        keycap("plus", "⌘+", "Win++", false),
        keycap("escape", "⎋", "Esc", false),
        keycap("backspace", "⌫", "Backspace", false),
        keycap("slash", "/", "/", false),
        keycap("enter", "⏎", "Enter", false),
    ]);
    let mut outlined = letters("outlined-", true).to_vec();
    outlined.push(keycap("outlined-enter", "⏎", "Enter", true));
    let labels = [
        ("esc", "Esc"),
        ("range", "⌘1–9"),
        ("arrows", "↑↓"),
        ("choice", "Enter / Tab"),
    ]
    .map(|(id, label)| keycap(&format!("label-{id}"), label, label, id == "choice"))
    .to_vec();
    let row = |items: Vec<Html>| {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="8" class="example-wrap">{items}</Stack>
        }
    };
    let defaults = kbd_section(
        "kbd-default",
        "Default",
        "Displays single keys and multi-key shortcuts.",
        row(plain),
    );
    let outline = kbd_section(
        "kbd-outlined",
        "Outlined",
        "An outlined treatment adds emphasis on dense surfaces.",
        row(outlined),
    );
    let labels = kbd_section(
        "kbd-label",
        "Label",
        "Shows text that is not a single keystroke, such as a range or a choice of keys.",
        row(labels),
    );
    foundation_ui_runtime::html! {
        <Stack id="kbd-hints" spacing="48">{defaults}{outline}{labels}</Stack>
    }
}

fn kbd_section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let frame = format!("{id}-frame");
    let heading = format!("{id}-title");
    let description_id = format!("{id}-description");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-kbd-section" spacing="0">
            <Text id={heading} class="kit-kbd-title">{title}</Text>
            <Text id={description_id} class="kit-kbd-description">{description}</Text>
            <Stack id={frame} class="kit-kbd-frame" align="center">{body}</Stack>
        </Stack>
    }
}
