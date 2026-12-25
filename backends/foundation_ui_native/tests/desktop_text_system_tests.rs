use std::borrow::Cow;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use foundation_ui::font::{FontPlatform, WoffLimits};
use foundation_ui_native::desktop::{
    desktop_platform_with_text_system, FoundationTextSystem, FoundationTextSystemConfig,
};
use gpui::{
    px, Action, ActivityGuard, AnyWindowHandle, BackgroundExecutor, Bounds, ClipboardItem,
    CursorStyle, DevicePixels, Font, FontId, FontMetrics, FontRun, FontStyle, ForegroundExecutor,
    GlyphId, Keymap, LineLayout, Menu, MenuItem, PathPromptOptions, Pixels, Platform,
    PlatformDisplay, PlatformKeyboardLayout, PlatformKeyboardMapper, PlatformTextSystem,
    PlatformWindow, RenderGlyphParams, Result, SharedString, Size, Task, TextRenderingMode,
    ThermalState, WindowAppearance, WindowParams,
};

#[derive(Default)]
struct RecordingTextSystem {
    installed: Vec<String>,
    added_batches: Mutex<Vec<Vec<Vec<u8>>>>,
    requested_fonts: Mutex<Vec<Font>>,
    layout_runs: Mutex<Vec<Vec<FontRun>>>,
}

impl RecordingTextSystem {
    fn with_installed(names: &[&str]) -> Self {
        Self {
            installed: names.iter().map(|s| (*s).to_owned()).collect(),
            ..Self::default()
        }
    }
}

impl PlatformTextSystem for RecordingTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        let batch = fonts.into_iter().map(Cow::into_owned).collect();
        self.added_batches.lock().unwrap().push(batch);
        Ok(())
    }

    fn all_font_names(&self) -> Vec<String> {
        self.installed.clone()
    }

    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        self.requested_fonts.lock().unwrap().push(descriptor.clone());
        let id = match descriptor.style {
            FontStyle::Italic | FontStyle::Oblique => FontId(2),
            FontStyle::Normal => FontId(1),
        };
        Ok(id)
    }

    fn font_metrics(&self, _font_id: FontId) -> FontMetrics {
        FontMetrics {
            units_per_em: 1000,
            ascent: 1025.0,
            descent: -275.0,
            line_gap: 0.0,
            underline_position: -95.0,
            underline_thickness: 60.0,
            cap_height: 698.0,
            x_height: 516.0,
            bounding_box: Bounds::default(),
        }
    }

    fn typographic_bounds(&self, _font_id: FontId, _glyph_id: GlyphId) -> Result<Bounds<f32>> {
        Ok(Bounds::default())
    }

    fn advance(&self, _font_id: FontId, _glyph_id: GlyphId) -> Result<Size<f32>> {
        Ok(Size::default())
    }

    fn glyph_for_char(&self, _font_id: FontId, _ch: char) -> Option<GlyphId> {
        None
    }

    fn glyph_raster_bounds(&self, _params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        Ok(Bounds::default())
    }

    fn rasterize_glyph(
        &self,
        _params: &RenderGlyphParams,
        _raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        Ok((Size::default(), Vec::new()))
    }

    fn layout_line(&self, _text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.layout_runs.lock().unwrap().push(runs.to_vec());
        LineLayout {
            font_size,
            ..LineLayout::default()
        }
    }

    fn recommended_rendering_mode(
        &self,
        _font_id: FontId,
        _font_size: Pixels,
    ) -> TextRenderingMode {
        TextRenderingMode::Grayscale
    }
}

fn forged_oversized_woff() -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(b"wOFF\0\x01\0\0");
    data.extend_from_slice(&68u32.to_be_bytes());
    data.extend_from_slice(&1u16.to_be_bytes());
    data.extend_from_slice(&[0; 2]);
    data.extend_from_slice(&u32::MAX.to_be_bytes());
    data.extend_from_slice(&[0; 24]);
    data.extend_from_slice(b"glyf");
    data.extend_from_slice(&64u32.to_be_bytes());
    data.extend_from_slice(&4u32.to_be_bytes());
    data.extend_from_slice(&u32::MAX.to_be_bytes());
    data.extend_from_slice(&[0; 4]);
    data.extend_from_slice(&[0x78, 0x9c, 0x03, 0x00]);
    data
}

