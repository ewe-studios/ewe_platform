//! Show fixed attachment examples independently of the editable draft.
use super::{sample_actions, Html, Samples};
use foundation_ui::components::{visuals::Icon, Button};

pub(super) fn feedback(command: &str) -> Option<&'static str> {
    match command {
        "composer-image-failed-retry" => Some("Retrying photo.png…"),
        "composer-file-failed-retry" | "composer-file-failed-retry-link" => {
            Some("Retrying Q3 statement.pdf…")
        }
        "preview-card" => Some("Opening sdk-preview.svg…"),
        "preview-card-open" => Some("Opened sdk-preview.svg"),
        _ => None,
    }
}

fn button<const SERVER: bool>(key: &str, label: &'static str, class: &'static str) -> Button {
    sample_actions::button::<SERVER, Samples<SERVER>>("Attachment", key, label)
        .with_utility_classes(class)
}

fn icon(id: String, name: &str, size: &'static str, class: &str) -> Html {
    let mut node = Icon::new(id, "")
        .with_utility_classes(format!("icon-tint {class}"))
        .render(format!("/explorer-media/{name}.svg"));
    for dim in ["width", "height"] {
        node.attributes.push((dim.into(), size.into()));
    }
    node
}

fn artwork(key: &str, size: &'static str) -> Html {
    let id = format!("attachment-{key}-media");
    foundation_ui_runtime::html! {<Image id={id} source="/explorer-media/sdk.svg" class="att-cover" width={size} height={size}/>}
}

fn removable<const SERVER: bool>(key: &str, card: Html) -> Html {
    let command = format!("{key}-remove");
    let cross = icon(
        format!("attachment-{command}-icon"),
        "close",
        "10",
        "att-ink",
    );
    let remove = button::<SERVER>(&command, "Remove", "att-button att-remove")
        .render_with_content(cross, true);
    let tip = match key {
        "composer-image-failed" | "composer-file-failed" => Some("Network error · Click to retry"),
        "composer-image-rejected" => Some("Image exceeds 20 MB limit · Remove to send"),
        "composer-file-rejected" => Some("Max file size is 20 MB · Remove to send"),
        _ => None,
    }
    .map(|text| {
        let id = format!("attachment-{key}-tooltip");
        foundation_ui_runtime::html! {<Text id={id} class="hover-tooltip att-tooltip">{text}</Text>}
    });
    foundation_ui_runtime::html! {
        <Stack class="hover-group att-wrapper">
            {card}
            <Stack class="hover-only att-remove-anchor">{remove}</Stack>
            {tip}
        </Stack>
    }
}

fn ring(key: &str, style: &str) -> Html {
    let id = format!("attachment-{key}-ring");
    let class = format!("progress-ring att-ring {style}");
    foundation_ui_runtime::html! {<Stack id={id} class={class} value="62"/>}
}

fn retry<const SERVER: bool>(key: &str, image: bool) -> Html {
    let command = format!("{key}-retry");
    let size = if image { "12" } else { "20" };
    let class = if image {
        "att-button att-retry-image"
    } else {
        "att-button att-retry-file"
    };
    let arrow = icon(
        format!("attachment-{command}-icon"),
        "refresh-cw",
        size,
        "att-error",
    );
    button::<SERVER>(&command, "Retry", class).render_with_content(arrow, true)
}

fn tile<const SERVER: bool>(key: &str) -> Html {
    let media = artwork(key, "56");
    let id = format!("attachment-{key}");
    let layer = match key {
        "composer-image-uploading" => Some(("att-layer att-upload", ring(key, "att-white"))),
        "composer-image-failed" => Some(("att-layer att-failure", retry::<SERVER>(key, true))),
        "composer-image-rejected" => Some((
            "att-layer att-failure",
            icon(format!("{id}-icon"), "ban", "20", "att-white"),
        )),
        "custom-preview" => Some((
            "att-layer",
            icon(format!("{id}-overlay"), "play", "20", "att-ink"),
        )),
        _ => None,
    };
    let overlay = layer.map(|(class, item)| {
        foundation_ui_runtime::html! {<Stack class={class} align="center">{item}</Stack>}
    });
    let card =
        foundation_ui_runtime::html! {<Stack id={id} class="att-tile">{media}{overlay}</Stack>};
    if key == "custom-preview" {
        card
    } else {
        removable::<SERVER>(key, card)
    }
}

