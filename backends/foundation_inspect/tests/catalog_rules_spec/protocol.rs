//! Protocol boundary for the Stories 04 to 10 catalog inspection specification.
//!
//! This module defines domain capabilities and typed observations only.
//! Implementations translate operations without making business assertions.

use foundation_inspect::images::{
    CompDiffConfig, CompDiffResult, FontFingerprint, FontIndex, FontMatchRank, HeroCheckReport,
    ImageError, RgbaImage, SourcePixelMatchReport,
};
use foundation_inspect::shared::{CheckResult, DesignSystemRecord, RuleSettings, Snapshot};
use foundation_inspect::source::SourceError;

/// Raw evidence returned after comparing a design composition against a build image.
#[derive(Clone, Debug)]
pub(crate) struct CompComparisonOutcome {
    /// Structured comparison envelope returned by the image engine.
    pub(crate) diff: CompDiffResult,
    /// Optional heatmap image highlighting pixel differences.
    pub(crate) heatmap: Option<RgbaImage>,
    /// Optional side-by-side visual comparison image.
    pub(crate) side_by_side: Option<RgbaImage>,
}

/// Raw outcome returned after discovering a design system record in a workspace.
#[derive(Clone, Debug)]
pub(crate) struct DesignDiscoveryOutcome {
    /// Loaded design system record when a design file exists.
    pub(crate) record: Option<DesignSystemRecord>,
    /// Target file path passed to upward discovery.
    pub(crate) target_path: String,
}

/// Raw outcome returned after fingerprinting a lettering specimen and ranking candidates.
#[derive(Clone, Debug)]
pub(crate) struct FontRankingOutcome {
    /// Extracted fingerprint when the specimen yields enough glyphs.
    pub(crate) fingerprint: Option<FontFingerprint>,
    /// Ranked candidate matches ordered by distance.
    pub(crate) ranked: Vec<FontMatchRank>,
}

/// Domain protocol implemented by the catalog inspection driver.
pub(crate) trait CatalogInspectionProtocol {
    /// Parse static Hypertext Markup Language (HTML) text into a snapshot.
    fn observe_static_html(&mut self, target: &str, html: &str) -> Result<Snapshot, SourceError>;

    /// Parse static Scalable Vector Graphics (SVG) text into a snapshot.
    #[allow(
        dead_code,
        reason = "Protocol exposes static SVG source capture alongside HTML capture"
    )]
    fn observe_static_svg(&mut self, target: &str, svg: &str) -> Result<Snapshot, SourceError>;

    /// Evaluate one catalog rule against a recorded snapshot.
    fn evaluate_rule(
        &mut self,
        rule: &str,
        snapshot: &Snapshot,
        settings: &RuleSettings,
    ) -> CheckResult;

    /// Serialize and deserialize a snapshot, then evaluate one rule on the replay.
    fn replay_rule(
        &mut self,
        rule: &str,
        snapshot: &Snapshot,
        settings: &RuleSettings,
    ) -> CheckResult;

    /// Create an isolated temporary workspace with optional design files and discover the record.
    fn discover_design_system(
        &mut self,
        design_md: Option<&str>,
        sidecar_json: Option<&str>,
    ) -> DesignDiscoveryOutcome;

    /// Compare a design composition image against a build image and render optional evidence.
    fn compare_comp_and_build(
        &mut self,
        target: &str,
        comp: &RgbaImage,
        build: &RgbaImage,
        config: &CompDiffConfig,
        render_evidence: bool,
    ) -> CompComparisonOutcome;

    /// Check whether a candidate plate reuses pixels cropped from a design composition.
    fn check_reused_comp_crop(
        &mut self,
        comp: &RgbaImage,
        candidate: &RgbaImage,
    ) -> Result<SourcePixelMatchReport, ImageError>;

    /// Run hero quality checks between a design composition and a build image.
    #[allow(
        dead_code,
        reason = "Protocol exposes full image capability surface for future hero scenarios"
    )]
    fn check_hero_quality(
        &mut self,
        comp: &RgbaImage,
        build: &RgbaImage,
    ) -> Result<HeroCheckReport, ImageError>;

    /// Extract a font fingerprint from a specimen image and rank index candidates.
    fn fingerprint_and_rank_fonts(
        &mut self,
        specimen: &RgbaImage,
        index: &FontIndex,
    ) -> Result<FontRankingOutcome, ImageError>;
}
