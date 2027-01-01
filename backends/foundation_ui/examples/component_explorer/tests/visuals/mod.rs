//! Visual acceptance test suite for Component Explorer.
//!
//! Each component module keeps its approved reference images in a co-located
//! `references/` directory. Local capture runs write temporary files into
//! `.scans/`, which Git ignores.

mod accordion;
mod alert;
mod alert_dialog;
mod avatar;
mod badge;
mod breadcrumb;
mod button;
mod calendar;
mod carousel;
mod chart;
mod checkbox;
mod collapsible;
mod color_picker;
mod combobox;
mod date_picker;
mod description_list;
mod dialog;
mod diff;
mod dropdown_button;
mod editor;
mod editor_diff;
mod empty;
mod form;
mod group_box;
mod harness;
mod hover_card;
mod icon;
mod image;
mod input;
mod input_group;
mod kbd;
mod label;
mod link;
mod menu;
mod message;
mod notification;
mod number_input;
mod otp_input;
mod pagination;
mod picker;
mod popover;
mod progress;
mod radio;
mod rating;
mod select;
mod separator;
mod sheet;
mod shell;
mod shimmer;
mod sidebar;
mod skeleton;
mod slider;
mod spinner;
mod stepper;
mod switch;
mod table;
mod tabs;
mod tag;
mod textarea;
mod toggle;
mod tooltip;
mod tree;
