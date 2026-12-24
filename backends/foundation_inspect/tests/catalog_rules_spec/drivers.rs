//! Concrete Rust protocol driver for the Stories 04 to 10 catalog specification.
//!
//! This driver translates protocol calls directly to `foundation_inspect` APIs.
//! It contains zero business assertions.

use std::fs;

use foundation_inspect::images::{
    detect_reused_comp_crop, evaluate_comp_diff, evaluate_hero_checks, fingerprint_glyph_image,
    rank_font_candidates, render_diff_heatmap, render_side_by_side, CompDiffConfig,
    FontFingerprintConfig, FontIndex, FontRankConfig, HeroCheckConfig, HeroCheckReport, ImageError,
    ImageLimits, RgbaImage, SourcePixelCheckConfig, SourcePixelMatchReport,
};
use foundation_inspect::shared::{
    evaluate, load_design_system, CheckResult, RuleSettings, Snapshot,
};
use foundation_inspect::source::{observe_html, observe_svg, SourceError, SourceScanLimits};
use tempfile::TempDir;

use crate::protocol::{
    CatalogInspectionProtocol, CompComparisonOutcome, DesignDiscoveryOutcome, FontRankingOutcome,
};

/// In-process Rust driver backed by `foundation_inspect`.
#[derive(Default)]
pub(crate) struct RustCatalogDriver {
    temp_dirs: Vec<TempDir>,
}

impl CatalogInspectionProtocol for RustCatalogDriver {
    fn observe_static_html(&mut self, target: &str, html: &str) -> Result<Snapshot, SourceError> {
        observe_html(target, html, SourceScanLimits::default())
    }

    fn observe_static_svg(&mut self, target: &str, svg: &str) -> Result<Snapshot, SourceError> {
        observe_svg(target, svg, SourceScanLimits::default())
    }

    fn evaluate_rule(
        &mut self,
        rule: &str,
        snapshot: &Snapshot,
        settings: &RuleSettings,
    ) -> CheckResult {
        evaluate(rule, snapshot, settings)
    }

    fn replay_rule(
        &mut self,
        rule: &str,
        snapshot: &Snapshot,
        settings: &RuleSettings,
    ) -> CheckResult {
        let encoded = serde_json::to_string(snapshot).expect("serialize snapshot for replay");
        let decoded: Snapshot =
            serde_json::from_str(&encoded).expect("deserialize snapshot for replay");
        evaluate(rule, &decoded, settings)
    }

    fn discover_design_system(
        &mut self,
        design_md: Option<&str>,
        sidecar_json: Option<&str>,
    ) -> DesignDiscoveryOutcome {
        let dir = TempDir::new().expect("create isolated workspace");
        let root = dir.path();
        let docs_dir = root.join("docs");
        let src_dir = root.join("src").join("components");
        fs::create_dir_all(&docs_dir).expect("create docs directory");
        fs::create_dir_all(&src_dir).expect("create components directory");

        if let Some(content) = design_md {
            fs::write(docs_dir.join("DESIGN.md"), content).expect("write DESIGN.md");
        }
        if let Some(sidecar) = sidecar_json {
            fs::write(root.join("design.json"), sidecar).expect("write design.json sidecar");
        }

        let target_file = src_dir.join("Card.tsx");
        fs::write(&target_file, "export const Card = () => null;").expect("write target file");

        let record = load_design_system(&target_file, root, None, None);
        let target_path = target_file.to_string_lossy().into_owned();
        self.temp_dirs.push(dir);

        DesignDiscoveryOutcome {
            record,
            target_path,
        }
    }

    fn compare_comp_and_build(
        &mut self,
        target: &str,
        comp: &RgbaImage,
        build: &RgbaImage,
        config: &CompDiffConfig,
        render_evidence: bool,
    ) -> CompComparisonOutcome {
        let diff = evaluate_comp_diff(target, comp, build, config);
        let limits = ImageLimits::default();
        let (heatmap, side_by_side) = if render_evidence {
            (
                render_diff_heatmap(comp, build, &limits).ok(),
                render_side_by_side(comp, build, &limits).ok(),
            )
        } else {
            (None, None)
        };
        CompComparisonOutcome {
            diff,
            heatmap,
            side_by_side,
        }
    }

    fn check_reused_comp_crop(
        &mut self,
        comp: &RgbaImage,
        candidate: &RgbaImage,
    ) -> Result<SourcePixelMatchReport, ImageError> {
        detect_reused_comp_crop(comp, candidate, &SourcePixelCheckConfig::default())
    }

    fn check_hero_quality(
        &mut self,
        comp: &RgbaImage,
        build: &RgbaImage,
    ) -> Result<HeroCheckReport, ImageError> {
        evaluate_hero_checks(comp, build, &HeroCheckConfig::default())
    }

    fn fingerprint_and_rank_fonts(
        &mut self,
        specimen: &RgbaImage,
        index: &FontIndex,
    ) -> Result<FontRankingOutcome, ImageError> {
        let fingerprint = fingerprint_glyph_image(specimen, &FontFingerprintConfig::default())?;
        let ranked = match &fingerprint {
            Some(fp) => rank_font_candidates(fp, index, &FontRankConfig::default()),
            None => Vec::new(),
        };
        Ok(FontRankingOutcome {
            fingerprint,
            ranked,
        })
    }
}
