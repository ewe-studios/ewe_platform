//! Controls for application views and named updates.

mod switch;

pub use switch::Switch;

mod checkbox;
pub use checkbox::Checkbox;

mod button;
pub use button::Button;

mod carousel;
pub use carousel::{Carousel, CarouselAxis};

mod text_input;
pub use text_input::TextInput;

mod tab;
pub use tab::Tab;

mod dialog;
mod picture;

pub use dialog::Dialog;
pub use picture::Picture;
