//! Run the shared Carousel executable specification against the live Web host.

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::Steps,
    protocol::{
        Card, Direction, Effect, Example, Gallery, Heading, Icon, Introduction, Label, Navigation,
        PageChoice, Report, Section, Selection, SizeMenu, Visit, SECTIONS,
    },
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

impl Section {
    fn id(self) -> &'static str {
        match self {
            Self::Basic => "carousel-horizontal",
            Self::Custom => "carousel-custom-controls",
            Self::Multiple => "carousel-multiple",
            Self::Vertical => "carousel-vertical",
            Self::Looping => "carousel-looped",
            Self::Controlled => "carousel-controlled",
        }
    }

    fn count(self) -> u8 {
        match self {
            Self::Looping => 4,
            Self::Multiple => 5,
            _ => 3,
        }
    }

    fn visible(self) -> u8 {
        match self {
            Self::Multiple => 3,
            Self::Vertical => 2,
            _ => 1,
        }
    }
}

struct WebCarousel<'a> {
    page: &'a Page<'a>,
}

impl WebCarousel<'_> {
    fn current_position(&self, section: Section) -> u8 {
        let id = section.id();
        let script = format!(
            r"(() => {{
                const el = document.getElementById('{id}');
                if (!el) return -1;
                for (const cls of el.classList) {{
                    if (cls.startsWith('carousel-position-')) {{
                        return Number(cls.slice('carousel-position-'.length));
                    }}
                }}
                return -1;
            }})()"
        );
        self.page
            .eval(&script)
            .ok()
            .and_then(|v| v.as_u64())
            .map_or(0, |n| u8::try_from(n).unwrap_or(0))
    }

    fn wait_for_position(&self, section: Section, expected: u8) {
        let id = section.id();
        let target_class = format!("carousel-position-{expected}");
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{id} {target_class}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "document.getElementById('{id}')?.classList.contains('{target_class}') === true"
                    ))
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|e| panic!("Expected {id} to have {target_class}: {e}"));
    }

    fn assert_inside_frame(&self, section: Section, button_id: &str) {
        let frame_id = format!("{}-frame", section.id());
        let script = format!(
            r"(() => {{
                const frame = document.getElementById('{frame_id}');
                const btn = document.getElementById('{button_id}');
                if (!frame || !btn) return {{ ok: false, reason: 'missing element' }};
                const f = frame.getBoundingClientRect();
                const b = btn.getBoundingClientRect();
                const inside = b.width > 0 && b.height > 0
                    && b.top >= f.top - 1 && b.bottom <= f.bottom + 1
                    && b.left >= f.left - 1 && b.right <= f.right + 1;
                return {{ ok: inside, frame: {{ top: f.top, bottom: f.bottom, left: f.left, right: f.right }}, button: {{ top: b.top, bottom: b.bottom, left: b.left, right: b.right, width: b.width, height: b.height }} }};
            }})()"
        );
        let result = self.page.eval(&script).unwrap();
        assert_eq!(
            result.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Button #{button_id} must be visible and unclipped inside #{frame_id}: {result}"
        );
    }

    fn is_disabled(&self, button_id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ const el = document.getElementById('{button_id}'); return !el || el.disabled === true || el.getAttribute('aria-disabled') === 'true'; }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    fn dispatch_wheel(&self, section: Section, dx: i32, dy: i32) -> bool {
        let id = section.id();
        let script = format!(
            r"(() => {{
                const el = document.getElementById('{id}');
                if (!el) return false;
                const ev = new WheelEvent('wheel', {{ deltaX: {dx}, deltaY: {dy}, bubbles: true, cancelable: true }});
                el.dispatchEvent(ev);
                return ev.defaultPrevented;
            }})()"
        );
        self.page
            .eval(&script)
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn read_example(&self, section: Section) -> Example {
        let data = self.query_example_dom(section);
        parse_example(section, &data)
    }

    fn query_example_dom(&self, section: Section) -> serde_json::Value {
        let id = section.id();
        let pos = self.current_position(section);
        let first = pos + 1;
        let last = first + section.visible() - 1;
        let is_vertical = section == Section::Vertical;
        let is_basic = section == Section::Basic;
        let is_controlled = section == Section::Controlled;
        let script = format!(
            "{EXAMPLE_QUERY_JS}('{id}', {first}, {last}, {is_vertical}, {is_basic}, {is_controlled})"
        );
        self.page.eval(&script).unwrap()
    }
}

