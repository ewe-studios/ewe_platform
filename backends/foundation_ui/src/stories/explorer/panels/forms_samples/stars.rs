//! Share the default score with the color sample. The disabled score stays fixed.
use super::{action, Button, Html, Rating};
use crate::components::Radio;

fn rating_section(prefix: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{prefix}-title");
    let frame = format!("{prefix}-frame");
    let title = title.to_owned();
    let caption = (!description.is_empty()).then(|| {
        let id = format!("{prefix}-description");
        let text = description.to_owned();
        foundation_ui_runtime::html! {<Text id={id} class="rating-description">{text}</Text>}
    });
    foundation_ui_runtime::html! {
       <Stack spacing="0">
          <Text id={heading} class="rating-title">{title}</Text>
          {caption}
          <Stack id={frame} class="rating-frame" align="center">{body}</Stack>
       </Stack>
    }
}

const SIZES: [(&str, &str, usize); 4] = [
    ("rating-size-extra-small", "XSmall", 12),
    ("rating-size-small", "Small", 16),
    ("rating-size-medium", "Medium", 20),
    ("rating-size-large", "Large", 28),
];

#[derive(Debug)]
pub(super) struct Stars {
    sizing: bool,
    default: usize,
    color: usize,
    size: usize,
    changes: usize,
}

impl Default for Stars {
    fn default() -> Self {
        Self {
            sizing: false,
            default: 3,
            color: 3,
            size: 2,
            changes: 0,
        }
    }
}
impl Stars {
    pub(super) fn activate(&mut self, field: &str) -> bool {
        if field == "rating-size" {
            self.sizing = !self.sizing;
            return true;
        }
        if let Some(index) = SIZES.iter().position(|(id, _, _)| *id == field) {
            if !self.sizing {
                return false;
            }
            self.sizing = false;
            self.size = index;
            return true;
        }
        let Some((group, value)) = field.rsplit_once('-') else {
            return false;
        };
        let Ok(star @ 1..=5) = value.parse::<usize>() else {
            return false;
        };
        let next = |current| if star <= current { star - 1 } else { star };
        match group {
            "rating-stars" => {
                self.default = next(self.default);
                self.color = self.default;
            }
            "rating-green" => self.color = next(self.color),
            _ => return false,
        }
        self.sizing = false;
        self.changes = self.changes.saturating_add(1);
        true
    }

    fn row<const SERVER: bool>(&self, id: &'static str, label: &'static str, value: usize) -> Html {
        let editable = id != "rating-disabled";
        let (tone, outline) = if !editable {
            ("rating-green-disabled", "rating-outline-disabled")
        } else if id == "rating-stars" {
            ("rating-gold", "rating-outline")
        } else {
            ("rating-green", "rating-outline")
        };
        let side = SIZES[self.size].2;
        let labels = [
            "Rate 1 out of 5",
            "Rate 2 out of 5",
            "Rate 3 out of 5",
            "Rate 4 out of 5",
            "Rate 5 out of 5",
        ];
        let mut rating = Rating::new(id, label, action::<SERVER>(), labels.map(Into::into))
            .with_spacing(0)
            .with_id_values()
            .with_property_updates()
            .with_cumulative_selection()
            .with_star_icons(
                "/explorer-media/star-fill.svg",
                "/explorer-media/star.svg",
                tone,
                outline,
                u16::try_from(side).expect("Star side fits u16"),
            );
        if SERVER {
            rating = rating.with_action_state();
        }
        rating.render(value, editable)
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let choices = self.sizing.then(|| {
            let items = SIZES
                .iter()
                .enumerate()
                .map(|(i, (key, label, _))| {
                    let radio = Radio::new(*key, *label, *key, action::<SERVER>());
                    let radio = if SERVER {
                        radio.with_action_state()
                    } else {
                        radio
                    };
                    radio.render(i == self.size, true)
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {<Stack>{items}</Stack>}
        });
        let size = Button::new(
            "rating-size",
            format!("Size: {}", SIZES[self.size].1),
            action::<SERVER>(),
        )
        .with_value("rating-size")
        .with_utility_classes("rating-size-btn")
        .render(true);
        let editable = rating_section(
            "rating-stars",
            "Default",
            "Select a value directly from the rating.",
            self.row::<SERVER>("rating-stars", "Default", self.default),
        );
        let disabled = rating_section(
            "rating-disabled",
            "Disabled",
            "",
            self.row::<SERVER>("rating-disabled", "Disabled", 2),
        );
        let color = rating_section(
            "rating-green",
            "Color",
            "",
            self.row::<SERVER>("rating-green", "Color", self.color),
        );
        let changes = format!("Rating changes: {}", self.changes);
        foundation_ui_runtime::html! {
            <Stack spacing="10">
                <Stack class="input-gallery-toolbar rating-toolbar" align="end">{size}{choices}</Stack>
                <Stack spacing="36">{editable}{disabled}{color}</Stack>
                <Text id="rating-changes" class="input-gallery-status">{changes}</Text>
            </Stack>
        }
    }
}
