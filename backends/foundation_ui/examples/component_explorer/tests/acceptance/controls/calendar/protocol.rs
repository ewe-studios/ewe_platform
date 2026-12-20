#[derive(Clone, Copy, Debug)]
pub(super) enum Example {
    Single,
    Multiple,
    Disabled,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Item {
    Day(Example, u16, u8, u8),
    MonthPicker,
    YearPicker,
    PickMonth(u8),
    PickYear(u16),
    Previous(Example),
    Next(Example),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Activate(Item),
    Focus(Item),
    Click(Item),
    Key(&'static str),
    NarrowWindow,
    Reveal(Example),
    ScrollToFebruary,
    Appearance { dark: bool },
    Inspect,
}

pub(super) trait CalendarPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn focused(&mut self, item: Item) -> bool;
    async fn verify(&mut self, check: Check);
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Check {
    PageDescription,
    SectionText,
    SectionOrder,
    GridGeometry(Example),
    NoExtraControls,
    Navigation,
    Months(Example, &'static [&'static str]),
    Selection(Example, u16, u8, u8, Option<u8>),
    Week([Item; 3]),
    Today(Example, Option<u8>),
    Choices(bool),
    FebruaryInView,
    Blocked(Item),
}
