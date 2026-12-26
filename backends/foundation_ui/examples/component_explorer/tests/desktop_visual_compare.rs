//! Capture side-by-side visual comparisons, diff heatmaps, interactive states, and motion strips.

#[cfg(target_os = "macos")]
mod macos_compare {
    use std::{
        collections::BTreeMap,
        env,
        error::Error,
        fs,
        path::{Path, PathBuf},
        time::Duration,
    };

    use component_explorer::desktop_assets::{launch_assets, native_theme};
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::components::fields::CalendarDate;
    use foundation_ui_native::{
        NativeCore, NativePlatform,
        desktop::{DesktopView, VisualAppearance, VisualDesktop, VisualDesktopOptions, px, size},
        inspect::{
            VisualComparison, VisualCropRect, compare_png_regions, save_comparison_triptych_png,
            save_motion_strip_with_reference_png,
        },
    };

    type CompareResult<T = ()> = Result<T, Box<dyn Error + Send + Sync>>;

    const VIEWPORT_WIDTH: f32 = 1141.0;
    const VIEWPORT_HEIGHT: f32 = 1399.0;
    const DEFAULT_MIN_SSIM: f64 = 0.99;
    const DEFAULT_MAX_DIFF_PCT: f64 = 1.0;

    #[derive(Clone, Debug)]
    struct StoryTarget {
        story_id: String,
        panel_key: Option<String>,
        light_ref: Option<PathBuf>,
        dark_ref: Option<PathBuf>,
    }

