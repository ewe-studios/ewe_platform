use super::protocol::{
    Action::{self, *},
    Command::*,
    Icon, Key,
    Row::{
        self, Dynamic as DynamicRow, Fill, Folder, Outline, Pill, Segmented, Standard, Underline,
    },
    Size, Tab as TabId,
    Tab::*,
    TabOrder, TabReading, TabsPanel,
    Target::{self, *},
};

#[derive(Debug)]
enum Check {
    Label(Target, &'static str),
    Selected(Target, bool),
    Visible(Target, bool),
    Focused(Target),
    InStrip(u8),
    Order(&'static [u8], &'static [u8]),
}

use Check::*;

const ACCOUNT: Target = Tab(Standard, Account);
const PROFILE: Target = Tab(Standard, Profile);
const DOCUMENTS: Target = Tab(Standard, Documents);
const LICENSE: Target = Tab(Standard, License);
const MAIL: Target = Tab(Standard, Mail);
const ADD: Target = Dynamic(Add);
const REMOVE: Target = Dynamic(Remove);
const ABOUT_FILL: Target = Tab(Fill, About);
const PROFILE_FILL: Target = Tab(Fill, Profile);

fn numbered(id: u8) -> Target {
    Tab(DynamicRow, Number(id))
}

pub(super) struct Step {
    action: Option<Action>,
    accepted: bool,
    checks: Vec<Check>,
}

enum Reading {
    Tab(TabReading),
    Order(TabOrder),
}

impl Step {
    async fn capture(&self, panel: &mut impl TabsPanel) -> (bool, Vec<Reading>) {
        let accepted = match self.action {
            Some(action) => panel.act(action).await,
            None => true,
        };
        let mut readings = Vec::with_capacity(self.checks.len());
        for check in &self.checks {
            let reading = match *check {
                Order(tabs, _) => Reading::Order(panel.dynamic_order(tabs).await),
                Label(target, _) | Selected(target, _) | Visible(target, _) | Focused(target) => {
                    Reading::Tab(panel.read(target).await)
                }
                InStrip(id) => Reading::Tab(panel.read(numbered(id)).await),
            };
            readings.push(reading);
        }
        (accepted, readings)
    }

    fn verify(&self, (accepted, readings): (bool, Vec<Reading>)) {
        assert_eq!(accepted, self.accepted, "Input {:?}", self.action);
        for (check, reading) in self.checks.iter().zip(readings) {
            match (check, reading) {
                (Label(_, expected), Reading::Tab(actual)) => {
                    assert_eq!(actual.label.as_deref(), Some(*expected), "{check:?}");
                }
                (Selected(_, expected), Reading::Tab(actual)) => {
                    assert_eq!(actual.selected, Some(*expected), "{check:?}");
                }
                (Visible(_, expected), Reading::Tab(actual)) => {
                    assert_eq!(actual.visible, *expected, "{check:?}");
                }
                (Focused(_), Reading::Tab(actual)) => assert!(actual.focused, "{check:?}"),
                (InStrip(_), Reading::Tab(actual)) => assert!(actual.in_dynamic_strip, "{check:?}"),
                (Order(_, expected), Reading::Order(actual)) => {
                    let TabOrder::Strict(actual) = actual else {
                        panic!("Tab centers coincide for {check:?}");
                    };
                    assert_eq!(actual.as_slice(), *expected, "{check:?}");
                }
                _ => unreachable!("Read the requested Tabs observation"),
            }
        }
    }
}

fn read(checks: impl Into<Vec<Check>>) -> Step {
    Step {
        action: None,
        accepted: true,
        checks: checks.into(),
    }
}

fn input(action: Action, checks: impl Into<Vec<Check>>) -> Step {
    Step {
        action: Some(action),
        ..read(checks)
    }
}

fn rejected(action: Action, checks: impl Into<Vec<Check>>) -> Step {
    Step {
        accepted: false,
        ..input(action, checks)
    }
}

pub(super) struct TabsCase {
    rtl: bool,
    given: Vec<Step>,
    when: Step,
}

impl TabsCase {
    pub(super) async fn given(&self, panel: &mut impl TabsPanel) {
        let open = read([Label(Target::Panel, "Tabs")]);
        open.verify(open.capture(panel).await);
        if self.rtl {
            panel.use_right_to_left().await;
        }
        for step in &self.given {
            step.verify(step.capture(panel).await);
        }
    }