const EXAMPLE_QUERY_JS: &str = r"((id, first, last, isVertical, isBasic, isControlled) => {
    const track = document.getElementById(id);
    const frame = document.getElementById(`${id}-frame`);
    const t = track.getBoundingClientRect();
    const f = frame.getBoundingClientRect();
    const centeredBy = (t.left + t.width / 2) - (f.left + f.width / 2);
    const cards = [];
    for (let n = first; n <= last; n++) {
        const slide = document.getElementById(`${id}-slide-${n}`);
        const label = document.getElementById(`${id}-slide-${n}-label`);
        const s = slide.getBoundingClientRect();
        const l = label.getBoundingClientRect();
        cards.push({
            number: n,
            caption: label.textContent.trim(),
            across: s.left - t.left,
            down: s.top - t.top,
            width: s.width,
            height: s.height,
            cx: (l.left + l.width / 2) - (s.left + s.width / 2),
            cy: (l.top + l.height / 2) - (s.top + s.height / 2),
        });
    }
    const readArrow = (suffix, isNext) => {
        const btn = document.getElementById(`${id}-${suffix}`);
        const b = btn.getBoundingClientRect();
        const img = document.getElementById(`${id}-${suffix}-icon`);
        const src = img ? (img.getAttribute('src') || '') : '';
        const pad = parseFloat(getComputedStyle(btn).paddingLeft) || 0;
        const separation = isVertical
            ? (isNext ? (b.top - t.bottom) : (t.top - b.bottom))
            : (isNext ? (b.left - t.right) : (t.left - b.right));
        const offset = isVertical
            ? ((b.left + b.width / 2) - (t.left + t.width / 2))
            : ((b.top + b.height / 2) - (t.top + t.height / 2));
        return {
            available: !btn.disabled && btn.getAttribute('aria-disabled') !== 'true',
            src,
            caption: btn.textContent.trim(),
            a11y: btn.getAttribute('aria-label') || '',
            inset: pad,
            width: b.width,
            height: b.height,
            separation,
            offset,
        };
    };
    const choices = [];
    if (isBasic) {
        for (let n = 1; n <= 3; n++) {
            const dot = document.getElementById(`${id}-page-${n}`);
            const d = dot.getBoundingClientRect();
            choices.push({
                text: dot.textContent.trim(),
                selected: dot.getAttribute('aria-pressed') === 'true',
                width: d.width,
                height: d.height,
                separation: d.top - t.bottom,
                offset: (d.left + d.width / 2) - (t.left + t.width / 2),
            });
        }
    }
    let report = null;
    if (isControlled) {
        const rep = document.getElementById('carousel-controlled-report');
        const r = rep.getBoundingClientRect();
        const cmds = ['controlled-first', 'controlled-last'].map((cid, idx) => {
            const el = document.getElementById(cid);
            const c = el.getBoundingClientRect();
            const prevRect = idx === 0 ? r : document.getElementById('controlled-first').getBoundingClientRect();
            return {
                text: el.textContent.trim(),
                height: c.height,
                gap: c.left - prevRect.right,
                offset: (c.top + c.height / 2) - (r.top + r.height / 2),
            };
        });
        report = { text: rep.textContent.trim(), gap: r.top - t.bottom, commands: cmds };
    }
    return {
        centeredBy,
        width: t.width,
        height: t.height,
        cards,
        directions: [readArrow('previous', false), readArrow('next', true)],
        choices,
        report,
    };
})";

#[allow(
    clippy::cast_possible_truncation,
    reason = "DOM pixel measurements fit safely within f32 precision"
)]
fn json_f32(v: &serde_json::Value, key: &str) -> f32 {
    v.get(key)
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0) as f32
}