    #[derive(Clone, Copy)]
    enum StateAction {
        Invoke(&'static str),
        PointerPress(&'static str),
        PointerRelease(&'static str),
    }

    #[derive(Clone, Copy)]
    struct StateCaptureSpec {
        story_id: &'static str,
        name: &'static str,
        viewport: Option<(f32, f32)>,
        scroll_y: Option<f32>,
        steps: &'static [StateAction],
        cleanup: &'static [StateAction],
        reference_rel: Option<&'static str>,
        reference_crop: Option<VisualCropRect>,
        settle_ms: u64,
        motion_frames_ms: &'static [u64],
        crop_stage: bool,
        crop_element: Option<&'static str>,
        leaves_locked: bool,
    }

    /// Declarative state and motion capture registry per story.
    const STATE_REGISTRY: &[StateCaptureSpec] = &[
        StateCaptureSpec {
            story_id: "16-combobox",
            name: "open-default",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("combobox-default-trigger")],
            cleanup: &[StateAction::Invoke("combobox-default-dismiss")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 200,
            motion_frames_ms: &[0, 100, 200],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "16-combobox",
            name: "open-groups",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("combobox-groups-trigger")],
            cleanup: &[StateAction::Invoke("combobox-groups-dismiss")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 200,
            motion_frames_ms: &[],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "16-combobox",
            name: "open-footer",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("combobox-footer-trigger")],
            cleanup: &[StateAction::Invoke("combobox-footer-dismiss")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 200,
            motion_frames_ms: &[],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "02-button",
            name: "pressed",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::PointerPress("custom-pressed-style")],
            cleanup: &[StateAction::PointerRelease("custom-pressed-style")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 0,
            motion_frames_ms: &[],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "02-button",
            name: "loading",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("loading-toggle-button")],
            cleanup: &[StateAction::Invoke("loading-toggle-button")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 0,
            motion_frames_ms: &[0, 150, 300],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "24-toolbar",
            name: "size-menu",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("toolbar-size")],
            cleanup: &[StateAction::Invoke("toolbar-size")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 200,
            motion_frames_ms: &[0, 100, 200],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "24-toolbar",
            name: "font-open",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("toolbar-font-trigger")],
            cleanup: &[StateAction::Invoke("toolbar-font-trigger")],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 200,
            motion_frames_ms: &[0, 100, 200],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "70-tree",
            name: "expanded-selected",
            viewport: None,
            scroll_y: None,
            steps: &[
                StateAction::Invoke("tree-select-src"),
                StateAction::Invoke("tree-select-tree-rs"),
            ],
            cleanup: &[],
            reference_rel: None,
            reference_crop: None,
            settle_ms: 0,
            motion_frames_ms: &[],
            crop_stage: true,
            crop_element: None,
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "76-alert-dialog",
            name: "default",
            viewport: None,
            scroll_y: None,
            steps: &[StateAction::Invoke("alert-dialog-draft")],
            cleanup: &[StateAction::Invoke("alert-dialog-cancel")],
            reference_rel: Some("stories/76-alert-dialog/checks/04-acceptance/kit/default.png"),
            reference_crop: Some(VisualCropRect::new(552, 350, 896, 299)),
            settle_ms: 300,
            motion_frames_ms: &[],
            crop_stage: true,
            crop_element: Some("alert-dialog-modal"),
            leaves_locked: false,
        },
        StateCaptureSpec {
            story_id: "76-alert-dialog",
            name: "sync",
            viewport: Some((728.0, 881.0)),
            scroll_y: Some(-940.0),
            steps: &[StateAction::Invoke("alert-dialog-sync")],
            cleanup: &[],
            reference_rel: Some("design/explorer-review/reference/states/04-alertdialog-sync.jpg"),
            reference_crop: Some(VisualCropRect::new(280, 176, 896, 302)),
            settle_ms: 300,
            motion_frames_ms: &[0, 150, 300],
            crop_stage: true,
            crop_element: Some("alert-dialog-modal"),
            leaves_locked: true,
        },
    ];

    struct GateConfig {
        min_ssim: f64,
        max_diff_pct: f64,
        max_delta_e: Option<f64>,
        enforce: bool,
    }

    impl GateConfig {
        fn from_env() -> CompareResult<Self> {
            let min_ssim = match env::var("EWE_VISUAL_MIN_SSIM") {
                Ok(val) if !val.trim().is_empty() => val
                    .trim()
                    .parse::<f64>()
                    .map_err(|err| format!("Invalid EWE_VISUAL_MIN_SSIM={val}: {err}"))?,
                _ => DEFAULT_MIN_SSIM,
            };
            let max_diff_pct = match env::var("EWE_VISUAL_MAX_DIFF_PCT") {
                Ok(val) if !val.trim().is_empty() => val
                    .trim()
                    .parse::<f64>()
                    .map_err(|err| format!("Invalid EWE_VISUAL_MAX_DIFF_PCT={val}: {err}"))?,
                _ => DEFAULT_MAX_DIFF_PCT,
            };
            let max_delta_e = match env::var("EWE_VISUAL_MAX_DELTA_E") {
                Ok(val) if !val.trim().is_empty() => Some(
                    val.trim()
                        .parse::<f64>()
                        .map_err(|err| format!("Invalid EWE_VISUAL_MAX_DELTA_E={val}: {err}"))?,
                ),
                _ => None,
            };
            let enforce = !matches!(
                env::var("EWE_VISUAL_ENFORCE").ok().as_deref(),
                Some("0" | "false" | "FALSE" | "no")
            );
            Ok(Self {
                min_ssim,
                max_diff_pct,
                max_delta_e,
                enforce,
            })
        }

        fn evaluate(&self, report: &VisualComparison) -> bool {
            report.non_blank
                && report.ssim >= self.min_ssim
                && report.differing_pixel_percent < self.max_diff_pct
                && self
                    .max_delta_e
                    .is_none_or(|limit| report.mean_delta_e <= limit)
        }
    }

    struct SummaryRow {
        story_id: String,
        capture: String,
        mode: &'static str,
        dimensions: String,
        ssim: String,
        delta_e: String,
        mean_diff: String,
        diff_pct: String,
        status: &'static str,
        actual_path: PathBuf,
        comparison_path: Option<PathBuf>,
        strip_path: Option<PathBuf>,
    }

    pub fn run() -> CompareResult {
        let workbench = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../.workbenches/foundation_ui_platforms");
        let gate = GateConfig::from_env()?;
        let targets = load_targets(&workbench)?;
        let registered_state_refs = load_state_reference_index(&workbench)?;
        let filter = parse_filter();
        let mut selected: Vec<StoryTarget> = if filter.is_empty() {
            targets
                .into_iter()
                .filter(|target| target.panel_key.is_some())
                .collect()
        } else {
            let matched: Vec<StoryTarget> = targets
                .into_iter()
                .filter(|target| matches_filter(target, &filter))
                .collect();
            if matched.is_empty() {
                return Err(
                    format!("EWE_VISUAL_FILTER matched no stories: {}", filter.join(",")).into(),
                );
            }
            matched
        };

        // Capture catalog-level targets (panel_key == None) before opening any panel detail.
        selected.sort_by_key(|target| target.panel_key.is_some());

        let out_override = env::var_os("EWE_VISUAL_OUT_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);

        eprintln!(
            "Opening Component Explorer off-screen Metal window (state refs indexed: {})...",
            registered_state_refs.values().map(Vec::len).sum::<usize>()
        );
        let mut desktop = open_desktop()?;
        let mut panel_open = false;
        let mut needs_reopen = false;
        let mut rows = Vec::new();

        for target in &selected {
            if needs_reopen {
                desktop = open_desktop()?;
                panel_open = false;
                needs_reopen = false;
            }
            let out_dir = match &out_override {
                Some(root) => root.join(&target.story_id),
                None => workbench
                    .join("stories")
                    .join(&target.story_id)
                    .join("checks/04-acceptance/desktop"),
            };
            fs::create_dir_all(&out_dir)?;
            capture_story(
                &mut desktop,
                &mut panel_open,
                &mut needs_reopen,
                target,
                &workbench,
                &out_dir,
                &gate,
                &mut rows,
            )?;
        }

        print_summary(&rows, &gate);

        let failures: Vec<&SummaryRow> = rows.iter().filter(|row| row.status == "FAIL").collect();
        if gate.enforce && !failures.is_empty() {
            return Err(format!(
                "Visual similarity gate failed for {} capture(s) (min SSIM {:.3}, max DiffPct < {:.2}%)",
                failures.len(),
                gate.min_ssim,
                gate.max_diff_pct
            )
            .into());
        }
        Ok(())
    }

    fn open_desktop() -> CompareResult<VisualDesktop> {
        let ctx = foundation_core::env::try_host()?;
        component_explorer::install(&ctx);
        if let Some(today) = CalendarDate::new(2026, 12, 15) {
            ctx.store(component_explorer::CalendarToday(today));
        }
        let core = NativeCore::builder(
            NativePlatform::Desktop,
            ctx,
            component_explorer::registry::<false>()?,
        )
        .build();
        let view = block_on_future_scoped(DesktopView::from_action(
            &core,
            "host:component_catalog".into(),
        ))?;

        let theme = native_theme()?;
        let launch = launch_assets();
        let options = VisualDesktopOptions::from_dimensions(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
            .with_theme(&theme)
            .with_launch(&launch, true)
            .with_appearance(VisualAppearance::Light);
        Ok(VisualDesktop::open_with_options(view, Some(core), options)?)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Per-story capture threads desktop session and report accumulators"
    )]
    fn capture_story(
        desktop: &mut VisualDesktop,
        panel_open: &mut bool,
        needs_reopen: &mut bool,
        target: &StoryTarget,
        workbench: &Path,
        out_dir: &Path,
        gate: &GateConfig,
        rows: &mut Vec<SummaryRow>,
    ) -> CompareResult {
        let panel_label = target.panel_key.as_deref().unwrap_or("catalog").to_owned();
        eprintln!("Capturing {} ({})...", target.story_id, panel_label);

        if let Some(panel_key) = &target.panel_key {
            let button_id = if *panel_open {
                format!("panel-side-{panel_key}")
            } else {
                format!("gallery-side-{panel_key}")
            };
            let opened = desktop.invoke_named(&button_id)?;
            if !opened {
                return Err(format!("Failed to open panel {panel_key} via {button_id}").into());
            }
            *panel_open = true;
            if let Some(error) = desktop.surface_error() {
                return Err(format!("Surface error opening {panel_key}: {error}").into());
            }
        }

        desktop.set_appearance(VisualAppearance::Light)?;
        let stage_crop = actual_stage_crop(desktop, target.panel_key.is_some())?;
        let actual_light = out_dir.join("actual-light.png");
        desktop.save_png(&actual_light)?;
        let light_row = build_row(
            &target.story_id,
            &panel_label,
            "light",
            target.light_ref.as_deref(),
            None,
            &actual_light,
            stage_crop,
            &out_dir.join("side_by_side_light.png"),
            None,
            gate,
        )?;
        if light_row.status == "BLANK" {
            return Err(format!(
                "Rendered light capture for {} is uniform/blank: {}",
                target.story_id,
                actual_light.display()
            )
            .into());
        }
        rows.push(light_row);

        if let Some(dark_ref) = target.dark_ref.as_deref() {
            desktop.set_appearance(VisualAppearance::Dark)?;
            let actual_dark = out_dir.join("actual-dark.png");
            desktop.save_png(&actual_dark)?;
            let dark_row = build_row(
                &target.story_id,
                &panel_label,
                "dark",
                Some(dark_ref),
                None,
                &actual_dark,
                stage_crop,
                &out_dir.join("side_by_side_dark.png"),
                None,
                gate,
            )?;
            if dark_row.status == "BLANK" {
                return Err(format!(
                    "Rendered dark capture for {} is uniform/blank: {}",
                    target.story_id,
                    actual_dark.display()
                )
                .into());
            }
            rows.push(dark_row);
            desktop.set_appearance(VisualAppearance::Light)?;
        }

        for spec in STATE_REGISTRY
            .iter()
            .filter(|spec| spec.story_id == target.story_id)
        {
            capture_state(desktop, spec, workbench, out_dir, gate, rows)?;
            if spec.leaves_locked {
                *needs_reopen = true;
            }
        }

        Ok(())
    }

    fn capture_state(
        desktop: &mut VisualDesktop,
        spec: &StateCaptureSpec,
        workbench: &Path,
        out_dir: &Path,
        gate: &GateConfig,
        rows: &mut Vec<SummaryRow>,
    ) -> CompareResult {
        if let Some((width, height)) = spec.viewport {
            desktop.resize(size(px(width), px(height)))?;
        }
        if let Some(y) = spec.scroll_y {
            desktop.scroll_to_offset("panel-detail-scroll", px(y))?;
        }
        apply_actions(desktop, spec.steps)?;
        if let Some(error) = desktop.surface_error() {
            return Err(format!(
                "Surface error in {} state {}: {error}",
                spec.story_id, spec.name
            )
            .into());
        }

        let stage_crop = actual_stage_crop(desktop, spec.crop_stage)?;
        let ref_path = spec.reference_rel.map(|rel| workbench.join(rel));
        let strip_ref_crop = match ref_path.as_deref() {
            Some(path) => {
                let probe = compare_png_regions(path, None, path, None)?;
                reference_stage_crop(path, probe.reference_width, probe.reference_height)
            }
            None => None,
        };
        let strip_path = if spec.motion_frames_ms.is_empty() {
            None
        } else {
            let mut frame_paths = Vec::with_capacity(spec.motion_frames_ms.len());
            let mut prev_ms = 0_u64;
            for &ms in spec.motion_frames_ms {
                let delta = ms.saturating_sub(prev_ms);
                if delta > 0 {
                    desktop.advance_animation(Duration::from_millis(delta))?;
                }
                prev_ms = ms;
                let frame_path = out_dir.join(format!("motion-{}-{}ms.png", spec.name, ms));
                desktop.save_png(&frame_path)?;
                frame_paths.push(frame_path);
            }
            let refs: Vec<&Path> = frame_paths.iter().map(PathBuf::as_path).collect();
            let strip = out_dir.join(format!("motion-{}-strip.png", spec.name));
            save_motion_strip_with_reference_png(
                ref_path.as_deref(),
                strip_ref_crop,
                &refs,
                stage_crop,
                &strip,
            )?;
            Some(strip)
        };

        let elapsed_ms = spec.motion_frames_ms.last().copied().unwrap_or(0);
        if spec.settle_ms > elapsed_ms {
            desktop.advance_animation(Duration::from_millis(spec.settle_ms - elapsed_ms))?;
        }
        let actual_crop = match spec.crop_element {
            Some(element_id) => Some(desktop.named_crop_rect(element_id)?.ok_or_else(|| {
                format!(
                    "Missing crop element {element_id} in {} state {}",
                    spec.story_id, spec.name
                )
            })?),
            None => stage_crop,
        };
        let actual_path = out_dir.join(format!("state-{}-actual.png", spec.name));
        desktop.save_png(&actual_path)?;

        let side_path = out_dir.join(format!("state-{}-side_by_side.png", spec.name));
        let row = build_row(
            spec.story_id,
            spec.name,
            "state",
            ref_path.as_deref(),
            spec.reference_crop,
            &actual_path,
            actual_crop,
            &side_path,
            strip_path,
            gate,
        )?;
        if row.status == "BLANK" {
            return Err(format!(
                "Rendered state capture {} ({}) is uniform/blank",
                spec.story_id, spec.name
            )
            .into());
        }
        rows.push(row);

        apply_actions(desktop, spec.cleanup)?;
        if spec.scroll_y.is_some() && !spec.leaves_locked {
            desktop.scroll_to_offset("panel-detail-scroll", px(0.0))?;
        }
        if spec.viewport.is_some() {
            desktop.resize(size(px(VIEWPORT_WIDTH), px(VIEWPORT_HEIGHT)))?;
        }
        Ok(())
    }

    fn apply_actions(desktop: &mut VisualDesktop, actions: &[StateAction]) -> CompareResult {
        for action in actions {
            match *action {
                StateAction::Invoke(name) => {
                    if !desktop.invoke_named(name)? {
                        return Err(format!("Missing or un-invocable control: {name}").into());
                    }
                }
                StateAction::PointerPress(name) => {
                    let bounds = desktop
                        .named_bounds(name)
                        .ok_or_else(|| format!("Missing bounds for pointer_press: {name}"))?;
                    desktop.pointer_press(bounds.center())?;
                }
                StateAction::PointerRelease(name) => {
                    let bounds = desktop
                        .named_bounds(name)
                        .ok_or_else(|| format!("Missing bounds for pointer_release: {name}"))?;
                    desktop.pointer_release(bounds.center())?;
                }
            }
        }
        Ok(())
    }

    fn actual_stage_crop(
        desktop: &mut VisualDesktop,
        crop_stage: bool,
    ) -> CompareResult<Option<VisualCropRect>> {
        if !crop_stage {
            return Ok(None);
        }
        Ok(desktop.named_crop_rect("panel-detail-scroll")?)
    }

    fn reference_stage_crop(
        reference_path: &Path,
        ref_w: u32,
        ref_h: u32,
    ) -> Option<VisualCropRect> {
        let path_str = reference_path.to_string_lossy();
        if path_str.contains("/reference/light/") || path_str.contains("/reference/dark/") {
            // Crop past the 255px sidebar, 147px titlebar+header+gap, and 29px status bar to match panel-detail-scroll.
            return Some(VisualCropRect {
                x: 255,
                y: 147,
                width: ref_w.saturating_sub(255),
                height: ref_h.saturating_sub(176),
            });
        }
        if path_str.contains("/reference/states/") && ref_w == 1456 && ref_h == 1762 {
            // Narrow state reference has no sidebar; crop only titlebar and status bar.
            return Some(VisualCropRect {
                x: 0,
                y: 68,
                width: ref_w,
                height: ref_h.saturating_sub(126),
            });
        }
        None
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Summary builder combines paths, crops, and gate result"
    )]
    fn build_row(
        story_id: &str,
        capture: &str,
        mode: &'static str,
        reference: Option<&Path>,
        reference_crop_override: Option<VisualCropRect>,
        actual_path: &Path,
        actual_crop: Option<VisualCropRect>,
        comparison_output: &Path,
        strip_path: Option<PathBuf>,
        gate: &GateConfig,
    ) -> CompareResult<SummaryRow> {
        if let Some(ref_path) = reference {
            let ref_crop = if let Some(crop) = reference_crop_override {
                Some(crop)
            } else {
                let full_probe = compare_png_regions(ref_path, None, actual_path, None)?;
                reference_stage_crop(
                    ref_path,
                    full_probe.reference_width,
                    full_probe.reference_height,
                )
            };
            let report = save_comparison_triptych_png(
                ref_path,
                ref_crop,
                actual_path,
                actual_crop,
                comparison_output,
            )?;
            let status = if !report.non_blank {
                "BLANK"
            } else if gate.evaluate(&report) {
                "PASS"
            } else {
                "FAIL"
            };
            Ok(SummaryRow {
                story_id: story_id.to_owned(),
                capture: capture.to_owned(),
                mode,
                dimensions: format!(
                    "{}x{} -> {}x{}",
                    report.actual_width,
                    report.actual_height,
                    report.compared_width,
                    report.compared_height
                ),
                ssim: format!("{:.3}", report.ssim),
                delta_e: format!("{:.2}", report.mean_delta_e),
                mean_diff: format!("{:.2}", report.mean_rgb_diff),
                diff_pct: format!("{:.1}%", report.differing_pixel_percent),
                status,
                actual_path: actual_path.to_path_buf(),
                comparison_path: Some(comparison_output.to_path_buf()),
                strip_path,
            })
        } else {
            let report = compare_png_regions(actual_path, actual_crop, actual_path, actual_crop)?;
            let status = if report.non_blank { "INFO" } else { "BLANK" };
            Ok(SummaryRow {
                story_id: story_id.to_owned(),
                capture: capture.to_owned(),
                mode,
                dimensions: format!("{}x{} (no ref)", report.actual_width, report.actual_height),
                ssim: "-".to_owned(),
                delta_e: "-".to_owned(),
                mean_diff: "-".to_owned(),
                diff_pct: "-".to_owned(),
                status,
                actual_path: actual_path.to_path_buf(),
                comparison_path: None,
                strip_path,
            })
        }
    }

    fn load_state_reference_index(
        workbench: &Path,
    ) -> CompareResult<BTreeMap<String, Vec<PathBuf>>> {
        let assets_tsv = fs::read_to_string(workbench.join("checks/visual-reference/assets.tsv"))?;
        let mut by_story: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
        for line in assets_tsv.lines().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 5 {
                continue;
            }
            let rel_path = cols[0];
            if !rel_path.starts_with("design/explorer-review/reference/states/") {
                continue;
            }
            for story in cols[4].split(',').map(str::trim).filter(|s| !s.is_empty()) {
                by_story
                    .entry(story.to_owned())
                    .or_default()
                    .push(workbench.join(rel_path));
            }
        }
        Ok(by_story)
    }