    pub(super) async fn when(&self, panel: &mut impl TabsPanel) -> TabsResult {
        TabsResult(self.when.capture(panel).await)
    }

    pub(super) fn then(&self, result: TabsResult) {
        self.when.verify(result.0);
    }
}

pub(super) struct TabsResult((bool, Vec<Reading>));

fn case(given: impl Into<Vec<Step>>, when: Step) -> TabsCase {
    TabsCase {
        rtl: false,
        given: given.into(),
        when,
    }
}

#[derive(Clone, Copy)]
pub(super) enum RowInput {
    Arrow,
    Enter,
    Pointer,
}

pub(super) fn row_selection(row: Row, mode: RowInput) -> TabsCase {
    let (title, first, next) = match row {
        Standard => ("Tabs", Account, Documents),
        Underline => ("Underline Tabs", Account, Profile),
        Pill => ("Pill Tabs", Account, Documents),
        Outline => ("Outline Tabs", Account, Documents),
        Segmented => ("Segmented Tabs", Bot, Calendar),
        Folder => ("Folder Tabs", Account, Profile),
        DynamicRow => ("Dynamic Tabs", Number(0), Number(1)),
        Fill => ("Filling Space", About, Profile),
    };
    let first = Tab(row, first);
    let next = Tab(row, next);
    let mut given = vec![
        read([Label(Title(row), title), Selected(first, true)]),
        input(Focus(first), [Focused(first)]),
    ];
    let when = match mode {
        RowInput::Arrow => input(Press(Key::Right), [Focused(next)]),
        RowInput::Enter => {
            given.push(input(Press(Key::Right), [Focused(next)]));
            input(
                Press(Key::Enter),
                [Selected(next, true), Selected(first, false)],
            )
        }
        RowInput::Pointer => {
            given.push(input(Press(Key::Right), [Focused(next)]));
            given.push(input(
                Press(Key::Enter),
                [Selected(next, true), Selected(first, false)],
            ));
            input(Click(first), [Selected(first, true), Selected(next, false)])
        }
    };
    case(given, when)
}

#[derive(Clone, Copy)]
pub(super) enum Attempt {
    Click,
    Focus,
    Invoke,
}

fn inert(target: Target, attempt: Attempt, checks: impl Into<Vec<Check>>) -> Step {
    match attempt {
        Attempt::Click => input(Click(target), checks),
        Attempt::Focus => rejected(Focus(target), checks),
        Attempt::Invoke => rejected(Invoke(target), checks),
    }
}

pub(super) fn disabled_profile(row: Row, attempt: Attempt) -> TabsCase {
    let account = Tab(row, Account);
    let profile = Tab(row, Profile);
    case(
        [read([Selected(account, true), Visible(profile, true)])],
        inert(profile, attempt, [Selected(account, true)]),
    )
}

fn wide_license() -> Vec<Step> {
    vec![
        read([Selected(ACCOUNT, true)]),
        input(Activate(OptionsMenu), []),
        input(Activate(ShowMore), [Visible(LICENSE, true)]),
        input(Click(LICENSE), [Selected(LICENSE, true)]),
        input(Focus(LICENSE), [Focused(LICENSE)]),
    ]
}

fn narrow_license() -> Vec<Step> {
    let mut given = wide_license();
    given.push(input(
        NarrowWindow,
        [Visible(LICENSE, false), Focused(More(Standard))],
    ));
    given
}

fn choose_mail() -> Vec<Step> {
    let mut given = narrow_license();
    given.push(input(
        Activate(More(Standard)),
        [
            Selected(LICENSE, true),
            Selected(MenuItem(Standard, License), true),
        ],
    ));
    given
}

fn narrow_mail() -> Vec<Step> {
    let mut given = choose_mail();
    given.push(input(
        Activate(MenuItem(Standard, Mail)),
        [Visible(LICENSE, false), Focused(More(Standard))],
    ));
    given
}

pub(super) fn hide_license() -> TabsCase {
    case(
        wide_license(),
        input(
            NarrowWindow,
            [Visible(LICENSE, false), Focused(More(Standard))],
        ),
    )
}

pub(super) fn announce_license_in_more() -> TabsCase {
    case(
        narrow_license(),
        input(
            Activate(More(Standard)),
            [
                Selected(LICENSE, true),
                Selected(MenuItem(Standard, License), true),
            ],
        ),
    )
}

pub(super) fn select_mail_from_more() -> TabsCase {
    case(
        choose_mail(),
        input(
            Activate(MenuItem(Standard, Mail)),
            [
                Visible(LICENSE, false),
                Focused(More(Standard)),
                Visible(MenuItem(Standard, Mail), false),
            ],
        ),
    )
}

fn wide_mail_checks() -> Vec<Check> {
    let mut checks: Vec<_> = STANDARD_TABS
        .into_iter()
        .map(|tab| Selected(Tab(Standard, tab), tab == Mail))
        .collect();
    checks.push(Focused(MAIL));
    checks
}

pub(super) fn restore_mail_focus() -> TabsCase {
    case(narrow_mail(), input(WidenWindow, wide_mail_checks()))
}

pub(super) fn reset_standard_tabs() -> TabsCase {
    let mut given = narrow_mail();
    given.push(input(WidenWindow, wide_mail_checks()));
    case(given, input(Activate(Reset), [Selected(ACCOUNT, true)]))
}

const ORIGINAL_ORDER: &[u8] = &[0, 1, 2];
const ADDED_ORDER: &[u8] = &[0, 1, 2, 3];

fn add_checks() -> [Check; 3] {
    [
        Label(numbered(3), "Draft 4"),
        Selected(numbered(3), true),
        Order(ADDED_ORDER, ADDED_ORDER),
    ]
}

pub(super) fn add_tab() -> TabsCase {
    case(
        [read([
            Selected(numbered(0), true),
            Order(ORIGINAL_ORDER, ORIGINAL_ORDER),
        ])],
        input(Click(ADD), add_checks()),
    )
}

fn close_icon() -> Vec<Step> {
    vec![
        read([Selected(numbered(0), true)]),
        input(Click(ADD), add_checks()),
        input(Click(Dynamic(Close(1))), [Selected(numbered(1), true)]),
    ]
}

pub(super) fn click_close_icon() -> TabsCase {
    let mut given = close_icon();
    let when = given.pop().expect("Click the close icon");
    case(given, when)
}

pub(super) fn focus_close_icon() -> TabsCase {
    case(
        close_icon(),
        rejected(Focus(Dynamic(Close(1))), [Selected(numbered(1), true)]),
    )
}

fn context_on_zero() -> Vec<Step> {
    let mut given = close_icon();
    given.push(input(
        OpenContext(numbered(0)),
        [Visible(Dynamic(CloseInvoked), true)],
    ));
    given
}

fn close_zero() -> Step {
    input(
        Activate(Dynamic(CloseInvoked)),
        [Visible(numbered(0), false), Selected(numbered(2), true)],
    )
}

pub(super) fn close_invoked_tab() -> TabsCase {
    case(context_on_zero(), close_zero())
}

fn remove_to(previous: u8) -> Step {
    input(Activate(REMOVE), [Selected(numbered(previous), true)])
}

pub(super) fn remove_tab(previous: u8) -> TabsCase {
    let mut given = context_on_zero();
    given.push(close_zero());
    if previous == 1 {
        given.push(remove_to(2));
    }
    case(given, remove_to(previous))
}

fn last_tab() -> Vec<Step> {
    let mut given = context_on_zero();
    given.extend([close_zero(), remove_to(2), remove_to(1)]);
    given
}

fn open_last_tab_menu() -> Step {
    input(
        OpenContext(numbered(1)),
        [Visible(Dynamic(CloseInvoked), true)],
    )
}

fn reject_last_tab_removal(target: Target) -> Step {
    rejected(Invoke(target), [Selected(numbered(1), true)])
}

pub(super) fn keep_last_tab(context_menu: bool) -> TabsCase {
    let mut given = last_tab();
    let target = if context_menu {
        given.push(open_last_tab_menu());
        Dynamic(CloseInvoked)
    } else {
        REMOVE
    };
    case(given, reject_last_tab_removal(target))
}

fn last_tab_after_rejected_removals() -> Vec<Step> {
    let mut given = last_tab();
    given.extend([
        reject_last_tab_removal(REMOVE),
        open_last_tab_menu(),
        reject_last_tab_removal(Dynamic(CloseInvoked)),
    ]);
    given
}

pub(super) fn keep_tab_identity() -> TabsCase {
    case(
        last_tab_after_rejected_removals(),
        input(Activate(ADD), [Selected(numbered(4), true)]),
    )
}

pub(super) fn reset_dynamic_tabs() -> TabsCase {
    let mut given = last_tab_after_rejected_removals();
    given.push(input(Activate(ADD), [Selected(numbered(4), true)]));
    case(
        given,
        input(
            Activate(Reset),
            [Visible(numbered(4), false), Selected(numbered(0), true)],
        ),
    )
}

pub(super) fn strip_icon(icon: Icon, attempt: Attempt) -> TabsCase {
    let checks = || {
        [
            Selected(ACCOUNT, true),
            Visible(Tab(Folder, Number(8)), false),
        ]
    };
    case(
        [read(checks())],
        inert(Target::Icon(icon), attempt, checks()),
    )
}

pub(super) fn folder_mail(attempt: Attempt) -> TabsCase {
    let target = Target::Icon(Icon::FolderCloseMail);
    let mail = Tab(Folder, Mail);
    let mut given = vec![read([Selected(ACCOUNT, true), Visible(target, true)])];
    if matches!(attempt, Attempt::Invoke) {
        given.push(input(Click(target), [Selected(mail, true)]));
    }
    case(given, inert(target, attempt, [Selected(mail, true)]))
}

pub(super) fn folder_mail_keyboard(key: Key) -> TabsCase {
    let mut given = vec![
        read([Selected(ACCOUNT, true)]),
        input(
            Click(Target::Icon(Icon::FolderCloseMail)),
            [Selected(MAIL, true)],
        ),
        input(Focus(ACCOUNT), [Focused(ACCOUNT)]),
    ];
    let arrow = || {
        input(
            Press(Key::Right),
            [Focused(DOCUMENTS), Selected(MAIL, true)],
        )
    };
    let when = if matches!(key, Key::Space) {
        given.push(arrow());
        input(Press(Key::Space), [Selected(DOCUMENTS, true)])
    } else {
        arrow()
    };
    case(given, when)
}

fn shared_documents() -> Step {
    input(
        Click(DOCUMENTS),
        [
            Selected(Tab(Underline, Documents), true),
            Selected(Tab(Pill, Documents), true),
            Selected(Tab(Outline, Documents), true),
            Selected(Tab(Segmented, Map), true),
            Selected(Tab(Folder, Documents), true),
            Selected(numbered(2), true),
            Selected(ABOUT_FILL, false),
            Selected(PROFILE_FILL, false),
        ],
    )
}

pub(super) fn shared_index(stage: u8) -> TabsCase {
    let mut given = vec![
        read([Selected(ACCOUNT, true), Selected(numbered(0), true)]),
        input(Activate(numbered(2)), [Selected(numbered(2), true)]),
    ];
    let fill = || {
        input(
            Activate(PROFILE_FILL),
            [
                Selected(Tab(Underline, Profile), true),
                Selected(PROFILE, true),
                Selected(numbered(2), true),
            ],
        )
    };
    let when = match stage {
        0 => shared_documents(),
        1 => {
            given.push(shared_documents());
            fill()
        }
        _ => {
            given.extend([shared_documents(), fill()]);
            rejected(
                Invoke(PROFILE),
                [Selected(PROFILE, true), Selected(numbered(2), true)],
            )
        }
    };
    case(given, when)
}

const STATIC_ROWS: [Row; 6] = [Standard, Underline, Pill, Outline, Segmented, Folder];
const STANDARD_TABS: [TabId; 8] = [
    Account, Profile, Documents, Mail, Appearance, Settings, About, License,
];
const SEGMENTED_TABS: [TabId; 7] = [Bot, Calendar, Map, Appearance, Settings, About, License];

fn menu_choices(row: Row) -> Step {
    let tabs: &[TabId] = if row == Segmented {
        &SEGMENTED_TABS
    } else {
        &STANDARD_TABS
    };
    let mut checks: Vec<_> = tabs
        .iter()
        .map(|&tab| Visible(MenuItem(row, tab), true))
        .collect();
    if matches!(row, Pill | Outline) {
        checks.push(Label(MenuItem(row, Documents), "Documents & Files"));
    }
    input(Activate(More(row)), checks)
}

#[derive(Clone, Copy)]
pub(super) enum MenuAction {
    Open,
    RejectProfile,
    SelectLicense,
}

pub(super) fn only_static_rows_have_more() -> TabsCase {
    let hidden = STATIC_ROWS.map(|row| Visible(More(row), false));
    case(
        [
            read(hidden),
            input(Activate(OptionsMenu), []),
            input(Activate(ShowMore), []),
            input(Activate(MaxWidthMenu), []),
        ],
        input(
            Activate(Width(60)),
            [Visible(More(DynamicRow), false), Visible(More(Fill), false)],
        ),
    )
}

pub(super) fn more_menu(row: Row, action: MenuAction) -> TabsCase {
    let mut given = vec![
        read([Visible(More(row), false)]),
        input(Activate(OptionsMenu), []),
        input(Activate(ShowMore), []),
        input(Activate(MaxWidthMenu), []),
        input(Activate(Width(60)), [Visible(More(row), true)]),
    ];
    let when = match action {
        MenuAction::Open => menu_choices(row),
        MenuAction::RejectProfile => {
            given.push(menu_choices(row));
            rejected(
                Invoke(MenuItem(row, Profile)),
                [Visible(MenuItem(row, Profile), true)],
            )
        }
        MenuAction::SelectLicense => {
            given.push(menu_choices(row));
            input(
                Activate(MenuItem(row, License)),
                [
                    Selected(Tab(row, License), true),
                    Visible(MenuItem(row, License), false),
                ],
            )
        }
    };
    case(given, when)
}

pub(super) fn dynamic_scroll(id: u8) -> TabsCase {
    let mut given = vec![
        read([Selected(numbered(0), true)]),
        input(NarrowWindow, [Visible(ADD, true)]),
        input(Reveal(ADD), [Visible(ADD, true)]),
    ];
    let add = |id| input(Activate(ADD), [InStrip(id), Selected(numbered(id), true)]);
    given.extend((3..id).map(add));
    case(given, add(id))
}

const MIDDLE_ORDER: &[u8] = &[1, 0, 2];
const LAST_ORDER: &[u8] = &[1, 2, 0];
const REVERSED_ORIGINAL: &[u8] = &[2, 1, 0];
const REVERSED_MIDDLE: &[u8] = &[2, 0, 1];
const REVERSED_LAST: &[u8] = &[0, 2, 1];

pub(super) fn drag_tab(rtl: bool, phase: usize) -> TabsCase {
    let first = numbered(0);
    let last = numbered(2);
    let middle = numbered(1);
    let ordered = if rtl {
        [REVERSED_ORIGINAL, REVERSED_MIDDLE, REVERSED_LAST]
    } else {
        [ORIGINAL_ORDER, MIDDLE_ORDER, LAST_ORDER]
    };
    let drag = |to, right_edge, expected| {
        input(
            Drag {
                from: first,
                to,
                right_edge,
            },
            [
                Selected(first, true),
                Selected(ABOUT_FILL, true),
                Order(ORIGINAL_ORDER, expected),
            ],
        )
    };
    let mut given = vec![
        read([
            Selected(first, true),
            Selected(ABOUT_FILL, true),
            Order(ORIGINAL_ORDER, ordered[0]),
        ]),
        input(Reveal(ABOUT_FILL), [Visible(ABOUT_FILL, true)]),
    ];
    let steps = [
        drag(first, false, ordered[0]),
        drag(PROFILE_FILL, false, ordered[0]),
        drag(last, rtl, ordered[1]),
        drag(last, !rtl, ordered[2]),
        drag(middle, !rtl, ordered[1]),
        drag(middle, rtl, ordered[0]),
    ];
    let mut steps = steps.into_iter();
    given.extend(steps.by_ref().take(phase));
    let when = steps.next().expect("Drag in the selected direction");
    TabsCase { rtl, given, when }
}

pub(super) fn dynamic_context(phase: usize) -> TabsCase {
    let first = numbered(0);
    let middle = numbered(1);
    let last = numbered(2);
    let given = [
        read([Order(ORIGINAL_ORDER, ORIGINAL_ORDER), Selected(first, true)]),
        input(Focus(middle), [Focused(middle)]),
    ];
    let steps = [
        input(
            Press(Key::AltLeft),
            [Order(ORIGINAL_ORDER, MIDDLE_ORDER), Selected(first, true)],
        ),
        input(
            Press(Key::AltRight),
            [Order(ORIGINAL_ORDER, ORIGINAL_ORDER), Selected(first, true)],
        ),
        input(
            OpenContext(middle),
            [
                Visible(Dynamic(CloseInvoked), true),
                Visible(Dynamic(MoveLeft), false),
                Selected(first, true),
            ],
        ),
        input(
            Activate(Dynamic(CloseRight)),
            [Visible(last, false), Selected(first, true)],
        ),
        input(Focus(middle), [Focused(middle)]),
        input(
            Press(Key::ContextMenu),
            [Visible(Dynamic(CloseOthers), true)],
        ),
        rejected(Invoke(Dynamic(CloseRight)), [Visible(last, false)]),
        input(
            Activate(Dynamic(CloseOthers)),
            [Visible(first, false), Selected(middle, true)],
        ),
    ];
    let mut steps = steps.into_iter();
    let mut given = Vec::from(given);
    given.extend(steps.by_ref().take(phase));
    case(
        given,
        steps.next().expect("Use the selected context command"),
    )
}

fn select_filling_profile() -> Step {
    input(Activate(PROFILE_FILL), [Selected(PROFILE_FILL, true)])
}

fn size_label(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "Size: XSmall",
        Size::Small => "Size: Small",
        Size::Medium => "Size: Medium",
        Size::Large => "Size: Large",
    }
}

