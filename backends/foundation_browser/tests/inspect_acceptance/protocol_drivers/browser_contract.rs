//! Observe authored pages and installed browser applications.

use foundation_inspect::shared::{CheckResult, Snapshot};

pub(crate) enum AuthoredOutline {
    HeadingsAndFooter,
    DeclaredMockup,
    ClippedAndTransparentHeadings,
}

pub(crate) trait OutlineCaptureProtocol {
    fn capture_outline(&mut self, example: AuthoredOutline) -> Snapshot;
}

pub(crate) struct OutlineLevels {
    pub first: u8,
    pub following: u8,
}

pub(crate) struct OutlineRevision {
    pub before: Snapshot,
    pub after: Snapshot,
    pub initial: CheckResult,
    pub edited: CheckResult,
    pub replay: CheckResult,
    pub reference_replay: CheckResult,
    pub evaluator_requests: usize,
}

pub(crate) trait LiveOutlineProtocol {
    fn correct_the_skipped_heading_level(
        &mut self,
        outline: OutlineLevels,
        corrected_level: u8,
    ) -> OutlineRevision;
}

pub(crate) struct AuthoredBodyCopy {
    pub prose: &'static str,
    pub table_mark: &'static str,
    pub terms: [(&'static str, &'static str); 3],
}

pub(crate) enum SeparatorLimitExample {
    ListItems,
    TermElements,
    TermDepth,
}

pub(crate) struct BodyCopyObservation {
    pub snapshot: Snapshot,
    pub content_preserved: bool,
    pub complete_snapshot: Option<Snapshot>,
}

pub(crate) trait BodyCopyProtocol {
    fn read_body_copy(&mut self, copy: AuthoredBodyCopy) -> BodyCopyObservation;
    fn read_body_copy_with_limit(&mut self, example: SeparatorLimitExample) -> BodyCopyObservation;
}

pub(crate) struct DeferredCheck {
    pub snapshot: Snapshot,
    pub report: CheckResult,
}

pub(crate) trait FallbackProtocol {
    fn check_an_outline_without_an_evaluator(&mut self, levels: OutlineLevels) -> DeferredCheck;
}

#[derive(Clone, Copy)]
pub(crate) enum ApplicationProfile {
    Production,
    Development,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BrowserScript {
    Application,
    ApplicationWithTools,
    Unrecognized,
}

pub(crate) struct RuntimeStartup {
    pub application_text: String,
    pub inspection_available: bool,
    pub inspected_heading: Option<String>,
    pub partial_copy: Option<bool>,
    pub loaded_scripts: Vec<BrowserScript>,
}

pub(crate) trait RuntimeDeliveryProtocol {
    fn application_is_packaged(&self, profile: ApplicationProfile) -> bool;
    fn open_application(&mut self, profile: ApplicationProfile) -> RuntimeStartup;
}

pub(crate) struct PackageObservation {
    pub application_runtime: bool,
    pub snapshot: Snapshot,
    pub evaluator_requests: usize,
}

pub(crate) trait PackageDeliveryProtocol {
    fn has_installed_inspection(&self) -> bool;
    fn install_inspection_and_capture_headings(&mut self) -> PackageObservation;
}
