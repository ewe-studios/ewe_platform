#[derive(Clone, Copy, Debug)]
pub(super) enum Example {
    Single,
    Multiple,
    Disabled,
    Travel,
    Preview,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Item {
    Components,
    Card,
    Back,
    Search,
    Day(Example, u16, u8, u8),
    Month(Example, &'static str),
    MonthPicker,
    YearPicker,
    PickMonth(u8),
    PickYear(u16),
    Previous(Example),
    Next(Example),
    Reset(Example),
    ExampleChooser,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Left,
    Right,
    Enter,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Activate(Item),
    Focus(Item),
    Click(Item),
    SearchForCalendar,
    Key(Key),
    NarrowWindow,
    Reveal(Example),
    ScrollPageDown,
    ScrollPageUp,
    ScrollOverFebruary,
    ScrollToApril,
    HoverAprilDate,
}

pub(super) trait CalendarPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn visible(&mut self, item: Item) -> bool;
    async fn selected(&mut self, item: Item) -> Option<bool>;
    async fn focused(&mut self, item: Item) -> bool;
    async fn text(&mut self, item: Item) -> Option<String>;
    async fn value(&mut self, item: Item) -> Option<String>;
}
