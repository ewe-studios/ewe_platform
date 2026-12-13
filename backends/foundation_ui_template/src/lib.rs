//! Parse Foundation templates on the build host.
//!
//! The compiler and catalog scanner use the same syntax and message rules.

mod invocation;
mod localization;
mod parser;

pub use invocation::{
    bare_none, parse_placement, parse_view, requires_frame, Placement, PlacementInput, ViewInput,
};
pub use localization::{is_source_code, mark_authored_text};
pub use parser::{core_tag, ActionTarget, ParseError, ParseResult, ParsedAttr, ParsedNode};
