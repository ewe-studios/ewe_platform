//! The four pagers keep independent positions and share a display size.
use super::super::inputs::section;
use super::{row_action, Button, Html, Pagination};
use foundation_ui::components::{visuals::Icon, Radio};

const GROUPS: [(&str, &str, usize); 4] = [
    ("pagination-default", "Default", 10),
    ("pagination", "Visible Pages", 50),
    ("pagination-compact", "Compact Style", 10),
    ("pagination-locked", "Disabled", 10),
];

const SIZES: [(&str, &str, &str); 4] = [
    ("pagination-size-xsmall", "XSmall", "20"),
    ("pagination-size-small", "Small", "24"),
    ("pagination-size-medium", "Medium", "32"),
    ("pagination-size-large", "Large", "32"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Sizes,
    Gap(usize, usize, usize),
}

#[derive(Debug)]
pub(super) struct Pages {
    menu: Option<Menu>,
    pagers: [Pagination; 4],
    changes: usize,
    size: usize,
}
impl Default for Pages {
    fn default() -> Self {
        let initial = [5, 1, 3, 4];
        Self {
            menu: None,
            pagers: std::array::from_fn(|i| {
                Pagination::new(initial[i] - 1, GROUPS[i].2)
                    .expect("Each example starts within its range")
            }),
            changes: 0,
            size: 2,
        }
    }
}

impl Pages {
    pub(super) fn change(&mut self, target: &str) -> bool {
        if target == "pagination-size" {
            self.menu = (self.menu != Some(Menu::Sizes)).then_some(Menu::Sizes);
            return true;
        }
        if let Some(size) = SIZES.iter().position(|(id, _, _)| *id == target) {
            if self.menu != Some(Menu::Sizes) {
                return false;
            }
            self.menu = None;
            self.size = size;
            return true;
        }
        for (i, (prefix, _, total)) in GROUPS[..3].iter().enumerate() {
            let Some(suffix) = target
                .strip_prefix(prefix)
                .and_then(|s| s.strip_prefix('-'))
            else {
                continue;
            };
            let page = &mut self.pagers[i];
            let current = page.current() + 1;
            if suffix.starts_with("ellipsis-") && i != 2 {
                let links = visible(current, *total);
                for pair in links.windows(2) {
                    let start = pair[0] + 1;
                    let end = pair[1];
                    if start < end && suffix == format!("ellipsis-{start}-{end}") {
                        let gap = Menu::Gap(i, start, end);
                        self.menu = (self.menu != Some(gap)).then_some(gap);
                        return true;
                    }
                }
                return false;
            }
            let destination = match suffix {
                _ if suffix.starts_with("hidden-") => {
                    let Some(Menu::Gap(row, start, end)) = self.menu else {
                        return false;
                    };
                    let Ok(number) = suffix[7..].parse::<usize>() else {
                        return false;
                    };
                    if row != i || !(start..end).contains(&number) {
                        return false;
                    }
                    number
                }
                "previous" => current - 1,
                "next" => current + 1,
                _ if i != 2 => {
                    let Some(number) = suffix
                        .strip_prefix("page-")
                        .and_then(|n| n.parse::<usize>().ok())
                    else {
                        continue;
                    };
                    if !visible(current, *total).contains(&number) {
                        return false;
                    }
                    number
                }
                _ => continue,
            };
            if destination > 0 && page.request(destination - 1) {
                self.menu = None;
                self.changes = self.changes.saturating_add(1);
                return true;
            }
            return false;
        }
        false
    }

    fn gap<const SERVER: bool>(&self, index: usize, prefix: &str) -> Option<Html> {
        let Some(Menu::Gap(row, start, end)) = self.menu else {
            return None;
        };
        if index != row {
            return None;
        }
        let items = (start..end)
            .map(|number| {
                let id = format!("{prefix}-hidden-{number}");
                Button::new(id.clone(), number.to_string(), row_action::<SERVER>())
                    .with_value(id)
                    .render(true)
            })
            .collect::<Vec<_>>();
        let height = ((end - start) * 36).min(240).to_string();
        Some(
            foundation_ui_runtime::html! {<Scroll height={height} class="choice-fixed-results">{items}</Scroll>},
        )
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let size = Button::new(
            "pagination-size",
            format!("Size: {}", SIZES[self.size].1),
            row_action::<SERVER>(),
        )
        .with_value("pagination-size")
        .with_utility_classes("input-gallery-size")
        .render(true);
        let choices = (self.menu == Some(Menu::Sizes)).then(|| {
            let options = SIZES
                .iter()
                .enumerate()
                .map(|(index, (id, label, _))| {
                    Radio::new(*id, *label, *id, row_action::<SERVER>())
                        .render(index == self.size, true)
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {<Stack>{options}</Stack>}
        });
        let groups = GROUPS.iter().enumerate().map(|(i,&(prefix,title,total))| {
            let number = self.pagers[i].current()+1;
            let row = controls::<SERVER>(prefix,number,total,SIZES[self.size].2);
            let summary = format!("Page {number} of {total}");
            let id = format!("{prefix}-current");
            let gap = self.gap::<SERVER>(i,prefix);
            let body = foundation_ui_runtime::html! {<Stack align="center">{row}{gap}<Text id={id} class="input-gallery-status">{summary}</Text></Stack>};
            let caption = if total==50 {"Control how many page links remain visible in a larger result set."}else{""};
            section(prefix,title,caption,body)
        }).collect::<Vec<_>>();
        let changes = format!("Page changes: {}", self.changes);
        foundation_ui_runtime::html! {
            <Stack spacing="24">
                <Stack class="input-gallery-toolbar" align="end">{size}{choices}</Stack>
                <Stack spacing="48">{groups}</Stack>
                <Text id="pagination-changes" class="input-gallery-status">{changes}</Text>
            </Stack>
        }
    }
}

fn visible(page: usize, total: usize) -> Vec<usize> {
    let span = if total == 50 {
        if page <= 4 || page >= total - 3 {
            5
        } else {
            7
        }
    } else {
        3
    };
    let first = page.saturating_sub(span / 2).clamp(1, total + 1 - span);
    (1..=total)
        .filter(|value| *value == 1 || *value == total || (first..first + span).contains(value))
        .collect()
}

fn controls<const SERVER: bool>(prefix: &str, page: usize, total: usize, size: &str) -> Html {
    let compact = prefix == "pagination-compact";
    let enabled = prefix != "pagination-locked";
    let button = |suffix: &str, label: &str, available, selected| {
        let id = format!("{prefix}-{suffix}");
        let button = Button::new(id.clone(), label.to_owned(), row_action::<SERVER>())
            .with_value(id.clone())
            .with_selected(selected)
            .with_utility_classes(if selected {
                "pagination-page input-gallery-page input-gallery-current"
            } else {
                "pagination-page input-gallery-page"
            });
        let mut view = button.render(enabled && available);
        view.attributes
            .push(("height".into(), size.to_owned().into()));
        let icon = match label {
            "Previous" => Some(("chevron-left", "ChevronLeft")),
            "Next" => Some(("chevron-right", "ChevronRight")),
            "More pages" => Some(("ellipsis", "Ellipsis")),
            _ => None,
        };
        if let Some((asset, description)) = icon {
            let mut symbol = Icon::new(format!("{id}-icon"), description)
                .render(format!("/explorer-media/{asset}.svg"));
            for key in ["height", "width"] {
                symbol.attributes.push((key.into(), "16".into()));
            }
            let face = match label {
                "Previous" if !compact => {
                    foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="8" align="center">{symbol}<Text>Previous</Text></Stack>}
                }
                "Next" if !compact => {
                    foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="8" align="center"><Text>Next</Text>{symbol}</Stack>}
                }
                _ => symbol,
            };
            let mut layout = button.render_with_content(face, enabled && available);
            layout.children[0]
                .attributes
                .push(("height".into(), size.to_owned().into()));
            if compact || label == "More pages" {
                layout.children[0]
                    .attributes
                    .push(("width".into(), size.to_owned().into()));
            }
            return layout;
        }
        view.attributes
            .push(("width".into(), size.to_owned().into()));
        view
    };
    let mut items = vec![button("previous", "Previous", page > 1, false)];
    if !compact {
        let mut prior = 0;
        for number in visible(page, total) {
            if number > prior + 1 {
                items.push(button(
                    &format!("ellipsis-{}-{number}", prior + 1),
                    "More pages",
                    true,
                    false,
                ));
            }
            items.push(button(
                &format!("page-{number}"),
                &number.to_string(),
                number != page,
                number == page,
            ));
            prior = number;
        }
    }
    items.push(button("next", "Next", page < total, false));
    let id = prefix.to_owned();
    foundation_ui_runtime::html! {<Stack id={id} axis="horizontal" align="center" spacing="4" class="example-wrap">{items}</Stack>}
}