#[test]
fn foundation_text_system_resolves_css_stacks_for_windows_and_macos() {
    let inner = Arc::new(RecordingTextSystem::with_installed(&[
        "Consolas",
        "Segoe UI",
    ]));
    let text_system = FoundationTextSystem::with_config(
        inner.clone(),
        FoundationTextSystemConfig::new().with_platform(FontPlatform::Windows),
    );

    let font = Font {
        family: SharedString::from("MissingFont, monospace"),
        ..Font::default()
    };
    let _ = text_system.font_id(&font).expect("resolves monospace");

    let recorded = inner.requested_fonts.lock().unwrap();
    assert_eq!(recorded.last().unwrap().family.as_ref(), "Consolas");
}

#[test]
fn foundation_text_system_deduplicates_fonts_and_rejects_oversized_woff() {
    let inner = Arc::new(RecordingTextSystem::default());
    let text_system = FoundationTextSystem::with_config(
        inner.clone(),
        FoundationTextSystemConfig::new()
            .with_woff_limits(WoffLimits::new().with_max_table_bytes(1024)),
    );

    // Oversized WOFF fails before reaching the inner text system.
    assert!(text_system
        .add_fonts(vec![Cow::Owned(forged_oversized_woff())])
        .is_err());
    assert!(inner.added_batches.lock().unwrap().is_empty());

    // Identical raw font bytes are forwarded only once.
    text_system
        .add_fonts(vec![Cow::Borrowed(b"raw-font-a")])
        .expect("first registration succeeds");
    text_system
        .add_fonts(vec![Cow::Borrowed(b"raw-font-a")])
        .expect("duplicate registration is ignored");
    let batches = inner.added_batches.lock().unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].len(), 1);
}

#[test]
fn foundation_text_system_splits_italic_emoji_runs_into_upright_segments() {
    let inner = Arc::new(RecordingTextSystem::with_installed(&["Inter"]));
    let text_system = FoundationTextSystem::new(inner.clone());

    let italic_font = Font {
        family: SharedString::from("Inter"),
        style: FontStyle::Italic,
        ..Font::default()
    };
    let italic_id = text_system.font_id(&italic_font).expect("italic font id");
    assert_eq!(italic_id, FontId(2));

    let text = "hi 😀 end";
    let _ = text_system.layout_line(
        text,
        px(16.0),
        &[FontRun {
            len: text.len(),
            font_id: italic_id,
        }],
    );

    let recorded = inner.layout_runs.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(
        recorded[0],
        vec![
            FontRun {
                len: "hi ".len(),
                font_id: FontId(2),
            },
            FontRun {
                len: "😀".len(),
                font_id: FontId(1),
            },
            FontRun {
                len: " end".len(),
                font_id: FontId(2),
            },
        ]
    );
}

struct StubPlatform {
    text_system: Arc<dyn PlatformTextSystem>,
}