fn metadata<const SERVER: bool>(
    key: &str,
    title: &'static str,
    description: &'static str,
    size: &str,
) -> Html {
    let a = format!("attachment-{key}-title");
    let b = format!("attachment-{key}-description");
    let extra = if key == "lifecycle-processing" {
        "shimmer shimmer-running att-shimmer"
    } else {
        ""
    };
    let title_style = format!("att-line att-ink att-title-{size} {extra}");
    let color = if key.ends_with("-failed") || key.ends_with("-rejected") {
        "att-error"
    } else {
        "att-muted"
    };
    let style = format!("att-line att-detail-{size} {color}");
    let detail = foundation_ui_runtime::html! {<Text id={b} class={style}>{description}</Text>};
    let detail = if key == "composer-file-failed" {
        let link = button::<SERVER>(
            "composer-file-failed-retry-link",
            "Retry",
            "att-button att-error att-link",
        )
        .render(true);
        foundation_ui_runtime::html! {<Stack axis="horizontal" align="center" spacing="4">{detail}<Text class="att-error">{"·"}</Text>{link}</Stack>}
    } else {
        detail
    };
    let class = if key == "preview-card" {
        "att-wide"
    } else {
        "att-content"
    };
    foundation_ui_runtime::html! {
        <Stack class={class} spacing="2">
            <Text id={a} class={title_style}>{title}</Text>{detail}
        </Stack>
    }
}

fn chip<const SERVER: bool>(key: &str, title: &'static str, detail: &'static str) -> Html {
    let (size, dimension) = match key {
        "size-large" => ("large", "24"),
        "size-small" => ("small", "16"),
        "size-xsmall" => ("xsmall", "14"),
        _ => ("medium", "20"),
    };
    let id = format!("attachment-{key}");
    let symbol = format!("{id}-icon");
    let content = match key {
        "composer-file-uploading" => ring(key, "att-ink"),
        "composer-file-failed" => retry::<SERVER>(key, false),
        "composer-file-rejected" => icon(symbol, "ban", "20", "att-error"),
        "lifecycle-uploading" | "lifecycle-processing" => {
            icon(symbol, "spinner", "20", "spinner-ring att-ink")
        }
        "lifecycle-complete" => icon(symbol, "circle-check", "20", "att-success"),
        _ => icon(symbol, "file-text", dimension, "att-ink"),
    };
    let media_id = format!("{id}-media");
    let tint = if key == "custom-file" {
        "att-accent"
    } else {
        "att-subtle"
    };
    let media_style = format!("att-media att-media-{size} {tint}");
    let copy = metadata::<SERVER>(key, title, detail, size);
    let variant = match key {
        "custom-file" => "att-custom",
        "lifecycle-pending" => "att-pending",
        "composer-file-failed" | "composer-file-rejected" => "att-invalid",
        _ => "",
    };
    let style = format!("att-file att-file-{size} {variant}");
    let bar = (key == "composer-file-uploading").then(|| {
        foundation_ui_runtime::html! {
            <Stack id="attachment-composer-file-uploading-bar" class="att-bar"/>
        }
    });
    let card = foundation_ui_runtime::html! {
        <Stack id={id} class={style} axis="horizontal" align="center">
            <Stack id={media_id} class={media_style} align="center">{content}</Stack>{copy}{bar}
        </Stack>
    };
    if matches!(
        key,
        "custom-file" | "lifecycle-processing" | "lifecycle-complete"
    ) {
        card
    } else {
        removable::<SERVER>(key, card)
    }
}

fn preview<const SERVER: bool>() -> Html {
    let media = artwork("preview-card", "102");
    let open = button::<SERVER>("preview-card-open", "Open", "att-button att-open").render(true);
    let copy = metadata::<SERVER>(
        "preview-card",
        "sdk-preview.svg",
        "SVG · 1280 × 720",
        "medium",
    );
    let mut card = foundation_ui_runtime::html! {
        <Stack id="attachment-preview-card" class="pressable att-preview" spacing="10">
            {media}{copy}{open}
        </Stack>
    };
    card.attributes.extend([
        (
            "value".into(),
            sample_actions::value("Attachment", "preview-card").into(),
        ),
        (
            "ewe:on:tap".into(),
            sample_actions::action::<SERVER, Samples<SERVER>>().into(),
        ),
    ]);
    card
}

