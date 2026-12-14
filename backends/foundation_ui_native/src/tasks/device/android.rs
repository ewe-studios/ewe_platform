//! Read Android accessibility state and operate device controls.
mod report;
use super::{
    android_audio_enabled, background, cleanup, cleanup_command, sleep, text, wait_for,
    with_android_audio,
};
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv, TaskError, TaskResult};
use quick_xml::{events::Event, Reader};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    future::Future,
    io::Write as _,
    net::TcpListener,
    path::{Path, PathBuf},
    time::Duration,
};

type Bounds = [i32; 4];
type Nodes = BTreeMap<String, Bounds>;

/// A named element in the selected application's accessibility hierarchy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamedElement {
    /// Text reported by the element, including empty text.
    pub text: String,
    /// Whether the named control has keyboard focus in this report.
    pub focused: bool,
    /// Left, top, right and bottom edges in screen pixels.
    pub bounds: [i32; 4],
}

/// Named elements observed together in the selected application's focused window.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamedObservation {
    /// Identifier of the application window on the selected device.
    pub window: String,
    /// Elements indexed by their application names.
    pub elements: BTreeMap<String, NamedElement>,
    /// Visible text from the same report as the named elements.
    pub visible_text: Vec<String>,
}

/// Return the device path for one package accessibility report.
#[must_use]
pub fn report_path(package: &str) -> String {
    format!("/data/local/tmp/{package}.xml")
}

/// A staged Android fixture source tree in a temporary directory.
pub struct StagedFixture {
    root: tempfile::TempDir,
    suffix: String,
}

impl StagedFixture {
    /// Write fixture files below a new temporary directory.
    ///
    /// `files` holds paths relative to the fixture root. The random part of the
    /// directory name supplies the package suffix.
    ///
    /// # Errors
    /// Returns a directory, name, or file write error.
    pub fn stage(prefix: &str, runs: &Path, files: &[(&str, &[u8])]) -> Result<Self, TaskError> {
        fs::create_dir_all(runs).map_err(TaskError::operation)?;
        let root = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(runs)
            .map_err(TaskError::operation)?;
        let name = root
            .path()
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .and_then(|name| name.strip_prefix(prefix))
            .ok_or_else(|| TaskError::operation("Read the temporary fixture identifier"))?;
        let suffix = format!(".test{}", name.to_ascii_lowercase());
        for (relative, bytes) in files {
            let path = root.path().join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(TaskError::operation)?;
            }
            fs::write(path, bytes).map_err(TaskError::operation)?;
        }
        Ok(Self { root, suffix })
    }

    /// Return the fixture root.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.root.path()
    }

    /// Return the package suffix for this fixture.
    #[must_use]
    pub fn suffix(&self) -> &str {
        &self.suffix
    }
}

/// Build the staged Android fixture with Gradle.
///
/// # Errors
/// Returns a Gradle failure or a missing output package.
pub async fn build_apk(
    ctx: &TaskContext,
    root: &Path,
    suffix: &str,
    relative_output: &Path,
) -> Result<PathBuf, TaskError> {
    build_apk_with(
        ctx,
        ProcessCommand::new("gradle"),
        root,
        suffix,
        relative_output,
    )
    .await
}

/// Build the staged application with the supplied Gradle command and library settings.
///
/// # Errors
/// Returns a Gradle failure or a missing output package.
pub async fn build_apk_with(
    ctx: &TaskContext,
    gradle: ProcessCommand,
    root: &Path,
    suffix: &str,
    relative_output: &Path,
) -> Result<PathBuf, TaskError> {
    ctx.exec(
        gradle
            .current_dir(root)
            .arg("--console=plain")
            .arg(format!("-PeweFixtureSuffix={suffix}"))
            .arg("assembleDebug"),
    )
    .await?;
    let apk = root.join(relative_output);
    if !apk.is_file() {
        return Err(TaskError::operation(format!(
            "Gradle did not write the package at {}",
            apk.display()
        )));
    }
    Ok(apk)
}

/// An installed Android application with an optional loopback forwarding rule.
pub struct ApplicationSession {
    ctx: TaskContext,
    adb: ProcessCommand,
    package: String,
    report: String,
    timeout: Duration,
    interval: Duration,
    installed: InstalledPackage,
    reverse: Option<ReverseForward>,
}