    fn load_targets(workbench: &Path) -> CompareResult<Vec<StoryTarget>> {
        let source_map = fs::read_to_string(workbench.join("source-map.md"))?;
        let images_tsv = fs::read_to_string(workbench.join("design/explorer-review/images.tsv"))?;

        let gallery_pairs = parse_gallery_assignments(&source_map)?;
        let (light_refs, dark_refs) = parse_reference_maps(&images_tsv, workbench)?;

        let mut targets = Vec::with_capacity(gallery_pairs.len() + 1);
        for (panel_key, story_id) in gallery_pairs {
            // Skip 98-welcome because #3040 removes Welcome from Explorer navigation.
            if story_id == "98-welcome" {
                continue;
            }
            let slug = normalize_panel_key(&panel_key);
            let light_ref = light_refs.get(&slug).cloned();
            let dark_ref = dark_refs.get(&slug).cloned();
            targets.push(StoryTarget {
                story_id,
                panel_key: Some(panel_key),
                light_ref,
                dark_ref,
            });
        }
        targets.push(StoryTarget {
            story_id: "20-app-menu-bar".to_owned(),
            panel_key: None,
            light_ref: None,
            dark_ref: None,
        });
        Ok(targets)
    }

    fn parse_gallery_assignments(source_map: &str) -> CompareResult<Vec<(String, String)>> {
        let Some((_, section)) = source_map.split_once("## Gallery assignments") else {
            return Err("Missing Gallery assignments section in source-map.md".into());
        };
        let mut pairs = Vec::new();
        for line in section.lines() {
            if !line.starts_with("| Gallery |") {
                continue;
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            if cells.len() < 4 {
                continue;
            }
            let panel = cells[2].trim_matches('`').trim();
            let link = cells[3];
            let Some((_, rest)) = link.split_once("(stories/") else {
                continue;
            };
            let Some((story_id, _)) = rest.split_once("/STORY.md)") else {
                continue;
            };
            pairs.push((panel.to_owned(), story_id.to_owned()));
        }
        if pairs.is_empty() {
            return Err("Parsed zero gallery assignments from source-map.md".into());
        }
        Ok(pairs)
    }

    fn parse_reference_maps(
        images_tsv: &str,
        workbench: &Path,
    ) -> CompareResult<(BTreeMap<String, PathBuf>, BTreeMap<String, PathBuf>)> {
        let review_dir = workbench.join("design/explorer-review");
        let mut light = BTreeMap::new();
        let mut dark = BTreeMap::new();

        for line in images_tsv.lines().skip(1) {
            let Some(rel_path) = line.split('\t').next() else {
                continue;
            };
            if rel_path.contains("-page") || rel_path.contains("-open") {
                continue;
            }
            if let Some(file_name) = rel_path.strip_prefix("reference/light/") {
                if let Some(slug) = normalize_ref_filename(file_name) {
                    light.insert(slug, review_dir.join(rel_path));
                }
            } else if let Some(file_name) = rel_path.strip_prefix("reference/dark/") {
                if let Some(slug) = normalize_ref_filename(file_name) {
                    dark.insert(slug, review_dir.join(rel_path));
                }
            }
        }
        if light.is_empty() {
            return Err("Parsed zero light references from images.tsv".into());
        }
        Ok((light, dark))
    }

    fn normalize_panel_key(panel: &str) -> String {
        let lower = panel.to_ascii_lowercase().replace('_', "");
        if lower == "welcome" {
            "introduction".to_owned()
        } else {
            lower
        }
    }

    fn normalize_ref_filename(file_name: &str) -> Option<String> {
        let stem = file_name.strip_suffix(".jpg")?;
        let (_, name) = stem.split_once('-')?;
        let cleaned = name
            .replace("-visual-only", "")
            .replace('-', "")
            .to_ascii_lowercase();
        Some(cleaned)
    }

    fn parse_filter() -> Vec<String> {
        env::var("EWE_VISUAL_FILTER")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .map(str::to_ascii_lowercase)
            .collect()
    }

    fn matches_filter(target: &StoryTarget, filter: &[String]) -> bool {
        let story_lower = target.story_id.to_ascii_lowercase();
        let story_slug = story_lower
            .split_once('-')
            .map_or(story_lower.as_str(), |(_, slug)| slug);
        let panel_lower = target
            .panel_key
            .as_deref()
            .map_or_default(str::to_ascii_lowercase);
        filter.iter().any(|token| {
            token == &story_lower
                || token == story_slug
                || (!panel_lower.is_empty() && token == &panel_lower)
        })
    }

    fn print_summary(rows: &[SummaryRow], gate: &GateConfig) {
        println!();
        println!(
            "Gate: min_ssim={:.3}, max_diff_pct<{:.2}%, max_delta_e={}, enforce={}",
            gate.min_ssim,
            gate.max_diff_pct,
            gate.max_delta_e
                .map_or_else(|| "none".to_owned(), |v| format!("{v:.2}")),
            gate.enforce
        );
        println!(
            "{:<18} {:<18} {:<6} {:<24} {:<6} {:<7} {:<8} {:<8} {:<6}",
            "Story",
            "Capture",
            "Mode",
            "StageCrop",
            "SSIM",
            "DeltaE",
            "MeanDiff",
            "DiffPct",
            "Status"
        );
        println!("{}", "-".repeat(110));
        for row in rows {
            println!(
                "{:<18} {:<18} {:<6} {:<24} {:<6} {:<7} {:<8} {:<8} {:<6}",
                row.story_id,
                row.capture,
                row.mode,
                row.dimensions,
                row.ssim,
                row.delta_e,
                row.mean_diff,
                row.diff_pct,
                row.status
            );
            println!("  actual: {}", row.actual_path.display());
            if let Some(cmp_path) = &row.comparison_path {
                println!("  triptych: {}", cmp_path.display());
            }
            if let Some(strip) = &row.strip_path {
                println!("  motion_strip: {}", strip.display());
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    macos_compare::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {}