fn section(key: &str, title: &'static str, description: &'static str, content: Html) -> Html {
    let a = format!("attachment-{key}-title");
    let b = format!("attachment-{key}-description");
    let frame = format!("attachment-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="att-wide">
            <Text id={a} class="att-heading">{title}</Text>
            <Text id={b} class="att-caption">{description}</Text>
            <Stack id={frame} class="att-frame" align="center">
                <Stack class="att-column" align="center">{content}</Stack>
            </Stack>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(feedback: Option<&'static str>) -> Html {
    let cards = vec![
        tile::<SERVER>("composer-image"),
        tile::<SERVER>("composer-image-uploading"),
        tile::<SERVER>("composer-image-failed"),
        tile::<SERVER>("composer-image-rejected"),
        chip::<SERVER>("composer-file", "Q3 statement.pdf", "PDF · 1.2 MB"),
        chip::<SERVER>(
            "composer-file-uploading",
            "Q3 statement.pdf",
            "Uploading · 62%",
        ),
        chip::<SERVER>("composer-file-failed", "Q3 statement.pdf", "Upload failed"),
        chip::<SERVER>(
            "composer-file-rejected",
            "accessibility-review-and-keyboard-navigation-findings.xlsx",
            "Exceeds 20 MB limit",
        ),
    ];
    let row = foundation_ui_runtime::html! {
        <Scroll id="attachment-composer-row" class="att-row">
            <Stack axis="horizontal" spacing="12" class="att-scroll-content">{cards}</Stack>
        </Scroll>
    };
    let composer = section(
        "composer",
        "Composer",
        "Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control.",
        row,
    );
    let cards = vec![
        chip::<SERVER>("lifecycle-pending", "meeting-notes.pdf", "Ready to upload"),
        chip::<SERVER>("lifecycle-uploading", "design-assets.zip", "Uploading"),
        chip::<SERVER>(
            "lifecycle-processing",
            "transcript.pdf",
            "Processing document",
        ),
        chip::<SERVER>(
            "lifecycle-complete",
            "published-report.pdf",
            "Uploaded · 1.8 MB",
        ),
    ];
    let lifecycle = section(
        "lifecycle",
        "Lifecycle",
        "The states the composer row does not show: pending, an upload without a known percentage, processing with a custom shimmer, and a completed file.",
        foundation_ui_runtime::html!{<Stack align="center" spacing="12">{cards}</Stack>},
    );
    let preview = section(
        "preview",
        "Preview card",
        "A vertical card puts the preview above the metadata; actions sit over its upper trailing corner and stay clickable above the whole-card click.",
        preview::<SERVER>(),
    );
    let cards = vec![
        chip::<SERVER>("size-large", "large.pdf", "Large · PDF · 3.1 MB"),
        chip::<SERVER>("size-medium", "medium.pdf", "Medium · PDF · 2.4 MB"),
        chip::<SERVER>("size-small", "small.csv", "Small · CSV · 840 KB"),
        chip::<SERVER>("size-xsmall", "xsmall.txt", "XSmall · TXT · 4 KB"),
    ];
    let sizes = section(
        "sizes",
        "Sizes",
        "One geometry scale per named size: card, media box and type move together.",
        foundation_ui_runtime::html! {<Stack align="center" spacing="12">{cards}</Stack>},
    );
    let file = chip::<SERVER>("custom-file", "custom-theme.json", "JSON · 16 KB");
    let tile = tile::<SERVER>("custom-preview");
    let custom = section(
        "custom",
        "Custom style",
        "Every public part takes style refinements, and an overlay is painted above the preview and any status scrim.",
        foundation_ui_runtime::html!{<Stack class="att-wide" align="center" spacing="12">{file}{tile}</Stack>},
    );
    let notification = feedback.map(|text| {
        foundation_ui_runtime::html! {
            <Stack class="att-toast"><Text id="attachment-notification">{text}</Text></Stack>
        }
    });
    foundation_ui_runtime::html! {<Stack class="att-wide" spacing="40">{composer}{lifecycle}{preview}{sizes}{custom}{notification}</Stack>}
}