impl ApplicationSession {
    /// Install the package and open an optional loopback forwarding rule.
    ///
    /// # Errors
    /// Returns invalid polling settings, installation, or forwarding errors.
    pub async fn open(
        ctx: &TaskContext,
        adb: ProcessCommand,
        options: &super::Options,
        apk: impl Into<PathBuf>,
        package: impl Into<String>,
        endpoint: Option<&str>,
    ) -> Result<Self, TaskError> {
        let (timeout, interval) = timing(options)?;
        let package = package.into();
        let installed = InstalledPackage::open(ctx, adb.clone(), apk, package.clone()).await?;
        let reverse = match endpoint {
            Some(endpoint) => match ReverseForward::open(ctx, adb.clone(), endpoint).await {
                Ok(reverse) => Some(reverse),
                Err(error) => {
                    return match installed.close().await {
                        Ok(()) => Err(error),
                        Err(cleanup) => Err(TaskError::Cleanup {
                            source: Box::new(error),
                            cleanup: Box::new(cleanup),
                        }),
                    };
                }
            },
            None => None,
        };
        Ok(Self {
            ctx: ctx.clone(),
            adb,
            report: report_path(&package),
            package,
            timeout,
            interval,
            installed,
            reverse,
        })
    }

    /// Return the installed package name.
    #[must_use]
    pub fn package(&self) -> &str {
        &self.package
    }

    /// Return the device path for the accessibility report.
    #[must_use]
    pub fn report(&self) -> &str {
        &self.report
    }

    /// Return the screen observer for this application.
    #[must_use]
    pub fn screen(&self) -> Screen<'_> {
        Screen {
            ctx: &self.ctx,
            adb: self.adb.clone(),
            package: &self.package,
            timeout: self.timeout,
            interval: self.interval,
        }
    }

    /// Launch the standard application entry point, then keep the session.
    ///
    /// The session closes if the launch fails.
    ///
    /// # Errors
    /// Returns the launch or cleanup error.
    pub async fn launch_launcher(self, extras: &[(&str, &str)]) -> Result<Self, TaskError> {
        let result = self.screen().launch_launcher(extras).await;
        match result {
            Ok(()) => Ok(self),
            Err(error) => Err(self.fail(error).await),
        }
    }

    /// Launch one activity, then keep the session.
    ///
    /// The session closes if the launch fails.
    ///
    /// # Errors
    /// Returns the launch or cleanup error.
    pub async fn launch_component(
        self,
        component: &str,
        extras: &[(&str, &str)],
    ) -> Result<Self, TaskError> {
        let result = self.screen().launch_component(component, extras).await;
        match result {
            Ok(()) => Ok(self),
            Err(error) => Err(self.fail(error).await),
        }
    }

    /// Wait for named elements in one accessibility report.
    ///
    /// # Errors
    /// Returns device command, report, timeout, or cleanup errors.
    pub async fn observe_named(
        &self,
        names: &[&str],
        changed: Option<(&str, &str)>,
    ) -> Result<NamedObservation, TaskError> {
        self.screen()
            .observe_named(&self.report, names, changed)
            .await
    }

    /// Tap the center of a named element in the active window.
    ///
    /// # Errors
    /// Returns observation or input errors.
    pub async fn tap_named(&self, name: &str) -> TaskResult {
        self.screen().tap_named(&self.report, name).await
    }

    /// Observe named elements and their screenshot until a measurement is available.
    ///
    /// # Errors
    /// Returns an observation, capture, measurement, timer, or timeout error.
    pub async fn wait_for_capture<T>(
        &self,
        names: &[&str],
        timeout: Duration,
        mut measure: impl FnMut(&NamedObservation, &[u8]) -> Result<Option<T>, TaskError>,
    ) -> Result<(T, Vec<u8>), TaskError> {
        let clock = self.ctx.context().clock();
        let start = clock.elapsed();
        let remaining = || timeout.saturating_sub(clock.elapsed().saturating_sub(start));
        let expired = || TaskError::operation(format!("Timed out measuring {names:?}"));
        loop {
            let mut screen = self.screen();
            screen.timeout = screen.timeout.min(remaining());
            if screen.timeout.is_zero() {
                return Err(expired());
            }
            let observation = screen.observe_named(&self.report, names, None).await?;
            let deadline = async {
                sleep(&self.ctx, remaining()).await?;
                Err(expired())
            };
            let image = futures_lite::future::race(screen.screenshot(), deadline).await?;
            if let Some(result) = measure(&observation, &image)? {
                return Ok((result, image));
            }
            sleep(&self.ctx, self.interval.min(remaining())).await?;
        }
    }

    /// Save a selected-device screenshot as a Portable Network Graphics file.
    ///
    /// # Errors
    /// Returns capture, directory, or file errors.
    pub async fn screenshot_to(&self, path: impl Into<PathBuf>) -> Result<(), TaskError> {
        self.screen().screenshot_to(path).await
    }

    /// Finish work against the open session, then always close it.
    ///
    /// The caller computes the work result while the session is open.
    ///
    /// # Errors
    /// Returns the work error and any cleanup error.
    pub async fn complete<T>(self, result: Result<T, TaskError>) -> Result<T, TaskError> {
        combine(result, self.close().await)
    }

    /// Remove the package and the forwarding rule.
    ///
    /// # Errors
    /// Returns the device cleanup error.
    pub async fn close(self) -> TaskResult {
        match self.reverse {
            Some(reverse) => cleanup(reverse.close().await, self.installed.close().await),
            None => self.installed.close().await,
        }
    }

    async fn fail(self, error: TaskError) -> TaskError {
        match self.close().await {
            Ok(()) => error,
            Err(cleanup) => TaskError::Cleanup {
                source: Box::new(error),
                cleanup: Box::new(cleanup),
            },
        }
    }
}

