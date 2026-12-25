//! Optional pluggable [`gpui::PlatformTextSystem`] for desktop windows.
//!
//! Callers opt in by passing `Some(text_system)` to [`desktop_application`] or
//! [`desktop_platform_with_text_system`]. Passing `None` leaves `gpui`'s built-in
//! text system in place with no wrapper overhead.
//!
//! # Windows `DirectWrite` and `RichEdit` Safeguards
//!
//! When running on Windows:
//! - Monospace stacks resolve to Latin-safe static monospace families (`Cascadia Mono`,
//!   `Consolas`, `Courier New`) via [`foundation_ui_wire::font_stack`] so Chinese,
//!   Japanese, and Korean (CJK) fallback faces do not distort fixed-width Latin metrics.
//! - Native single-line and multi-line edit controls that host `DirectWrite`/`RichEdit`
//!   must disable dual-font substitution (`IMF_DUALFONT`), preserve `ANSI_CHARSET` for
//!   Latin monospace runs, and pin explicit `dyLineSpacing` so fallback glyphs do not
//!   grow line height unexpectedly.
//! - Background threads that invoke `DirectWrite` must initialize Component Object Model
//!   (COM) with `COINIT_MULTITHREADED` before calling `font_id` or `layout_line`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, RwLock};

use foundation_ui::font::{
    for_each_italic_run, for_each_platform_candidate, keep_font_once, FontLoader, FontMetadata,
    FontPlatform, WoffLimits,
};
use futures_channel::oneshot;
use gpui::{
    Action, ActivationPolicy, ActivityGuard, AnyWindowHandle, Application, BackgroundExecutor,
    Bounds, ClipboardItem, ClipboardReadError, CursorStyle, DevicePixels, Font, FontId,
    FontMetrics, FontRun, FontStyle, ForegroundExecutor, GlyphId, GraphicalEnvironment, Hsla,
    Keymap, LineLayout, Menu, MenuItem, MissingGlyphSink, OwnedMenu, PathPromptOptions, Pixels,
    Platform, PlatformDisplay, PlatformGestures, PlatformInfo, PlatformKeyboardLayout,
    PlatformKeyboardMapper, PlatformTextSystem, PlatformWindow, PowerMode, RenderGlyphParams,
    Result, SharedString, Size, SystemNotification, SystemNotificationResponse, Task,
    TextRenderingMode, ThermalState, WindowAppearance, WindowButtonLayout, WindowParams,
    WindowingRequest,
};

/// Configuration for [`FoundationTextSystem`].
#[derive(Debug, Clone)]
pub struct FoundationTextSystemConfig {
    /// Target platform for generic CSS font-family expansion.
    pub platform: FontPlatform,
    /// Pre-allocation limits for WOFF and WOFF2 runtime font decompression.
    pub woff_limits: WoffLimits,
    /// Keep color emoji clusters upright inside italic runs.
    pub keep_emoji_upright_in_italic: bool,
    /// Prefer Latin-safe static monospace candidates for generic `monospace` stacks.
    pub prefer_latin_monospace_metrics: bool,
}

impl Default for FoundationTextSystemConfig {
    fn default() -> Self {
        Self {
            platform: FontPlatform::current(),
            woff_limits: WoffLimits::new(),
            keep_emoji_upright_in_italic: true,
            prefer_latin_monospace_metrics: true,
        }
    }
}

impl FoundationTextSystemConfig {
    /// Create a configuration for the current host platform with default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the target platform used for CSS generic family expansion.
    #[must_use]
    pub const fn with_platform(mut self, platform: FontPlatform) -> Self {
        self.platform = platform;
        self
    }

    /// Override the WOFF/WOFF2 decompression bounds.
    #[must_use]
    pub const fn with_woff_limits(mut self, limits: WoffLimits) -> Self {
        self.woff_limits = limits;
        self
    }

    /// Configure whether color emoji clusters stay upright inside italic runs.
    #[must_use]
    pub const fn with_keep_emoji_upright_in_italic(mut self, enabled: bool) -> Self {
        self.keep_emoji_upright_in_italic = enabled;
        self
    }

    /// Configure whether generic `monospace` prefers Latin-safe static monospace faces.
    #[must_use]
    pub const fn with_prefer_latin_monospace_metrics(mut self, enabled: bool) -> Self {
        self.prefer_latin_monospace_metrics = enabled;
        self
    }
}

#[derive(Default)]
struct TextSystemState {
    registered_bytes: Vec<Vec<u8>>,
    registered_metadata: Vec<FontMetadata>,
    font_descriptors: HashMap<FontId, Font>,
}