pub(super) fn size_change(size: Size) -> TabsCase {
    let mut given = vec![select_filling_profile()];
    let prior = match size {
        Size::ExtraSmall => Size::Small,
        Size::Medium => Size::Large,
        _ => Size::Medium,
    };
    given.push(input(Activate(SizeMenu), []));
    given.push(input(
        Activate(Target::Size(prior)),
        [Label(SizeMenu, size_label(prior))],
    ));
    given.push(input(
        Activate(SizeMenu),
        [Selected(Target::Size(prior), true)],
    ));
    case(
        given,
        input(
            Activate(Target::Size(size)),
            [
                Label(SizeMenu, size_label(size)),
                Selected(PROFILE_FILL, true),
            ],
        ),
    )
}

pub(super) fn width_change(cap: Option<u16>) -> TabsCase {
    let pill = Tab(Pill, Documents);
    let outline = Tab(Outline, Documents);
    let mut given = vec![
        read([
            Label(pill, "Documents & Files"),
            Label(outline, "Documents & Files"),
        ]),
        select_filling_profile(),
    ];
    let (target, expected_label) = if let Some(cap) = cap {
        let label = match cap {
            60 => "Max width: 60px",
            90 => "Max width: 90px",
            120 => "Max width: 120px",
            160 => "Max width: 160px",
            _ => unreachable!("Supported width cap"),
        };
        (Width(cap), label)
    } else {
        given.push(input(Activate(MaxWidthMenu), []));
        given.push(input(
            Activate(Width(160)),
            [Label(MaxWidthMenu, "Max width: 160px")],
        ));
        (UnlimitedWidth, "Max width: Unlimited")
    };
    given.push(input(Activate(MaxWidthMenu), []));
    case(
        given,
        input(
            Activate(target),
            [
                Label(MaxWidthMenu, expected_label),
                Label(pill, "Documents & Files"),
                Selected(PROFILE_FILL, true),
            ],
        ),
    )
}

pub(super) fn narrow_filling_space() -> TabsCase {
    case(
        [
            select_filling_profile(),
            read([Visible(ABOUT_FILL, true), Visible(PROFILE_FILL, true)]),
        ],
        input(
            NarrowWindow,
            [
                Visible(ABOUT_FILL, true),
                Visible(PROFILE_FILL, true),
                Selected(PROFILE_FILL, true),
            ],
        ),
    )
}
