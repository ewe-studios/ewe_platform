use super::protocol::{
    Action::*,
    Gallery,
    Section::{self, *},
};

pub(super) fn copy(g: &mut impl Gallery) {
    let expected = [
        ("Carousel", "A carousel for browsing a set of related items with keyboard and pointer navigation."),
        ("Basic", "Browse one full-width item at a time with Left and Right."),
        ("Custom controls", "Replace control content and accessibility labels while retaining navigation behavior."),
        ("Multiple items", "A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them."),
        ("Vertical", "Use Up and Down to navigate a vertical carousel."),
        ("Looping", "Looping navigation wraps from the last slide to the first."),
        ("Controlled", "The selected index is owned by application state and can be changed programmatically."),
    ];
    assert_eq!(
        g.read_copy(),
        expected.map(|(a, b)| (a.to_string(), b.to_string()))
    );
}

fn check(g: &mut impl Gallery, section: Section, first: u8) {
    check_size(g, section, first, 32.);
}

fn check_size(g: &mut impl Gallery, section: Section, first: u8, height: f32) {
    let (count, last) = match section {
        Multiple => (3, 3),
        Vertical => (2, 2),
        Looping => (1, 4),
        _ => (1, 3),
    };
    let expected = (first..first + count)
        .map(|n| n.to_string())
        .collect::<Vec<_>>();
    assert_eq!(g.visible(section), expected, "{section:?}");
    assert_eq!(
        g.arrows(section, height),
        [
            section == Looping || first > 1,
            section == Looping || first < last
        ],
        "{section:?}"
    );
    if section == Basic {
        assert_eq!(g.pages(height), [first == 1, first == 2, first == 3]);
    }
    if section == Controlled {
        assert_eq!(g.report(), format!("Selected slide: {first}"));
    }
}

pub(super) fn opening(g: &mut impl Gallery) {
    for section in [Basic, Custom, Multiple, Vertical, Looping, Controlled] {
        check(g, section, if section == Controlled { 2 } else { 1 });
    }
}

macro_rules! cases {
    ($($name:ident: $section:ident, $($action:expr => $first:literal),+;)+) => {
        $(
            pub(super) fn $name(g: &mut impl Gallery) {
                check(g, $section, if $section == Controlled { 2 } else { 1 });
                $(
                    g.act($section, $action);
                    check(g, $section, $first);
                )+
            }
        )+
    };
}

cases! {
    vertical_upper_bound: Vertical, Key("up") => 1;
    vertical_lower_bound: Vertical, Key("end") => 2, Key("down") => 2;
    vertical_home: Vertical, Key("end") => 2, Key("home") => 1;
    vertical_up_from_end: Vertical, Key("end") => 2, Key("up") => 1;
    multiple_end: Multiple, Key("end") => 3;
    multiple_right_bound: Multiple, Key("end") => 3, Key("right") => 3;
    multiple_left: Multiple, Key("end") => 3, Key("left") => 2;
    pointer_then_left: Basic, PointerThenLeft => 1;
    space_on_next: Basic, SpaceOnNext => 2;
    repeat_page: Basic, Click("page-2") => 2, Click("page-2") => 2;
    hover_forward: Custom, HoverForward => 1;
    cross_axis: Basic, CrossAxis => 1;
    pass_scroll: Vertical, Key("end") => 2, PassScroll => 2;
    keep_scroll: Vertical, KeepScroll => 2;
    cancel_scroll: Basic, CancelScroll => 1;
    wheel_pair: Multiple, WheelPair => 2;
    drag_below_threshold: Looping, Drag(-0.2) => 1;
    drag_wrap_previous: Looping, Drag(-0.25) => 4;
    drag_wrap_next: Looping, Key("end") => 4, Drag(0.25) => 1;
    repeat_last: Controlled, Click("last") => 3, Click("last") => 3;
    controlled_drag: Controlled, Drag(0.65) => 3;
    reduced_motion: Basic, Click("page-3") => 3;
    reopen_large: Custom, Click("next") => 2, CheckLarge => 2;
    right: Basic, Key("right") => 2;
    left: Basic, Key("right") => 2, Key("left") => 1;
    third: Basic, Click("page-3") => 3;
    forward: Custom, Click("next") => 2;
    back: Custom, Click("next") => 2, Click("previous") => 1;
    row_next: Multiple, Click("next") => 2;
    down: Vertical, Key("down") => 2;
    up: Vertical, Key("down") => 2, Key("up") => 1;
    wrap_next: Looping, Key("end") => 4, Click("next") => 1;
    wrap_previous: Looping, Key("left") => 4;
    last: Controlled, Click("last") => 3;
    first: Controlled, Click("last") => 3, Click("first") => 1;
    row_end: Multiple, Click("next") => 2, Click("next") => 3, Reject("next") => 3;
    row_back: Multiple, Click("next") => 2, Click("next") => 3, Click("previous") => 2;
    ignore_right: Vertical, Key("right") => 1;
    ignore_down: Basic, Key("down") => 1;
    home: Basic, Click("page-3") => 3, Key("home") => 1;
    end: Basic, Key("end") => 3;
    page_one: Basic, Click("page-3") => 3, Click("page-1") => 1;
    page_two: Basic, Click("page-2") => 2;
    controlled_right: Controlled, Key("right") => 3;
    controlled_previous: Controlled, Click("last") => 3, Click("previous") => 2;
    long_drag: Basic, Drag(0.65) => 2;
    short_drag: Basic, Drag(0.1) => 1;
    previous_arrow: Looping, Click("previous") => 4;
    bounded: Basic, Reject("previous") => 1, Click("next") => 2, Click("previous") => 1, Click("page-3") => 3, Reject("next") => 3;
}

pub(super) fn independent_vertical(g: &mut impl Gallery) {
    check(g, Vertical, 1);
    g.act(Vertical, Key("end"));
    check(g, Vertical, 2);
    check(g, Multiple, 1);
    check(g, Basic, 1);
}

macro_rules! size_case {
    ($name:ident,$start:literal,$choice:literal,$height:literal) => {
        pub(super) fn $name(g: &mut impl Gallery) {
            size_change(g, $start, $choice, $height);
        }
    };
}
size_case!(size_xsmall, "Medium", "XSmall", 20.);
size_case!(size_small, "XSmall", "Small", 24.);
size_case!(size_large, "Small", "Large", 32.);
size_case!(size_medium, "Large", "Medium", 32.);
fn size_change(g: &mut impl Gallery, current: &str, next: &str, height: f32) {
    let examples = [
        (Basic, Click("page-2"), 2),
        (Custom, Click("next"), 2),
        (Multiple, Click("next"), 2),
        (Vertical, Key("down"), 2),
        (Looping, Click("previous"), 4),
        (Controlled, Click("last"), 3),
    ];
    for (section, action, first) in examples {
        g.act(section, action);
        check(g, section, first);
    }

    if current != "Medium" {
        g.choose_size("Medium", current);
    }
    g.choose_size(current, next);
    for (section, _, first) in examples {
        check_size(g, section, first, height);
    }
}