/// Optional [`gpui::PlatformTextSystem`] decorator that adds CSS font-stack resolution,
/// `skrifa` metadata indexing, `wuff` WOFF/WOFF2 decompression, and upright emoji runs.
pub struct FoundationTextSystem {
    inner: Arc<dyn PlatformTextSystem>,
    config: FoundationTextSystemConfig,
    loader: FontLoader,
    state: RwLock<TextSystemState>,
}

impl FoundationTextSystem {
    /// Wrap an existing GPUI text system with default [`FoundationTextSystemConfig`].
    #[must_use]
    pub fn new(inner: Arc<dyn PlatformTextSystem>) -> Self {
        Self::with_config(inner, FoundationTextSystemConfig::default())
    }

    /// Wrap an existing GPUI text system with explicit configuration.
    #[must_use]
    pub fn with_config(
        inner: Arc<dyn PlatformTextSystem>,
        config: FoundationTextSystemConfig,
    ) -> Self {
        let loader = FontLoader::new().with_limits(config.woff_limits);
        Self {
            inner,
            config,
            loader,
            state: RwLock::new(TextSystemState::default()),
        }
    }

    /// Return the active configuration.
    #[must_use]
    pub const fn config(&self) -> &FoundationTextSystemConfig {
        &self.config
    }

    /// Return metadata for all runtime-registered fonts in registration order.
    #[must_use]
    pub fn registered_fonts(&self) -> Vec<FontMetadata> {
        let guard = self
            .state
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.registered_metadata.clone()
    }

    /// Resolve a CSS `font-family` stack string against installed and registered font names.
    #[must_use]
    pub fn resolve_family_stack(&self, stack: &str) -> Option<String> {
        let installed = self.all_font_names();
        let mut selected = None;
        for_each_platform_candidate(stack, self.config.platform, |candidate| {
            if selected.is_some() {
                return;
            }
            if installed
                .iter()
                .any(|available| available.eq_ignore_ascii_case(candidate))
            {
                selected = Some(candidate.to_owned());
            }
        });
        selected
    }

    fn resolve_descriptor(&self, descriptor: &Font) -> Font {
        let family_str = descriptor.family.as_ref();
        if family_str.is_empty() {
            return descriptor.clone();
        }

        if let Some(resolved) = self.resolve_family_stack(family_str) {
            let mut next = descriptor.clone();
            next.family = SharedString::from(resolved);
            return next;
        }

        // Fall back to the first expanded platform candidate when the font list is empty
        // (for example on headless test systems or when a generic keyword is passed directly).
        let mut fallback = None;
        for_each_platform_candidate(family_str, self.config.platform, |candidate| {
            if fallback.is_none() {
                fallback = Some(candidate.to_owned());
            }
        });
        if let Some(candidate) = fallback {
            let mut next = descriptor.clone();
            next.family = SharedString::from(candidate);
            return next;
        }

        descriptor.clone()
    }

    fn split_runs_for_emoji(&self, text: &str, runs: &[FontRun]) -> Option<Vec<FontRun>> {
        if !self.config.keep_emoji_upright_in_italic || text.is_ascii() {
            return None;
        }

        let descriptors = self
            .state
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let mut changed = false;
        let mut output = Vec::with_capacity(runs.len());
        let mut offset = 0usize;

        for run in runs {
            let end = offset.saturating_add(run.len).min(text.len());
            let slice = text.get(offset..end).unwrap_or("");
            offset = end;

            let Some(descriptor) = descriptors.font_descriptors.get(&run.font_id) else {
                output.push(*run);
                continue;
            };
            if !matches!(descriptor.style, FontStyle::Italic | FontStyle::Oblique)
                || slice.is_ascii()
            {
                output.push(*run);
                continue;
            }

            let mut upright_descriptor = descriptor.clone();
            upright_descriptor.style = FontStyle::Normal;
            let upright_id = self.inner.font_id(&upright_descriptor).ok();

            let Some(upright_id) = upright_id else {
                output.push(*run);
                continue;
            };

            let mut sub_runs = Vec::new();
            for_each_italic_run(slice, true, |part| {
                let font_id = if part.italic { run.font_id } else { upright_id };
                if !part.italic {
                    changed = true;
                }
                sub_runs.push(FontRun {
                    len: part.text.len(),
                    font_id,
                });
            });
            output.extend(sub_runs);
        }

        if changed {
            Some(output)
        } else {
            None
        }
    }
}