impl Platform for StubPlatform {
    fn platform_info(&self) -> gpui::PlatformInfo {
        unimplemented!("not exercised by text_system override test")
    }
    fn background_executor(&self) -> BackgroundExecutor {
        unimplemented!("not exercised by text_system override test")
    }
    fn foreground_executor(&self) -> ForegroundExecutor {
        unimplemented!("not exercised by text_system override test")
    }
    fn text_system(&self) -> Arc<dyn PlatformTextSystem> {
        Arc::clone(&self.text_system)
    }
    fn run(&self, _on_finish_launching: Box<dyn 'static + FnOnce()>) {}
    fn quit(&self) {}
    fn restart(&self, _binary_path: Option<PathBuf>, _arguments: Vec<OsString>) {}
    fn activate(&self, _ignoring_other_apps: bool) {}
    fn hide(&self) {}
    fn hide_other_apps(&self) {}
    fn unhide_other_apps(&self) {}
    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        Vec::new()
    }
    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }
    fn on_displays_changed(&self, _callback: Box<dyn FnMut()>) {}
    fn active_window(&self) -> Option<AnyWindowHandle> {
        None
    }
    fn open_window(
        &self,
        _handle: AnyWindowHandle,
        _options: WindowParams,
    ) -> Result<Box<dyn PlatformWindow>> {
        unimplemented!("not exercised by text_system override test")
    }
    fn window_appearance(&self) -> WindowAppearance {
        WindowAppearance::Light
    }
    fn open_url(&self, _url: &str) {}
    fn on_open_urls(&self, _callback: Box<dyn FnMut(Vec<String>)>) {}
    fn register_url_scheme(&self, _url: &str) -> Task<Result<()>> {
        Task::ready(Ok(()))
    }
    fn prompt_for_paths(
        &self,
        _options: PathPromptOptions,
    ) -> futures_channel::oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
        unimplemented!("not exercised by text_system override test")
    }
    fn prompt_for_new_path(
        &self,
        _directory: &Path,
        _suggested_name: Option<&str>,
    ) -> futures_channel::oneshot::Receiver<Result<Option<PathBuf>>> {
        unimplemented!("not exercised by text_system override test")
    }
    fn can_select_mixed_files_and_dirs(&self) -> bool {
        false
    }
    fn reveal_path(&self, _path: &Path) {}
    fn open_with_system(&self, _path: &Path) {}
    fn on_quit(&self, _callback: Box<dyn FnMut() -> bool>) {}
    fn on_reopen(&self, _callback: Box<dyn FnMut()>) {}
    fn on_system_sleep(&self, _callback: Box<dyn FnMut()>) {}
    fn on_system_wake(&self, _callback: Box<dyn FnMut()>) {}
    fn set_menus(&self, _menus: Vec<Menu>, _keymap: &Keymap) {}
    fn set_dock_menu(&self, _menu: Vec<MenuItem>, _keymap: &Keymap) {}
    fn on_app_menu_action(&self, _callback: Box<dyn FnMut(&dyn Action)>) {}
    fn on_will_open_app_menu(&self, _callback: Box<dyn FnMut()>) {}
    fn on_validate_app_menu_command(&self, _callback: Box<dyn FnMut(&dyn Action) -> bool>) {}
    fn thermal_state(&self) -> ThermalState {
        ThermalState::Nominal
    }
    fn on_thermal_state_change(&self, _callback: Box<dyn FnMut()>) {}
    fn prevent_idle_sleep(&self, _reason: &str) -> Task<Result<ActivityGuard>> {
        unimplemented!("not exercised by text_system override test")
    }
    fn app_path(&self) -> Result<PathBuf> {
        Ok(PathBuf::new())
    }
    fn path_for_auxiliary_executable(&self, _name: &str) -> Result<PathBuf> {
        Ok(PathBuf::new())
    }
    fn set_cursor_style(&self, _style: CursorStyle) {}
    fn hide_cursor_until_mouse_moves(&self) {}
    fn is_cursor_visible(&self) -> bool {
        true
    }
    fn should_auto_hide_scrollbars(&self) -> bool {
        false
    }
    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        None
    }
    fn write_to_clipboard(&self, _item: ClipboardItem) {}
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn read_from_primary(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn write_to_primary(&self, _item: ClipboardItem) {}
    #[cfg(target_os = "macos")]
    fn read_from_find_pasteboard(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(target_os = "macos")]
    fn write_to_find_pasteboard(&self, _item: ClipboardItem) {}
    fn write_credentials(&self, _url: &str, _username: &str, _password: &[u8]) -> Task<Result<()>> {
        Task::ready(Ok(()))
    }
    fn read_credentials(&self, _url: &str) -> Task<Result<Option<(String, Vec<u8>)>>> {
        Task::ready(Ok(None))
    }
    fn delete_credentials(&self, _url: &str) -> Task<Result<()>> {
        Task::ready(Ok(()))
    }
    fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout> {
        unimplemented!("not exercised by text_system override test")
    }
    fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper> {
        unimplemented!("not exercised by text_system override test")
    }
    fn on_keyboard_layout_change(&self, _callback: Box<dyn FnMut()>) {}
}

#[test]
fn desktop_platform_uses_builtin_text_system_by_default_and_supports_custom_override() {
    let builtin_text_system: Arc<dyn PlatformTextSystem> =
        Arc::new(RecordingTextSystem::with_installed(&["GpuiBuiltinFont"]));
    let builtin: Rc<dyn Platform> = Rc::new(StubPlatform {
        text_system: builtin_text_system,
    });

    let default_platform = desktop_platform_with_text_system(Rc::clone(&builtin), None);
    assert_eq!(
        default_platform.text_system().all_font_names(),
        vec!["GpuiBuiltinFont".to_owned()]
    );

    let custom_inner = Arc::new(RecordingTextSystem::with_installed(&[
        "FoundationCustomTestFont",
    ]));
    let custom: Arc<dyn PlatformTextSystem> = Arc::new(FoundationTextSystem::new(custom_inner));
    let custom_platform = desktop_platform_with_text_system(builtin, Some(custom));
    assert_eq!(
        custom_platform.text_system().all_font_names(),
        vec!["FoundationCustomTestFont".to_owned()]
    );
}
