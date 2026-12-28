//! Embedded JavaScript inspection modules for compile-time consumers.
//!
//! These constants expose the source files in `js/` behind the `embedded-js`
//! feature. Consumers embed the same files that the npm package ships.

/// Body copy fact extraction helpers (`js/body-copy.js`).
pub const BODY_COPY_JS: &str = include_str!("../js/body-copy.js");

/// Live browser fact collector (`js/browser-facts.js`).
pub const BROWSER_FACTS_JS: &str = include_str!("../js/browser-facts.js");

/// Declared mockup detection helpers (`js/mockup.js`).
pub const MOCKUP_JS: &str = include_str!("../js/mockup.js");

/// Deterministic check runner (`js/runner.js`).
pub const RUNNER_JS: &str = include_str!("../js/runner.js");

/// Direct skipped-heading rule evaluator (`js/skipped-heading.js`).
pub const SKIPPED_HEADING_JS: &str = include_str!("../js/skipped-heading.js");
