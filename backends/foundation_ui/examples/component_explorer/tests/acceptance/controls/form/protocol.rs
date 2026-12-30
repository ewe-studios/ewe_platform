//! Define the Form acceptance protocol, targets, and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum FormSizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenForm,
    ToggleTheme,
    OpenSizeMenu,
    SelectSize(FormSizeOption),
    OpenOptions,
    ToggleHorizontal,
    ToggleColumns,
    OpenTitleSelect,
    SelectTitle(&'static str),
    TypeInto(&'static str, &'static str),
    AppendInto(&'static str, &'static str),
    OpenBirthday,
    SelectBirthdayDay(u16, u8, u8),
    ToggleNewsletter,
    ToggleFutureEvents,
    OpenColor,
    SelectColorSwatch(&'static str),
}

pub(super) trait FormPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn is_dark(&mut self) -> impl Future<Output = bool>;
    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>>;
    fn border_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>>;

    fn enforces_desktop_px(&self) -> bool {
        true
    }

    fn supports_paint_inspection(&self) -> bool {
        true
    }
}