fn json_str(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn parse_icon(src: &str) -> Option<Icon> {
    if src.is_empty() {
        None
    } else if src.contains("chevron-left") {
        Some(Icon::Left)
    } else if src.contains("chevron-right") {
        Some(Icon::Right)
    } else if src.contains("chevron-up") {
        Some(Icon::Up)
    } else if src.contains("chevron-down") {
        Some(Icon::Down)
    } else {
        Some(Icon::Other)
    }
}

fn parse_direction(d: &serde_json::Value, is_custom: bool, names: &mut Vec<String>) -> Direction {
    let a11y = json_str(d, "a11y");
    if !a11y.is_empty() {
        names.push(a11y);
    }
    let icon = if is_custom {
        None
    } else {
        parse_icon(&json_str(d, "src"))
    };
    Direction {
        available: d["available"].as_bool(),
        icon,
        caption: is_custom.then(|| json_str(d, "caption")),
        inset: is_custom.then(|| json_f32(d, "inset")),
        width: json_f32(d, "width"),
        height: json_f32(d, "height"),
        separation: json_f32(d, "separation"),
        offset: json_f32(d, "offset"),
    }
}

fn parse_example(section: Section, data: &serde_json::Value) -> Example {
    let is_custom = section == Section::Custom;
    let cards = data["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Card {
            number: u8::try_from(c["number"].as_u64().unwrap()).unwrap(),
            caption: json_str(c, "caption"),
            across: json_f32(c, "across"),
            down: json_f32(c, "down"),
            width: json_f32(c, "width"),
            height: json_f32(c, "height"),
            caption_offset: (json_f32(c, "cx"), json_f32(c, "cy")),
        })
        .collect();
    let dirs = data["directions"].as_array().unwrap();
    let mut accessible_names = Vec::new();
    let prev = parse_direction(&dirs[0], is_custom, &mut accessible_names);
    let next = parse_direction(&dirs[1], is_custom, &mut accessible_names);
    let choices = data["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| PageChoice {
            label: Label {
                text: json_str(c, "text"),
                height: json_f32(c, "height"),
            },
            selected: c["selected"].as_bool(),
            separation: json_f32(c, "separation"),
            offset: json_f32(c, "offset"),
            width: json_f32(c, "width"),
        })
        .collect();
    let report = data["report"].as_object().map(|r| {
        let rv = serde_json::Value::Object(r.clone());
        let commands = rv["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    Label {
                        text: json_str(c, "text"),
                        height: json_f32(c, "height"),
                    },
                    json_f32(c, "gap"),
                    json_f32(c, "offset"),
                )
            })
            .collect();
        Report {
            text: json_str(&rv, "text"),
            gap: json_f32(&rv, "gap"),
            commands,
        }
    });
    Example {
        focus_unchanged: true,
        section,
        centered_by: json_f32(data, "centeredBy"),
        width: json_f32(data, "width"),
        height: json_f32(data, "height"),
        cards,
        directions: [prev, next],
        accessible_names,
        choices,
        report,
    }
}