fn combine<T>(result: Result<T, TaskError>, cleanup: TaskResult) -> Result<T, TaskError> {
    match (result, cleanup) {
        (Err(error), Err(cleanup)) => Err(TaskError::Cleanup {
            source: Box::new(error),
            cleanup: Box::new(cleanup),
        }),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(())) => Ok(value),
    }
}

fn timing(options: &super::Options) -> Result<(Duration, Duration), TaskError> {
    let setting = |key, default| {
        options
            .get(key)
            .map(|value| {
                value
                    .to_str()
                    .ok_or_else(|| TaskError::operation("Invalid device setting"))?
                    .parse::<u64>()
                    .map_err(TaskError::operation)
            })
            .transpose()
            .map(|value| value.unwrap_or(default))
    };
    Ok((
        Duration::from_secs(setting("EWE_ANDROID_VIEW_TIMEOUT", 60)?),
        Duration::from_millis(setting("EWE_ANDROID_VIEW_POLL_MS", 500)?),
    ))
}

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
use crate::android_device_host::{DeviceSession, ShellOutput};

#[doc(hidden)]
pub struct Screen<'a, Device = ProcessCommand> {
    pub ctx: &'a TaskContext,
    pub adb: Device,
    pub package: &'a str,
    pub timeout: Duration,
    pub interval: Duration,
}
fn bounds(s: &str) -> Result<Bounds, TaskError> {
    let values = s
        .split(|c: char| c != '-' && !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(TaskError::operation)?;
    values
        .try_into()
        .map_err(|_| TaskError::operation("Invalid accessibility bounds"))
}
#[derive(Default)]
struct ScreenReport {
    labels: Nodes,
    focused_editor: Option<String>,
    visible_text: Vec<String>,
    elements: BTreeMap<String, NamedElement>,
}

fn nodes(xml: &[u8], package: &str) -> Result<ScreenReport, TaskError> {
    let mut reader = Reader::from_reader(xml);
    let mut report = ScreenReport::default();
    loop {
        match reader.read_event().map_err(TaskError::operation)? {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "node" => {
                let mut attrs = BTreeMap::new();
                for attr in e.attributes() {
                    let attr = attr.map_err(TaskError::operation)?;
                    attrs.insert(
                        attr.key.as_ref().to_owned(),
                        attr.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                            .map_err(TaskError::operation)?
                            .into_owned(),
                    );
                }
                let attr = |key: &str| attrs.get(key).map_or("", String::as_str);
                if attr("package") == package {
                    let rect = bounds(attr("bounds"))?;
                    if attr("class") == "android.widget.EditText" {
                        report.labels.entry("<editor>".into()).or_insert(rect);
                        if attr("focused") == "true" {
                            report
                                .labels
                                .entry("<focused-editor>".into())
                                .or_insert(rect);
                            report.focused_editor = Some(attr("text").to_owned());
                        }
                    }
                    let text = attr("text");
                    if attr("class") == "android.widget.TextView"
                        && !text.is_empty()
                        && rect[0] < rect[2]
                        && rect[1] < rect[3]
                    {
                        report.visible_text.push(text.into());
                    }
                    let resource_id = attr("resource-id");
                    if !resource_id.is_empty() && rect[0] < rect[2] && rect[1] < rect[3] {
                        // Android also reports platform identifiers as package:id/name.
                        let name = resource_id
                            .rsplit_once('/')
                            .map_or(resource_id, |(_, name)| name);
                        report
                            .elements
                            .entry(name.into())
                            .or_insert_with(|| NamedElement {
                                text: text.into(),
                                focused: attr("focused") == "true",
                                bounds: rect,
                            });
                    }
                    for label in [text, attr("content-desc")] {
                        if !label.is_empty() {
                            report.labels.entry(label.into()).or_insert(rect);
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(report)
}
impl<'a> Screen<'a> {
    /// Read the device polling settings for the selected application.
    ///
    /// # Errors
    /// Returns an error for an invalid deadline or interval.
    pub fn configured(
        ctx: &'a TaskContext,
        adb: ProcessCommand,
        package: &'a str,
        options: &super::Options,
    ) -> Result<Self, TaskError> {
        Self::with_device(ctx, adb, package, options)
    }
}

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
impl<'a> Screen<'a, &'a DeviceSession> {
    /// Use an already selected Android device to read and operate the screen.
    ///
    /// # Errors
    /// Returns an error for an invalid deadline or interval.
    pub fn from_session(
        ctx: &'a TaskContext,
        session: &'a DeviceSession,
        package: &'a str,
        options: &super::Options,
    ) -> Result<Self, TaskError> {
        Self::with_device(ctx, session, package, options)
    }
}

#[doc(hidden)]
pub trait ScreenDevice: Sync {
    fn run(
        &self,
        ctx: &TaskContext,
        args: &[&str],
    ) -> impl Future<Output = Result<Vec<u8>, TaskError>> + Send;
    fn text(
        &self,
        ctx: &TaskContext,
        args: &[&str],
    ) -> impl Future<Output = Result<String, TaskError>> + Send {
        async move {
            let bytes = self.run(ctx, args).await?;
            Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
        }
    }
    fn screenshot(
        &self,
        ctx: &TaskContext,
    ) -> impl Future<Output = Result<Vec<u8>, TaskError>> + Send {
        self.run(ctx, &["screencap", "-p"])
    }
    fn search(
        &self,
        ctx: &TaskContext,
        args: &[&str],
        pattern: &str,
    ) -> impl Future<Output = Result<Option<String>, TaskError>> + Send;
    fn restore(&self, ctx: &TaskContext, args: &[&str]) -> impl Future<Output = TaskResult> + Send;
}

impl ScreenDevice for ProcessCommand {
    async fn run(&self, ctx: &TaskContext, args: &[&str]) -> Result<Vec<u8>, TaskError> {
        super::super::output::device_query(
            ctx,
            self.clone().arg("shell").args(args.iter().copied()),
        )
        .await
    }

    async fn text(&self, ctx: &TaskContext, args: &[&str]) -> Result<String, TaskError> {
        text(ctx, self.clone().arg("shell").args(args.iter().copied())).await
    }

    async fn screenshot(&self, ctx: &TaskContext) -> Result<Vec<u8>, TaskError> {
        super::super::output::device_query(ctx, self.clone().args(["exec-out", "screencap", "-p"]))
            .await
    }

    async fn search(
        &self,
        ctx: &TaskContext,
        args: &[&str],
        pattern: &str,
    ) -> Result<Option<String>, TaskError> {
        report::find(
            ctx,
            self.clone().arg("shell").args(args.iter().copied()),
            pattern,
        )
        .await
    }

    async fn restore(&self, ctx: &TaskContext, args: &[&str]) -> TaskResult {
        cleanup_command(ctx, self.clone().arg("shell").args(args.iter().copied())).await
    }
}

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
impl ScreenDevice for &DeviceSession {
    async fn run(&self, ctx: &TaskContext, args: &[&str]) -> Result<Vec<u8>, TaskError> {
        let cap = ctx
            .require::<super::super::NativeBuildEnv>()?
            .device_query_bytes;
        let command = shell_command(args);
        let mut shell = self.shell(command).await.map_err(TaskError::operation)?;
        let mut bytes = Vec::new();
        while let Some(event) = shell.next().await.map_err(TaskError::operation)? {
            match event {
                ShellOutput::Stdout(chunk) => {
                    if bytes.len().saturating_add(chunk.len()) > cap {
                        shell.close().await.map_err(TaskError::operation)?;
                        return Err(TaskError::operation(
                            "The Android report exceeds its configured limit",
                        ));
                    }
                    bytes.extend(chunk);
                }
                ShellOutput::Stderr(chunk) => {
                    tracing::debug!(report = %String::from_utf8_lossy(&chunk), "Android report diagnostic");
                }
                ShellOutput::Exit(0) => return Ok(bytes),
                ShellOutput::Exit(code) => {
                    return Err(TaskError::Exit {
                        program: "Android shell".into(),
                        code: i32::from(code),
                    });
                }
            }
        }
        Err(TaskError::operation(
            "The shell did not return an exit status",
        ))
    }

    async fn search(
        &self,
        ctx: &TaskContext,
        args: &[&str],
        pattern: &str,
    ) -> Result<Option<String>, TaskError> {
        let shell = self
            .shell(shell_command(args))
            .await
            .map_err(TaskError::operation)?;
        report::find_in_shell(ctx, shell, pattern).await
    }

    async fn restore(&self, ctx: &TaskContext, args: &[&str]) -> TaskResult {
        self.run(ctx, args).await.map(drop)
    }
}

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
fn shell_command(args: &[&str]) -> String {
    args.iter()
        .map(|arg| format!("'{}'", arg.replace('\'', "'\"'\"'")))
        .collect::<Vec<_>>()
        .join(" ")
}

impl<'a, Device: ScreenDevice> Screen<'a, Device> {
    fn with_device(
        ctx: &'a TaskContext,
        adb: Device,
        package: &'a str,
        options: &super::Options,
    ) -> Result<Self, TaskError> {
        let (timeout, interval) = timing(options)?;
        Ok(Self {
            ctx,
            adb,
            package,
            timeout,
            interval,
        })
    }

    /// Read the output of a device shell command.
    ///
    /// # Errors
    /// Returns device command or output errors.
    pub async fn shell(&self, args: &[&str]) -> Result<String, TaskError> {
        self.adb.text(self.ctx, args).await
    }
    /// Search a device report for a regular expression.
    /// # Errors
    /// Returns device command or output errors.
    pub async fn find(&self, args: &[&str], pattern: &str) -> Result<Option<String>, TaskError> {
        self.adb.search(self.ctx, args, pattern).await
    }
    /// Run a device shell command during cleanup.
    /// # Errors
    /// Returns device command or output errors.
    pub async fn restore(&self, args: &[&str]) -> TaskResult {
        self.adb.restore(self.ctx, args).await
    }
    /// Wait for the given labels to appear or disappear.
    ///
    /// # Errors
    /// Returns device command or output errors.
    pub async fn wait(&self, present: &[&str], absent: &[&str]) -> Result<Nodes, TaskError> {
        self.wait_for_state(present, absent, None).await
    }
    /// Wait for the labels and the optional focused editor value.
    ///
    /// # Errors
    /// Returns device command or output errors.
    pub async fn wait_for_state(
        &self,
        present: &[&str],
        absent: &[&str],
        editor: Option<&str>,
    ) -> Result<Nodes, TaskError> {
        let editor_requirement = editor.map_or_else(String::new, |title| {
            format!(" and focused editor value {title:?}")
        });
        let description = format!(
            "{present:?} without {absent:?}{editor_requirement} in {}",
            self.package
        );
        self.observe("/sdcard/ewe-screen.xml", &description, |report| {
            let matches = present.iter().all(|name| report.labels.contains_key(*name))
                && absent.iter().all(|name| !report.labels.contains_key(*name))
                && editor.is_none_or(|title| report.focused_editor.as_deref() == Some(title));
            matches.then_some(report.labels)
        })
        .await
    }

    /// Read visible text labels from the selected application.
    ///
    /// The device writes its accessibility report to `report_path`.
    ///
    /// # Errors
    /// Returns device command, report or timeout errors.
    pub async fn visible_text(&self, report_path: &str) -> Result<Vec<String>, TaskError> {
        let description = format!("visible text in {}", self.package);
        self.observe(report_path, &description, |report| {
            (!report.visible_text.is_empty()).then_some(report.visible_text)
        })
        .await
    }

    /// Wait for named elements in one accessibility report.
    ///
    /// Use `changed` to wait until the named element has different text from a prior observation.
    /// The device report path must belong to this observation. The method removes the report.
    ///
    /// # Errors
    /// Returns command, report, timeout or cleanup errors.
    pub async fn observe_named(
        &self,
        report_path: &str,
        names: &[&str],
        changed: Option<(&str, &str)>,
    ) -> Result<NamedObservation, TaskError> {
        let description = format!("named elements {names:?} in {}", self.package);
        let (elements, visible_text) = self
            .observe(report_path, &description, |mut report| {
                if changed.is_some_and(|(name, prior)| {
                    report
                        .elements
                        .get(name)
                        .is_none_or(|element| element.text == prior)
                }) {
                    return None;
                }
                let elements = names
                    .iter()
                    .map(|&name| {
                        report
                            .elements
                            .remove(name)
                            .map(|element| (name.to_owned(), element))
                    })
                    .collect::<Option<BTreeMap<_, _>>>()?;
                Some((elements, report.visible_text))
            })
            .await?;
        let pattern = format!(
            r"mCurrentFocus=Window\{{([[:xdigit:]]+) u\d+ {}/",
            regex::escape(self.package)
        );
        let window = self
            .find(&["dumpsys", "window", "displays"], &pattern)
            .await?
            .ok_or_else(|| {
                TaskError::operation("The selected Android application is not focused")
            })?;
        Ok(NamedObservation {
            window,
            elements,
            visible_text,
        })
    }

    /// Resolve and launch the selected package's standard application entry point.
    ///
    /// String extras pass values to the activity. The returned component must belong to the package.
    ///
    /// # Errors
    /// Returns device command, resolution or launch errors.
    pub async fn launch_launcher(&self, extras: &[(&str, &str)]) -> Result<(), TaskError> {
        let component = self
            .shell(&[
                "cmd",
                "package",
                "resolve-activity",
                "--brief",
                "-a",
                "android.intent.action.MAIN",
                "-c",
                "android.intent.category.LAUNCHER",
                "-p",
                self.package,
            ])
            .await?
            .lines()
            .last()
            .unwrap_or_default()
            .to_owned();
        if !component.starts_with(&format!("{}/", self.package)) {
            return Err(TaskError::operation(format!(
                "The launcher resolved outside package {}: {component:?}",
                self.package
            )));
        }
        self.launch_activity(&component, extras, true).await
    }

    /// Launch an activity in the selected package with string intent extras.
    ///
    /// # Errors
    /// Returns device command, package validation or launch errors.
    pub async fn launch_component(
        &self,
        component: &str,
        extras: &[(&str, &str)],
    ) -> Result<(), TaskError> {
        self.launch_activity(component, extras, false).await
    }

    async fn launch_activity(
        &self,
        component: &str,
        extras: &[(&str, &str)],
        launcher: bool,
    ) -> Result<(), TaskError> {
        if !component.starts_with(&format!("{}/", self.package)) {
            return Err(TaskError::operation(format!(
                "Activity {component:?} does not belong to package {}",
                self.package
            )));
        }
        let mut args = vec!["am", "start", "-W", "-n", component];
        if launcher {
            args.extend([
                "-a",
                "android.intent.action.MAIN",
                "-c",
                "android.intent.category.LAUNCHER",
            ]);
        }
        for (name, value) in extras {
            args.extend(["--es", name, value]);
        }
        let output = self.shell(&args).await?;
        if output.lines().any(|line| line.starts_with("Error:")) {
            return Err(TaskError::operation(format!(
                "Android did not launch {component}: {output}"
            )));
        }
        Ok(())
    }

    /// Capture the selected device's display as Portable Network Graphics (PNG) bytes.
    ///
    /// # Errors
    /// Returns capture, output size or invalid image errors.
    pub async fn screenshot(&self) -> Result<Vec<u8>, TaskError> {
        let image = self.adb.screenshot(self.ctx).await?;
        if !image.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(TaskError::operation("The Android capture is not PNG"));
        }
        Ok(image)
    }

    /// Save a selected-device screenshot as a Portable Network Graphics (PNG) file.
    ///
    /// # Errors
    /// Returns capture, directory or file errors.
    pub async fn screenshot_to(&self, path: impl Into<PathBuf>) -> Result<(), TaskError> {
        let image = self.screenshot().await?;
        let path = path.into();
        blocking::unblock(move || {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, image)
        })
        .await
        .map_err(TaskError::operation)
    }

    async fn observe<T>(
        &self,
        file: &str,
        description: &str,
        mut inspect: impl FnMut(ScreenReport) -> Option<T>,
    ) -> Result<T, TaskError> {
        let clock = self.ctx.context().clock();
        let start = clock.elapsed();
        let poll = async {
            let mut seen = Vec::new();
            loop {
                match self.shell(&["uiautomator", "dump", file]).await {
                    Ok(report) if report.contains(file) => {
                        let bytes = self.adb.run(self.ctx, &["cat", file]).await?;
                        let report = nodes(&bytes, self.package)?;
                        seen = report.labels.keys().cloned().collect();
                        if let Some(result) = inspect(report) {
                            return Ok(result);
                        }
                    }
                    Ok(_) | Err(TaskError::Exit { .. }) => {}
                    Err(error) => return Err(error),
                }
                if clock.elapsed().saturating_sub(start) >= self.timeout {
                    return Err(TaskError::operation(format!(
                        "Timed out waiting for {description}. Visible labels: {seen:?}"
                    )));
                }
                sleep(self.ctx, self.interval).await?;
            }
        };
        let deadline = async {
            sleep(self.ctx, self.timeout).await?;
            Err(TaskError::operation(format!(
                "Timed out waiting for {description}"
            )))
        };
        let observed = futures_lite::future::race(poll, deadline).await;
        let removed = self.restore(&["rm", "-f", file]).await;
        match (observed, removed) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(source), Err(cleanup)) => Err(TaskError::Cleanup {
                source: Box::new(source),
                cleanup: Box::new(cleanup),
            }),
            (Err(error), _) | (_, Err(error)) => Err(error),
        }
    }
    /// Tap a named control in the selected application's focused window.
    ///
    /// # Errors
    /// Returns observation or input errors.
    pub async fn tap_named(&self, report_path: &str, name: &str) -> TaskResult {
        let observed = self.observe_named(report_path, &[name], None).await?;
        let [left, top, right, bottom] = observed.elements[name].bounds;
        self.shell(&[
            "input",
            "tap",
            &i32::midpoint(left, right).to_string(),
            &i32::midpoint(top, bottom).to_string(),
        ])
        .await?;
        Ok(())
    }

    /// Tap the center of a visible control.
    ///
    /// # Errors
    /// Returns device command or output errors.
    pub async fn tap(&self, label: &str, also: &[&str]) -> TaskResult {
        let mut present = vec![label];
        present.extend_from_slice(also);
        let rect = self.wait(&present, &[]).await?[label];
        self.shell(&[
            "input",
            "tap",
            &i32::midpoint(rect[0], rect[2]).to_string(),
            &i32::midpoint(rect[1], rect[3]).to_string(),
        ])
        .await?;
        Ok(())
    }
}

/// Run a check against a supplied device or a temporary emulator.
///
/// # Errors
/// Returns setup, test, or cleanup errors.
#[doc(hidden)]
pub async fn with_device<F, Fut>(
    ctx: &TaskContext,
    root: &Path,
    sdk: &Path,
    stage: &Path,
    image_kind: &str,
    work: F,
) -> TaskResult
where
    F: FnOnce(ProcessCommand) -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let env = ctx.require::<super::super::NativeBuildEnv>()?;
    let adb = sdk
        .join("platform-tools")
        .join(if cfg!(windows) { "adb.exe" } else { "adb" });
    let device = |serial: &str| {
        ProcessCommand::new(&adb)
            .current_dir(root)
            .args(["-s", serial])
    };
    if let Some(serial) = env.devices.get("EWE_ANDROID_SERIAL") {
        return work(device(&serial.to_string_lossy())).await;
    }
    let (image, image_dir, emulator) = emulator_image(ctx, root, sdk, image_kind).await?;
    let avd = stage.join("avd");
    create_avd(ctx, root, sdk, &avd, &image, &image_dir).await?;
    let port = (5554..5682)
        .step_by(2)
        .find(|port| {
            TcpListener::bind(("127.0.0.1", *port))
                .is_ok_and(|_console| TcpListener::bind(("127.0.0.1", *port + 1)).is_ok())
        })
        .ok_or_else(|| TaskError::operation("No available emulator port pair"))?;
    let device = device(&format!("emulator-{port}"));
    ctx.exec(ProcessCommand::new(&adb).arg("start-server"))
        .await?;
    let audio = android_audio_enabled(&env.devices)?;
    let start = with_android_audio(ProcessCommand::new(emulator), audio)
        .current_dir(root)
        .env("ANDROID_AVD_HOME", avd)
        .env("ANDROID_SDK_ROOT", sdk)
        .args([
            "-avd",
            "ewe-release",
            "-port",
            &port.to_string(),
            "-no-window",
            "-no-snapshot",
            "-no-boot-anim",
            "-partition-size",
            "2048",
            "-gpu",
            "swiftshader_indirect",
        ]);
    let timeout = env
        .devices
        .get("EWE_ANDROID_BOOT_TIMEOUT")
        .map(|value| value.to_string_lossy().parse::<u64>())
        .transpose()
        .map_err(TaskError::operation)?
        .unwrap_or(240);
    background(
        ctx,
        start,
        ctx.require::<TaskEnv>()?.output.clone(),
        async {
            wait_for(
                ctx,
                Duration::from_secs(timeout),
                Duration::from_secs(2),
                "the Android emulator",
                || async {
                    Ok(text(
                        ctx,
                        device
                            .clone()
                            .args(["shell", "getprop", "sys.boot_completed"]),
                    )
                    .await?
                        == "1")
                },
            )
            .await?;
            work(device).await
        },
    )
    .await
}

async fn emulator_image(
    ctx: &TaskContext,
    root: &Path,
    sdk: &Path,
    kind: &str,
) -> Result<(String, String, PathBuf), TaskError> {
    let abi = match std::env::consts::ARCH {
        "aarch64" => "arm64-v8a",
        "x86_64" => "x86_64",
        arch => {
            return Err(TaskError::operation(format!(
                "Unsupported emulator architecture: {arch}"
            )));
        }
    };
    if cfg!(target_os = "linux") {
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/kvm")
            .map_err(TaskError::operation)?;
    }
    let image = format!("system-images;android-36;{kind};{abi}");
    let image_dir = format!("system-images/android-36/{kind}/{abi}/");
    let emulator = sdk.join("emulator/emulator");
    if !emulator.is_file() || !sdk.join(&image_dir).join("source.properties").is_file() {
        let mut setting = OsString::from("--sdk_root=");
        setting.push(sdk);
        ctx.exec(
            ProcessCommand::new("sdkmanager")
                .current_dir(root)
                .arg(setting)
                .args(["--install", "emulator", &image]),
        )
        .await?;
    }
    Ok((image, image_dir, emulator))
}

async fn create_avd(
    ctx: &TaskContext,
    root: &Path,
    sdk: &Path,
    avd: &Path,
    image: &str,
    image_dir: &str,
) -> TaskResult {
    fs::create_dir(avd).map_err(TaskError::operation)?;
    let command = |exe| {
        ProcessCommand::new(exe)
            .current_dir(root)
            .env("ANDROID_AVD_HOME", avd)
            .env("ANDROID_SDK_ROOT", sdk)
    };
    ctx.exec(
        command("avdmanager")
            .args([
                "create",
                "avd",
                "--name",
                "ewe-release",
                "--package",
                image,
                "--device",
                "pixel",
            ])
            .private_input(b"no\n".to_vec()),
    )
    .await?;
    let ini = avd.join("ewe-release.avd/config.ini");
    let contents = fs::read_to_string(&ini).map_err(TaskError::operation)?;
    let mut settings: BTreeMap<_, _> = contents
        .lines()
        .filter_map(|s| s.split_once('='))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect();
    settings.insert("image.sysdir.1", image_dir);
    settings.insert("disk.dataPartition.size", "2G");
    let mut file = std::io::BufWriter::new(fs::File::create(ini).map_err(TaskError::operation)?);
    for (key, value) in settings {
        writeln!(file, "{key}={value}").map_err(TaskError::operation)?;
    }
    file.flush().map_err(TaskError::operation)
}

/// Keep an Android reverse mapping active across a device session.
#[doc(hidden)]
pub struct ReverseForward {
    ctx: TaskContext,
    adb: ProcessCommand,
    endpoint: String,
}

impl ReverseForward {
    /// Create a mapping from device loopback to a local server.
    ///
    /// # Errors
    /// Returns an invalid URL or bridge error.
    pub async fn open(
        ctx: &TaskContext,
        adb: ProcessCommand,
        url: &str,
    ) -> Result<Self, TaskError> {
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|port| *port != 0)
            .ok_or_else(|| TaskError::operation("Missing loopback server port"))?;
        let endpoint = format!("tcp:{port}");
        if let Err(error) = ctx
            .exec(adb.clone().args(["reverse", &endpoint, &endpoint]))
            .await
        {
            let result = cleanup(
                Err(error),
                cleanup_command(ctx, adb.clone().args(["reverse", "--remove", &endpoint])).await,
            );
            return Err(result.expect_err("a failed reverse setup must return an error"));
        }
        Ok(Self {
            ctx: ctx.clone(),
            adb,
            endpoint,
        })
    }

    /// Remove the device mapping.
    ///
    /// # Errors
    /// Returns the bridge cleanup error.
    pub async fn close(self) -> TaskResult {
        cleanup_command(
            &self.ctx,
            self.adb.args(["reverse", "--remove", &self.endpoint]),
        )
        .await
    }
}

