//! Show fixed attachment examples independently of the editable draft.
use super::{sample_actions, Html, Samples};
use crate::components::{
    messages::{Attachment, AttachmentIcons, AttachmentSize, AttachmentState},
    visuals::Icon,
    Button,
};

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

fn action_button<const SERVER: bool>(key: &str, label: &'static str) -> Button {
    sample_actions::button::<SERVER, Samples<SERVER>>("Attachment", key, label)
}

fn tooltip_for(key: &str) -> Option<&'static str> {
    match key {
        "composer-image-failed" | "composer-file-failed" => Some("Network error · Click to retry"),
        "composer-image-rejected" => Some("Image exceeds 20 MB limit · Remove to send"),
        "composer-file-rejected" => Some("Max file size is 20 MB · Remove to send"),
        _ => None,
    }
}

fn tile<const SERVER: bool>(key: &str) -> Html {
    let id = format!("attachment-{key}");
    let mut card = Attachment::tile(id.clone(), "/explorer-media/sdk.svg")
        .with_icons(AttachmentIcons::from_root("/explorer-media"));
    card = match key {
        "composer-image-uploading" => card.with_state(AttachmentState::Uploading(Some(62))),
        "composer-image-failed" => card
            .with_state(AttachmentState::Failed)
            .with_retry_action(action_button::<SERVER>(&format!("{key}-retry"), "Retry")),
        "composer-image-rejected" => card.with_state(AttachmentState::Rejected),
        "custom-preview" => {
            let mut play = Icon::new(format!("{id}-overlay"), "")
                .with_utility_classes("icon-tint att-ink")
                .render("/explorer-media/play.svg");
            play.attributes
                .extend([("width".into(), "20".into()), ("height".into(), "20".into())]);
            card.with_overlay(play)
        }
        _ => card,
    };
    if key != "custom-preview" {
        card = card.with_remove_action(action_button::<SERVER>(&format!("{key}-remove"), "Remove"));
        if let Some(tip) = tooltip_for(key) {
            card = card.with_tooltip(tip);
        }
    }
    card.render_card()
}

fn chip<const SERVER: bool>(key: &str, title: &'static str, detail: &'static str) -> Html {
    let size = match key {
        "size-large" => AttachmentSize::Large,
        "size-small" => AttachmentSize::Small,
        "size-xsmall" => AttachmentSize::XSmall,
        _ => AttachmentSize::Medium,
    };
    let state = match key {
        "composer-file-uploading" => AttachmentState::Uploading(Some(62)),
        "composer-file-failed" => AttachmentState::Failed,
        "composer-file-rejected" => AttachmentState::Rejected,
        "lifecycle-pending" => AttachmentState::Pending,
        "lifecycle-uploading" => AttachmentState::Uploading(None),
        "lifecycle-processing" => AttachmentState::Processing,
        "lifecycle-complete" => AttachmentState::Complete,
        _ => AttachmentState::Ready,
    };
    let mut icons = AttachmentIcons::from_root("/explorer-media");
    icons.spinner = "/explorer-media/loader.svg".into();
    let mut card = Attachment::file(format!("attachment-{key}"), title, detail)
        .with_size(size)
        .with_state(state)
        .with_icons(icons);
    if key == "composer-file-failed" {
        card = card
            .with_retry_action(action_button::<SERVER>(&format!("{key}-retry"), "Retry"))
            .with_retry_link(action_button::<SERVER>(
                "composer-file-failed-retry-link",
                "Retry",
            ));
    }
    if key == "lifecycle-processing" {
        card = card.with_shimmer_title(true);
    }
    if key == "custom-file" {
        card = card
            .with_media_class("att-accent")
            .with_card_class("att-custom");
    }
    if !matches!(
        key,
        "custom-file" | "lifecycle-processing" | "lifecycle-complete"
    ) {
        card = card.with_remove_action(action_button::<SERVER>(&format!("{key}-remove"), "Remove"));
        if let Some(tip) = tooltip_for(key) {
            card = card.with_tooltip(tip);
        }
    }
    card.render_card()
}

fn preview<const SERVER: bool>() -> Html {
    Attachment::preview(
        "attachment-preview-card",
        "/explorer-media/sdk.svg",
        "sdk-preview.svg",
        "SVG · 1280 × 720",
    )
    .with_open_action(action_button::<SERVER>("preview-card-open", "Open"))
    .with_press_action(
        sample_actions::action::<SERVER, Samples<SERVER>>(),
        sample_actions::value("Attachment", "preview-card"),
    )
    .render_card()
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
        <Scroll id="attachment-composer-row" axis="horizontal" class="att-row">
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