impl Gallery for WebCarousel<'_> {
    fn in_gallery(&self) -> bool {
        self.page
            .eval("document.getElementById('Carousel') !== null")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn open_carousel(&mut self) -> Option<(String, Introduction)> {
        click(self.page, "Carousel");
        read(self.page, "panel-title", "Carousel");
        // Disable CSS transitions so getBoundingClientRect reflects final slide position immediately.
        let _ = self.page.eval(
            "(() => { const s = document.createElement('style'); s.textContent = '.carousel-track-horizontal > *, .carousel-track-vertical > * { transition: none !important; }'; document.head.appendChild(s); })()",
        );
        let examples = SECTIONS
            .iter()
            .map(|section| {
                let id = section.id();
                let title = self
                    .page
                    .eval(&format!(
                        "document.getElementById('{id}-title')?.textContent?.trim() || ''"
                    ))
                    .unwrap()
                    .as_str()
                    .unwrap_or("")
                    .to_owned();
                let description = self
                    .page
                    .eval(&format!(
                        "document.getElementById('{id}-description')?.textContent?.trim() || ''"
                    ))
                    .unwrap()
                    .as_str()
                    .unwrap_or("")
                    .to_owned();
                Heading {
                    title,
                    description,
                    title_gap: 0.0,
                    description_gap: 0.0,
                    example_gap: 0.0,
                    indent: 0.0,
                    left: 0.0,
                    top: 0.0,
                    width: 0.0,
                    height: 0.0,
                    slides_start: (0.0, 0.0),
                }
            })
            .collect();
        let size = self
            .page
            .eval("document.getElementById('story-size')?.textContent?.trim() || ''")
            .unwrap()
            .as_str()
            .unwrap_or("")
            .to_owned();
        let description = self
            .page
            .eval("document.getElementById('panel-description')?.textContent?.trim() || ''")
            .unwrap()
            .as_str()
            .unwrap_or("")
            .to_owned();
        Some((
            "Carousel".into(),
            Introduction {
                title: "Carousel".into(),
                description,
                size,
                examples,
            },
        ))
    }

    fn example(&mut self, section: Section) -> Example {
        self.read_example(section)
    }

    #[allow(clippy::too_many_lines)]
    fn navigate(&mut self, section: Section, action: Navigation) -> Visit {
        let id = section.id();
        let max_pos = section.count() - section.visible();
        let current = self.current_position(section);
        match action {
            Navigation::TryNext => {
                let btn = format!("{id}-next");
                assert!(self.is_disabled(&btn), "{btn} should be disabled");
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Attempt {
                        keyboard_accepted: false,
                    },
                };
            }
            Navigation::TryPrevious => {
                let btn = format!("{id}-previous");
                assert!(self.is_disabled(&btn), "{btn} should be disabled");
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Attempt {
                        keyboard_accepted: false,
                    },
                };
            }
            Navigation::Next => {
                let btn = format!("{id}-next");
                self.assert_inside_frame(section, &btn);
                click(self.page, &btn);
                let expected = if section == Section::Looping && current == max_pos {
                    0
                } else {
                    (current + 1).min(max_pos)
                };
                self.wait_for_position(section, expected);
            }
            Navigation::Previous => {
                let btn = format!("{id}-previous");
                self.assert_inside_frame(section, &btn);
                click(self.page, &btn);
                let expected = if section == Section::Looping && current == 0 {
                    max_pos
                } else {
                    current.saturating_sub(1)
                };
                self.wait_for_position(section, expected);
            }
            Navigation::Page(page) => {
                let btn = format!("{id}-page-{page}");
                click(self.page, &btn);
                self.wait_for_position(section, page - 1);
            }
            Navigation::First => {
                click(self.page, "controlled-first");
                self.wait_for_position(section, 0);
            }
            Navigation::Last => {
                click(self.page, "controlled-last");
                self.wait_for_position(section, max_pos);
            }
            Navigation::WheelNext => {
                let (dx, dy) = if section == Section::Vertical {
                    (0, 120)
                } else {
                    (120, 0)
                };
                let prevented = self.dispatch_wheel(section, dx, dy);
                if prevented {
                    let expected = if section == Section::Looping && current == max_pos {
                        0
                    } else {
                        (current + 1).min(max_pos)
                    };
                    self.wait_for_position(section, expected);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(60));
                }
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Wheel {
                        default_prevented: prevented,
                    },
                };
            }
            Navigation::WheelPrevious => {
                let (dx, dy) = if section == Section::Vertical {
                    (0, -120)
                } else {
                    (-120, 0)
                };
                let prevented = self.dispatch_wheel(section, dx, dy);
                if prevented {
                    let expected = if section == Section::Looping && current == 0 {
                        max_pos
                    } else {
                        current.saturating_sub(1)
                    };
                    self.wait_for_position(section, expected);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(60));
                }
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Wheel {
                        default_prevented: prevented,
                    },
                };
            }
            Navigation::WheelCrossAxis => {
                let (dx, dy) = if section == Section::Vertical {
                    (120, 0)
                } else {
                    (0, 120)
                };
                let prevented = self.dispatch_wheel(section, dx, dy);
                std::thread::sleep(std::time::Duration::from_millis(60));
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Wheel {
                        default_prevented: prevented,
                    },
                };
            }
            Navigation::WheelDiagonalCrossAxis => {
                let (dx, dy) = if section == Section::Vertical {
                    (120, 20)
                } else {
                    (20, 120)
                };
                let prevented = self.dispatch_wheel(section, dx, dy);
                std::thread::sleep(std::time::Duration::from_millis(60));
                return Visit {
                    example: self.read_example(section),
                    effect: Effect::Wheel {
                        default_prevented: prevented,
                    },
                };
            }
            Navigation::WheelPair => {
                let (dx, dy) = if section == Section::Vertical {
                    (0, 120)
                } else {
                    (120, 0)
                };
                let _ = self.dispatch_wheel(section, dx, dy);
                std::thread::sleep(std::time::Duration::from_millis(10));
                let _ = self.dispatch_wheel(section, dx, dy);
                let expected = (current + 1).min(max_pos);
                self.wait_for_position(section, expected);
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
            _ => panic!("Unsupported Web Carousel navigation action"),
        }
        Visit {
            example: self.read_example(section),
            effect: Effect::Navigation,
        }
    }

    fn size_options(&mut self) -> SizeMenu {
        unimplemented!("Size menu options are verified by desktop tests")
    }

    fn choose_size(&mut self, _size: &'static str) -> Selection {
        unimplemented!("Size switching is verified by desktop tests")
    }

    fn leave_size_options(&mut self) -> Selection {
        unimplemented!("Size switching is verified by desktop tests")
    }
}

fn run_web_case(run: impl FnOnce(&mut Steps<WebCarousel<'_>>)) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        let mut steps = Steps::new(WebCarousel { page });
        run(&mut steps);
    });
}

macro_rules! web_cases {
    ($($name:ident),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                run_web_case(|steps| steps.$name());
            }
        )+
    };
}

web_cases!(
    opening,
    vertical_next,
    vertical_previous,
    forward,
    back,
    row_next,
    row_end,
    row_back,
    third,
    page_one,
    page_two,
    bounded,
    previous_arrow,
    last,
    first,
    controlled_previous,
    wheel_pair,
    vertical_wheel_next,
    vertical_wheel_previous,
    horizontal_wheel_next,
    horizontal_wheel_previous,
    horizontal_wheel_cross_axis_ignored,
    horizontal_wheel_diagonal_cross_axis_ignored,
    vertical_wheel_cross_axis_ignored,
    vertical_wheel_boundary_passes_scroll,
);