/// Route a device connection to the loopback server during the work.
///
/// # Errors
/// Returns bridge, work, or cleanup errors.
#[doc(hidden)]
pub async fn with_reverse<F, Fut>(
    ctx: &TaskContext,
    adb: ProcessCommand,
    url: String,
    work: F,
) -> TaskResult
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let forward = ReverseForward::open(ctx, adb, &url).await?;
    cleanup(work(url).await, forward.close().await)
}

/// Install an Android application package on the selected device.
///
/// # Errors
/// Returns the device command error.
#[doc(hidden)]
pub async fn install_package(
    ctx: &TaskContext,
    adb: ProcessCommand,
    apk: impl Into<PathBuf>,
) -> TaskResult {
    ctx.exec(adb.args(["install", "-r"]).arg(apk.into())).await
}

/// Keep an installed package available across a device session.
#[doc(hidden)]
pub struct InstalledPackage {
    ctx: TaskContext,
    adb: ProcessCommand,
    package: String,
}

impl InstalledPackage {
    /// Install the package and prepare cleanup for every later outcome.
    ///
    /// # Errors
    /// Returns installation or cleanup errors.
    pub async fn open(
        ctx: &TaskContext,
        adb: ProcessCommand,
        apk: impl Into<PathBuf>,
        package: impl Into<String>,
    ) -> Result<Self, TaskError> {
        let package = package.into();
        if let Err(error) = install_package(ctx, adb.clone(), apk).await {
            let result = cleanup(
                Err(error),
                uninstall_package(ctx, adb.clone(), &package).await,
            );
            return Err(result.expect_err("a failed install must return an error"));
        }
        Ok(Self {
            ctx: ctx.clone(),
            adb,
            package,
        })
    }

    /// Remove the package from the selected device.
    ///
    /// # Errors
    /// Returns the device cleanup error.
    pub async fn close(self) -> TaskResult {
        uninstall_package(&self.ctx, self.adb, &self.package).await
    }
}

/// Remove an Android application package even when the task is cancelled.
///
/// # Errors
/// Returns the device command error.
#[doc(hidden)]
pub async fn uninstall_package(
    ctx: &TaskContext,
    adb: ProcessCommand,
    package: &str,
) -> TaskResult {
    cleanup_command(ctx, adb.args(["uninstall", package])).await
}

/// Install a package for the work and remove it after every outcome.
///
/// Cleanup also runs when installation fails because the command can leave a partial package.
///
/// # Errors
/// Returns installation, work, or cleanup errors.
#[doc(hidden)]
pub async fn with_installed_package<F, Fut>(
    ctx: &TaskContext,
    adb: ProcessCommand,
    apk: impl Into<PathBuf>,
    package: &str,
    work: F,
) -> TaskResult
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let installed = InstalledPackage::open(ctx, adb, apk, package).await?;
    cleanup(work().await, installed.close().await)
}
