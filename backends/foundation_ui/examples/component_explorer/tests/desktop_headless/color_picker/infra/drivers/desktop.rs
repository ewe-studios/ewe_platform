//! Operate the visible catalog and the mounted color controls.
use crate::color_picker::protocol::{Choice, Page, Picker, Size};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
mod reading;

pub(in crate::color_picker) struct Fixture(Desktop);
impl Fixture {
    pub(in crate::color_picker) async fn new(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Read theme"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        host.redraw();
        let mut fixture = Self(Desktop {
            host,
            marks: Vec::new(),
        });
        if fixture
            .0
            .host
            .named_bounds("component-results-scroll")
            .is_none()
        {
            fixture
                .0
                .point("catalog-components", true)
                .expect("Open all components");
        }
        fixture
    }
    pub(in crate::color_picker) fn driver(&mut self) -> &mut impl Picker {
        &mut self.0
    }
}
struct Desktop {
    host: HeadlessDesktop,
    marks: Vec<(Size, String)>,
}
impl Desktop {
    fn settle(&mut self) -> Result<(), String> {
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)
    }
    fn point(&mut self, name: &str, click: bool) -> Result<(), String> {
        let center = self
            .host
            .named_bounds(name)
            .ok_or_else(|| format!("Locate {name}"))?
            .center();
        if center.x <= px(0.)
            || center.x >= px(1141.)
            || center.y <= px(0.)
            || center.y >= px(1399.)
        {
            return Err(format!("Outside the viewport {name} at {center:?}"));
        }
        if click {
            self.host.pointer_press(center);
            self.host.pointer_release(center);
        } else {
            self.host.pointer_hover(center);
        }
        self.settle()
    }
    fn edit(&mut self, digits: &str) -> Result<(), String> {
        self.point("color-picker-hex", true)?;
        self.host.press_key(if cfg!(target_os = "macos") {
            "cmd-a"
        } else {
            "ctrl-a"
        });
        self.host.press_key("left");
        self.host.press_key("right");
        for _ in digits.chars() {
            self.host.press_key("shift-right");
        }
        for ch in digits.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.settle()
    }
    fn resize(&mut self, size: Size) -> Result<(), String> {
        self.point("color-picker-size", true)?;
        self.marks = [
            (Size::XSmall, "xs"),
            (Size::Small, "sm"),
            (Size::Medium, "md"),
            (Size::Large, "lg"),
        ]
        .into_iter()
        .filter_map(|(label, key)| {
            self.host
                .named_menu_mark(&format!("color-picker-size-{key}"))
                .map(|mark| (label, mark))
        })
        .collect();
        let key = match size {
            Size::XSmall => "xs",
            Size::Small => "sm",
            Size::Medium => "md",
            Size::Large => "lg",
        };
        self.point(&format!("color-picker-size-{key}"), true)
    }
}
impl Picker for Desktop {
    fn find_picker(&mut self) -> Result<(), String> {
        let area = self
            .host
            .named_bounds("component-results-scroll")
            .ok_or("Find component list")?;
        let card = self
            .host
            .named_bounds("ColorPicker")
            .ok_or("Find ColorPicker")?;
        if !area.contains(&card.center()) {
            self.host.scroll_to_offset(
                "component-results-scroll",
                area.center().y - card.center().y,
            );
            self.settle()?;
        }
        if !self
            .host
            .named_bounds("ColorPicker")
            .is_some_and(|b| area.contains(&b.center()))
        {
            return Err("ColorPicker is outside the result list".into());
        }
        Ok(())
    }
    fn perform(&mut self, choice: Choice) -> Result<(), String> {
        let id = match choice {
            Choice::SearchPickers => {
                self.point("panel-side-search", true)?;
                for key in "picker".chars() {
                    self.host.press_key(&key.to_string());
                }
                self.host.press_key("enter");
                return self.settle();
            }
            Choice::SelectPicker => return self.point("panel-side-ColorPicker", true),
            Choice::Gallery => return self.point("ColorPicker", true),
            Choice::Accent => "accent",
            Choice::FirstText => "first-value",
            Choice::FirstCaret => "first-caret",
            Choice::SecondText => "second-value",
            Choice::ChooseGreen => "shade-22c55e",
            Choice::FeaturedRed => "swatch-dc2626",
            Choice::PreviewBlue => return self.point("color-picker-swatch-60a5fa", false),
            Choice::ChooseRed => "shade-ef4444",
            Choice::Channels => "hsla",
            Choice::PreviewRed => return self.point("color-picker-shade-ef4444", false),
            Choice::LeaveRed => return self.point("color-picker-palette", false),
            Choice::TypeRed => return self.edit("ff0000"),
            Choice::TypeInvalid => return self.edit("gg"),
            Choice::Confirm | Choice::Escape => {
                self.host.press_key(if matches!(choice, Choice::Confirm) {
                    "enter"
                } else {
                    "escape"
                });
                return self.settle();
            }
            Choice::Resize(size) => return self.resize(size),
        };
        self.point(&format!("color-picker-{id}"), true)
    }
    fn read(&mut self) -> Page {
        self.snapshot()
    }
}