impl PlatformTextSystem for FoundationTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        let mut unwrapped_batch: Vec<Cow<'static, [u8]>> = Vec::with_capacity(fonts.len());
        let mut new_metadata: Vec<FontMetadata> = Vec::new();

        {
            let mut guard = self
                .state
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            for font_bytes in fonts {
                let decoded = self
                    .loader
                    .unwrap_font_data(font_bytes.as_ref())
                    .map_err(|err| gpui::private::anyhow::anyhow!("{err}"))?;
                let raw_owned: Vec<u8> = match decoded {
                    Cow::Borrowed(slice) => slice.to_vec(),
                    Cow::Owned(bytes) => bytes,
                };
                if !keep_font_once(&mut guard.registered_bytes, &raw_owned) {
                    continue;
                }
                if let Ok(metadata) = foundation_ui::font::inspect_font_metadata(&raw_owned) {
                    new_metadata.push(metadata);
                }
                unwrapped_batch.push(Cow::Owned(raw_owned));
            }
            guard.registered_metadata.extend(new_metadata);
        }

        if unwrapped_batch.is_empty() {
            return Ok(());
        }
        self.inner.add_fonts(unwrapped_batch)
    }

    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn MissingGlyphSink>>) {
        self.inner.set_missing_glyph_sink(sink);
    }

    fn all_font_names(&self) -> Vec<String> {
        let mut names = self.inner.all_font_names();
        let guard = self
            .state
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for metadata in &guard.registered_metadata {
            if !names
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&metadata.family))
            {
                names.push(metadata.family.clone());
            }
        }
        names
    }

    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        let resolved = self.resolve_descriptor(descriptor);
        let id = self
            .inner
            .font_id(&resolved)
            .or_else(|_| self.inner.font_id(descriptor))?;
        let mut guard = self
            .state
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.font_descriptors.insert(id, resolved);
        Ok(id)
    }

    fn prewarm_fonts(&self, font_ids: &[FontId]) {
        self.inner.prewarm_fonts(font_ids);
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.inner.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        self.inner.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        self.inner.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.inner.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.inner.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.inner.rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        if let Some(split) = self.split_runs_for_emoji(text, runs) {
            return self.inner.layout_line(text, font_size, &split);
        }
        self.inner.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(
        &self,
        font_id: FontId,
        font_size: Pixels,
    ) -> TextRenderingMode {
        self.inner.recommended_rendering_mode(font_id, font_size)
    }

    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.inner.glyph_dilation_for_color(color)
    }
}

/// Delegating [`gpui::Platform`] wrapper that substitutes a custom [`PlatformTextSystem`].
pub struct TextSystemPlatform {
    inner: Rc<dyn Platform>,
    text_system: Arc<dyn PlatformTextSystem>,
}

impl TextSystemPlatform {
    /// Wrap `inner` so [`Platform::text_system`] returns `text_system`.
    #[must_use]
    pub fn new(inner: Rc<dyn Platform>, text_system: Arc<dyn PlatformTextSystem>) -> Self {
        Self { inner, text_system }
    }
}

impl Platform for TextSystemPlatform {
    fn platform_info(&self) -> PlatformInfo {
        self.inner.platform_info()
    }

    fn background_executor(&self) -> BackgroundExecutor {
        self.inner.background_executor()
    }

    fn foreground_executor(&self) -> ForegroundExecutor {
        self.inner.foreground_executor()
    }

    fn text_system(&self) -> Arc<dyn PlatformTextSystem> {
        Arc::clone(&self.text_system)
    }

    fn run(&self, on_finish_launching: Box<dyn 'static + FnOnce()>) {
        self.inner.run(on_finish_launching);
    }

    fn quit(&self) {
        self.inner.quit();
    }

    fn set_initial_windowing(&self, request: WindowingRequest) {
        self.inner.set_initial_windowing(request);
    }

    fn request_windowing(&self, request: WindowingRequest) -> Task<Result<()>> {
        self.inner.request_windowing(request)
    }

    fn restart(&self, binary_path: Option<PathBuf>, arguments: Vec<OsString>) {
        self.inner.restart(binary_path, arguments);
    }

    fn activate(&self, ignoring_other_apps: bool) {
        self.inner.activate(ignoring_other_apps);
    }

    fn set_activation_policy(&self, policy: ActivationPolicy) {
        self.inner.set_activation_policy(policy);
    }

    fn hide(&self) {
        self.inner.hide();
    }

    fn hide_other_apps(&self) {
        self.inner.hide_other_apps();
    }

