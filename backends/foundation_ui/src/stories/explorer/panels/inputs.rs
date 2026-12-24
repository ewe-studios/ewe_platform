//! Keep section captions, headings and frames together across the three input galleries.
use super::Html;

pub(super) fn section(prefix: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = if prefix.starts_with("rating-") {
        format!("{prefix}-title")
    } else {
        format!("{prefix}-heading")
    };
    let frame = format!("{prefix}-frame");
    let frame_class = if prefix.starts_with("pagination") {
        "input-gallery-frame input-gallery-pages"
    } else {
        "input-gallery-frame"
    };
    let title = title.to_owned();
    let caption = (!description.is_empty()).then(|| {
        let id = format!("{prefix}-description");
        let text = description.to_owned();
        foundation_ui_runtime::html! {<Text id={id} class="input-gallery-description">{text}</Text>}
    });
    foundation_ui_runtime::html! {
       <Stack spacing="0">
          <Text id={heading} class="input-gallery-title">{title}</Text>
          {caption}
          <Stack id={frame} class={frame_class} align="center">{body}</Stack>
       </Stack>
    }
}