    fn unhide_other_apps(&self) {
        self.inner.unhide_other_apps();
    }

    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        self.inner.displays()
    }

    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        self.inner.primary_display()
    }

    fn on_displays_changed(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_displays_changed(callback);
    }

    fn active_window(&self) -> Option<AnyWindowHandle> {
        self.inner.active_window()
    }

    fn window_stack(&self) -> Option<Vec<AnyWindowHandle>> {
        self.inner.window_stack()
    }

    fn open_window(
        &self,
        handle: AnyWindowHandle,
        options: WindowParams,
    ) -> Result<Box<dyn PlatformWindow>> {
        self.inner.open_window(handle, options)
    }

    fn window_appearance(&self) -> WindowAppearance {
        self.inner.window_appearance()
    }

    fn set_window_appearance(&self, appearance: Option<WindowAppearance>) {
        self.inner.set_window_appearance(appearance);
    }

    fn button_layout(&self) -> Option<WindowButtonLayout> {
        self.inner.button_layout()
    }

    fn text_scale_factor(&self) -> f32 {
        self.inner.text_scale_factor()
    }

    fn on_text_scale_factor_change(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_text_scale_factor_change(callback);
    }

    fn open_url(&self, url: &str) {
        self.inner.open_url(url);
    }

    fn on_open_urls(&self, callback: Box<dyn FnMut(Vec<String>)>) {
        self.inner.on_open_urls(callback);
    }

    fn register_url_scheme(&self, url: &str) -> Task<Result<()>> {
        self.inner.register_url_scheme(url)
    }

    fn prompt_for_paths(
        &self,
        options: PathPromptOptions,
    ) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
        self.inner.prompt_for_paths(options)
    }

    fn prompt_for_new_path(
        &self,
        directory: &Path,
        suggested_name: Option<&str>,
    ) -> oneshot::Receiver<Result<Option<PathBuf>>> {
        self.inner.prompt_for_new_path(directory, suggested_name)
    }

    fn can_select_mixed_files_and_dirs(&self) -> bool {
        self.inner.can_select_mixed_files_and_dirs()
    }

    fn reveal_path(&self, path: &Path) {
        self.inner.reveal_path(path);
    }

    fn open_with_system(&self, path: &Path) {
        self.inner.open_with_system(path);
    }

    fn on_quit(&self, callback: Box<dyn FnMut() -> bool>) {
        self.inner.on_quit(callback);
    }

    fn on_reopen(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_reopen(callback);
    }

    fn on_system_sleep(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_system_sleep(callback);
    }

    fn on_system_wake(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_system_wake(callback);
    }

    fn on_app_lifecycle(&self, callback: Box<dyn FnMut(gpui::AppLifecyclePhase)>) {
        self.inner.on_app_lifecycle(callback);
    }

    fn on_memory_warning(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_memory_warning(callback);
    }

    fn gestures(&self) -> Option<Rc<dyn PlatformGestures>> {
        self.inner.gestures()
    }

    fn set_menus(&self, menus: Vec<Menu>, keymap: &Keymap) {
        self.inner.set_menus(menus, keymap);
    }

    fn get_menus(&self) -> Option<Vec<OwnedMenu>> {
        self.inner.get_menus()
    }

    fn set_dock_menu(&self, menu: Vec<MenuItem>, keymap: &Keymap) {
        self.inner.set_dock_menu(menu, keymap);
    }

    fn perform_dock_menu_action(&self, action: usize) {
        self.inner.perform_dock_menu_action(action);
    }

    fn add_recent_document(&self, path: &Path) {
        self.inner.add_recent_document(path);
    }

    fn on_app_menu_action(&self, callback: Box<dyn FnMut(&dyn Action)>) {
        self.inner.on_app_menu_action(callback);
    }

    fn on_will_open_app_menu(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_will_open_app_menu(callback);
    }

    fn on_validate_app_menu_command(&self, callback: Box<dyn FnMut(&dyn Action) -> bool>) {
        self.inner.on_validate_app_menu_command(callback);
    }

    fn debug_state(&self) -> gpui::private::serde_json::Value {
        self.inner.debug_state()
    }

    fn thermal_state(&self) -> ThermalState {
        self.inner.thermal_state()
    }

    fn on_thermal_state_change(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_thermal_state_change(callback);
    }

    fn prevent_idle_sleep(&self, reason: &str) -> Task<Result<ActivityGuard>> {
        self.inner.prevent_idle_sleep(reason)
    }

    fn power_mode(&self) -> PowerMode {
        self.inner.power_mode()
    }

    fn on_power_mode_change(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_power_mode_change(callback);
    }

    fn set_app_identity(&self, identifier: &str, name: &str) {
        self.inner.set_app_identity(identifier, name);
    }

    fn show_system_notification(&self, notification: SystemNotification) {
        self.inner.show_system_notification(notification);
    }

    fn dismiss_system_notification(&self, tag: &str) -> Task<()> {
        self.inner.dismiss_system_notification(tag)
    }

    fn on_system_notification_response(
        &self,
        callback: Box<dyn FnMut(SystemNotificationResponse)>,
    ) {
        self.inner.on_system_notification_response(callback);
    }

    fn compositor_name(&self) -> &'static str {
        self.inner.compositor_name()
    }

    fn graphical_environment(&self) -> Option<GraphicalEnvironment> {
        self.inner.graphical_environment()
    }

    fn app_path(&self) -> Result<PathBuf> {
        self.inner.app_path()
    }

    fn path_for_auxiliary_executable(&self, name: &str) -> Result<PathBuf> {
        self.inner.path_for_auxiliary_executable(name)
    }

    fn set_cursor_style(&self, style: CursorStyle) {
        self.inner.set_cursor_style(style);
    }

    fn hide_cursor_until_mouse_moves(&self) {
        self.inner.hide_cursor_until_mouse_moves();
    }

    fn is_cursor_visible(&self) -> bool {
        self.inner.is_cursor_visible()
    }

    fn should_auto_hide_scrollbars(&self) -> bool {
        self.inner.should_auto_hide_scrollbars()
    }

    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        self.inner.read_from_clipboard()
    }

    fn write_to_clipboard(&self, item: ClipboardItem) {
        self.inner.write_to_clipboard(item);
    }

    fn read_from_clipboard_async(&self) -> Task<Result<Option<ClipboardItem>, ClipboardReadError>> {
        self.inner.read_from_clipboard_async()
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn read_from_primary(&self) -> Option<ClipboardItem> {
        self.inner.read_from_primary()
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn write_to_primary(&self, item: ClipboardItem) {
        self.inner.write_to_primary(item);
    }

    #[cfg(target_os = "macos")]
    fn read_from_find_pasteboard(&self) -> Option<ClipboardItem> {
        self.inner.read_from_find_pasteboard()
    }

    #[cfg(target_os = "macos")]
    fn write_to_find_pasteboard(&self, item: ClipboardItem) {
        self.inner.write_to_find_pasteboard(item);
    }

    fn write_credentials(&self, url: &str, username: &str, password: &[u8]) -> Task<Result<()>> {
        self.inner.write_credentials(url, username, password)
    }

    #[cfg(target_os = "macos")]
    fn write_credentials_if_not_exists(
        &self,
        url: &str,
        username: &str,
        password: &[u8],
    ) -> Task<Result<bool>> {
        self.inner
            .write_credentials_if_not_exists(url, username, password)
    }

    fn read_credentials(&self, url: &str) -> Task<Result<Option<(String, Vec<u8>)>>> {
        self.inner.read_credentials(url)
    }

    fn delete_credentials(&self, url: &str) -> Task<Result<()>> {
        self.inner.delete_credentials(url)
    }

    fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout> {
        self.inner.keyboard_layout()
    }

    fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper> {
        self.inner.keyboard_mapper()
    }

    fn on_keyboard_layout_change(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_keyboard_layout_change(callback);
    }
}

/// Return `inner` unchanged when `text_system` is `None`, or wrap it with [`TextSystemPlatform`].
#[must_use]
pub fn desktop_platform_with_text_system(
    inner: Rc<dyn Platform>,
    text_system: Option<Arc<dyn PlatformTextSystem>>,
) -> Rc<dyn Platform> {
    match text_system {
        None => inner,
        Some(custom) => Rc::new(TextSystemPlatform::new(inner, custom)),
    }
}

/// Build a desktop [`gpui::Application`] using `gpui`'s built-in text system by default.
///
/// Pass `Some(text_system)` to install a custom [`PlatformTextSystem`] such as
/// [`FoundationTextSystem`]. Pass `None` to use `gpui_platform::application()` directly.
#[must_use]
pub fn desktop_application(text_system: Option<Arc<dyn PlatformTextSystem>>) -> Application {
    match text_system {
        None => gpui_platform::application(),
        Some(custom) => {
            let platform =
                desktop_platform_with_text_system(gpui_platform::current_platform(false), Some(custom));
            Application::with_platform(platform)
        }
    }
}
