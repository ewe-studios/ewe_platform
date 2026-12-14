//! Package an application's generated inputs, browser modules, and declared resources.
#[cfg(feature = "browser-package")]
mod browser;
use crate::ResourceName;
#[cfg(feature = "browser-package")]
use crate::{build::Staged, ResourceTarget, TargetBundler};
use std::{
    collections::BTreeSet,
    env,
    ffi::OsStr,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

enum BrowserBuild {
    IncludeApplication,
    ResourcesOnly,
}

/// Package settings for a Cargo application that has a WebAssembly library target.
pub struct BrowserPackage<'a> {
    entry: Option<&'a Path>,
    binding_output: Option<&'a str>,
    feature: &'a str,
    module_path: &'a str,
    connect: bool,
    resources: bool,
    companions: Vec<(&'a str, &'a str)>,
    workspace_companions: Vec<WorkspaceCompanion<'a>>,
    generated: Vec<(&'a str, Vec<u8>)>,
    browser: BrowserBuild,
    publish_dev_preview: bool,
    npm_lock: Option<&'a Path>,
    page: Option<&'a Path>,
    asset_directory: &'a str,
    service_base: &'a str,
}

/// A separate workspace package that provides a browser module.
#[derive(serde::Serialize)]
pub struct WorkspaceCompanion<'a> {
    /// Name of the Cargo package.
    pub package: &'a str,
    /// Optional Cargo feature selection. An empty value selects no features.
    pub feature: &'a str,
    /// Stem of the generated JavaScript and WebAssembly files.
    pub output_name: &'a str,
    /// Relative output directory. Use `.` for the root.
    pub destination: &'a str,
}

impl<'a> BrowserPackage<'a> {
    /// Select a package-relative JavaScript entry and the default Cargo feature `web`.
    #[must_use]
    pub fn new(entry: &'a Path) -> Self {
        Self::outputs(Some(entry), None)
    }

    /// Package the generated application bindings without a JavaScript entry.
    #[must_use]
    pub fn bindings_only(output: &'a str) -> Self {
        Self::outputs(None, Some(output))
    }

    fn outputs(entry: Option<&'a Path>, binding_output: Option<&'a str>) -> Self {
        Self {
            entry,
            binding_output,
            feature: "web",
            module_path: "module.wasm",
            connect: false,
            resources: false,
            companions: Vec::new(),
            workspace_companions: Vec::new(),
            generated: Vec::new(),
            browser: BrowserBuild::IncludeApplication,
            publish_dev_preview: true,
            npm_lock: None,
            page: None,
            asset_directory: "pkg",
            service_base: "./",
        }
    }

    /// Serve a generated page at the application mount.
    ///
    /// Replace each `{{ewe_assets}}` marker in the template with the relative asset directory.
    /// Replace `{{ewe_bundle}}` with the development or release script name.
    /// The `packaged_resources!` provider serves that directory under the application mount.
    #[must_use]
    pub fn with_page(mut self, template: &'a Path) -> Self {
        self.page = Some(template);
        self
    }

    /// Set the relative browser asset directory for a generated page. The default is `pkg`.
    ///
    /// Use `.` for the application mount, or a relative path without a trailing slash.
    #[must_use]
    pub fn with_asset_directory(mut self, directory: &'a str) -> Self {
        self.asset_directory = directory;
        self
    }

    /// Set the browser service base independently of assets. The default is the application mount.
    ///
    /// The address can be relative to the mount, relative to its origin, or an HTTP address.
    /// End the address with a slash.
    #[must_use]
    pub fn with_service_base(mut self, base: &'a str) -> Self {
        self.service_base = base;
        self
    }

    /// Select the Cargo feature that enables the application's browser library.
    #[must_use]
    pub fn with_feature(mut self, feature: &'a str) -> Self {
        self.feature = feature;
        self
    }

    /// Select a package-relative name for the application's WebAssembly binary.
    /// The private `ewe-app-config.js` module exports its URL as `moduleUrl`.
    #[must_use]
    pub fn with_module_path(mut self, path: &'a str) -> Self {
        self.module_path = path;
        self
    }

    /// Package the Connect transport from the application's Cargo dependency graph.
    #[must_use]
    pub fn with_connect(mut self) -> Self {
        self.connect = true;
        self
    }

    /// Package the framework's browser resource reader.
    #[must_use]
    pub fn with_resources(mut self) -> Self {
        self.resources = true;
        self
    }

    /// Load runtime modules from the exact npm archive in the project lockfile.
    #[must_use]
    pub fn with_npm_runtime(mut self, lock: &'a Path) -> Self {
        self.npm_lock = Some(lock);
        self
    }

    /// Select whether this build needs the browser application in addition to manifest resources.
    #[must_use]
    pub fn browser_enabled(mut self, enabled: bool) -> Self {
        self.browser = if enabled {
            BrowserBuild::IncludeApplication
        } else {
            BrowserBuild::ResourcesOnly
        };
        self
    }

    /// Control publication beside the development server executable.
    ///
    /// Publication is enabled by default for Web staging without an explicit destination.
    /// Package-local staging and explicit destinations use the same target in both settings.
    #[must_use]
    pub fn with_dev_preview(mut self, enabled: bool) -> Self {
        self.publish_dev_preview = enabled;
        self
    }

    /// Build another browser library from this application's Cargo package.
    /// Import its generated JavaScript from the supplied directory to load its binary on demand.
    #[must_use]
    pub fn with_companion(mut self, feature: &'a str, directory: &'a str) -> Self {
        self.companions.push((feature, directory));
        self
    }

    /// Add another workspace package and publish its web bindings.
    #[must_use]
    pub fn with_workspace_companion(mut self, companion: WorkspaceCompanion<'a>) -> Self {
        self.workspace_companions.push(companion);
        self
    }

    /// Supply bytes for a generated input declared in the resource manifest.
    #[must_use]
    pub fn with_generated(mut self, name: &'a str, bytes: impl Into<Vec<u8>>) -> Self {
        self.generated.push((name, bytes.into()));
        self
    }

    /// Build the selected assets and stage the resource manifest.
    ///
    /// # Errors
    /// Returns an error for invalid inputs, missing tools, or failed generation.
    pub fn build(self) -> io::Result<()> {
        if env::var_os("CARGO_CFG_TARGET_FAMILY").as_deref() == Some(OsStr::new("wasm")) {
            return Ok(());
        }
        self.validate_browser()?;
        self.write_legacy_inputs()?;
        if matches!(self.browser, BrowserBuild::ResourcesOnly)
            || env::var_os("EWE_RESOURCE_TARGET").is_some_and(|t| t != "web")
        {
            return crate::build::stage_outputs(&[], self.publish_dev_preview).map(drop);
        }
        #[cfg(feature = "browser-package")]
        {
            browser::build(&self, |outputs| {
                crate::build::stage_outputs(outputs, self.publish_dev_preview)
            })
            .map(drop)
        }
        #[cfg(not(feature = "browser-package"))]
        Err(io::Error::other(format!(
            "Enable browser-package to build {}",
            self.entry
                .map_or("browser bindings".to_owned(), |entry| entry
                    .display()
                    .to_string()),
        )))
    }

    /// Prepare assets for a later host build with the same browser settings.
    /// # Errors
    /// Returns an error for invalid settings, failed tools, or invalid artifacts.
    #[cfg(feature = "browser-package")]
    pub fn prepare(&self, manifest: &Path, release: bool, offline: bool) -> io::Result<PathBuf> {
        self.validate_browser()?;
        browser::prepare(self, manifest, release, offline)
    }

    fn validate_browser(&self) -> io::Result<()> {
        ResourceName::new(self.module_path).map_err(io::Error::other)?;
        if let Some(binding) = self.binding_output {
            ResourceName::new(binding).map_err(io::Error::other)?;
            let has_extension = |name: &str, expected: &str| {
                Path::new(name)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
            };
            if !has_extension(binding, "js") || !has_extension(self.module_path, "wasm") {
                return Err(io::Error::other(
                    "Bindings mode requires .js and .wasm outputs",
                ));
            }
            if self.connect
                || self.resources
                || self.npm_lock.is_some()
                || self.page.is_some()
                || !self.companions.is_empty()
            {
                return Err(io::Error::other(
                    "Bindings mode requires a standalone application module",
                ));
            }
        }
        for companion in &self.workspace_companions {
            if companion.package.is_empty()
                || companion.output_name.is_empty()
                || !companion
                    .output_name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            {
                return Err(io::Error::other(
                    "Invalid workspace companion package or output name",
                ));
            }
            if companion.destination != "." {
                ResourceName::new(companion.destination).map_err(io::Error::other)?;
            }
        }
        for script in ["bundle.js", "bundle.min.js", "bundle.tools.js"] {
            if self
                .module_path
                .split('/')
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(script))
            {
                return Err(io::Error::other(format!(
                    "Module path {} conflicts with {script}",
                    self.module_path
                )));
            }
        }
        #[cfg(feature = "browser-package")]
        browser::validate_outputs(browser::required_outputs(self).iter().map(String::as_str))?;
        Ok(())
    }

    fn write_legacy_inputs(&self) -> io::Result<()> {
        let output = PathBuf::from(
            env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Cargo did not set OUT_DIR"))?,
        );
        let mut names = BTreeSet::new();
        for (name, bytes) in &self.generated {
            let name = ResourceName::new(name).map_err(io::Error::other)?;
            if !names.insert(name.clone()) {
                return Err(io::Error::other("Duplicate generated resource input"));
            }
            let path = output.join(name.as_str());
            let parent = path
                .parent()
                .ok_or_else(|| io::Error::other("Invalid generated input"))?;
            fs::create_dir_all(parent)?;
            let mut builder = tempfile::Builder::new();
            builder.prefix(".ewe-resource-");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                builder.permissions(fs::Permissions::from_mode(0o666));
            }
            let mut file = builder.tempfile_in(parent)?;
            match fs::metadata(&path) {
                Ok(existing)
                    if existing.len() == bytes.len() as u64
                        && existing.permissions() == file.as_file().metadata()?.permissions()
                        && fs::read(&path)? == *bytes =>
                {
                    continue;
                }
                Ok(_) => {}
                Err(cause) if cause.kind() == io::ErrorKind::NotFound => {}
                Err(cause) => return Err(cause),
            }
            file.write_all(bytes)?;
            file.persist(path)?;
        }
        Ok(())
    }
}

#[cfg(feature = "browser-package")]
impl WorkspaceCompanion<'_> {
    fn output(&self, name: &str) -> String {
        if self.destination == "." {
            name.to_owned()
        } else {
            format!("{}/{name}", self.destination)
        }
    }
}

#[cfg(feature = "browser-package")]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingsSettings {
    output: String,
}

#[cfg(feature = "browser-package")]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceCompanionSettings {
    package: String,
    #[serde(default)]
    feature: String,
    output_name: String,
    destination: String,
}

#[cfg(feature = "browser-package")]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BrowserSettings {
    entry: Option<PathBuf>,
    bindings: Option<BindingsSettings>,
    feature: Option<String>,
    module_path: Option<String>,
    #[serde(default)]
    connect: bool,
    #[serde(default)]
    resources: bool,
    #[serde(default)]
    companions: Vec<[String; 2]>,
    #[serde(default)]
    workspace_companion: Vec<WorkspaceCompanionSettings>,
    npm_lock: Option<PathBuf>,
    page: Option<PathBuf>,
    asset_directory: Option<String>,
    service_base: Option<String>,
}

#[cfg(feature = "browser-package")]
impl BrowserSettings {
    fn read(path: &Path) -> io::Result<Self> {
        toml::from_str(&fs::read_to_string(path)?).map_err(io::Error::other)
    }

    fn package(&self) -> io::Result<BrowserPackage<'_>> {
        let mut package = match (&self.entry, &self.bindings) {
            (Some(entry), None) => BrowserPackage::new(entry),
            (None, Some(bindings)) => BrowserPackage::bindings_only(&bindings.output),
            _ => return Err(io::Error::other("Choose an entry or a bindings output")),
        }
        .with_feature(self.feature.as_deref().unwrap_or("web"))
        .with_module_path(self.module_path.as_deref().unwrap_or("module.wasm"))
        .with_asset_directory(self.asset_directory.as_deref().unwrap_or("pkg"))
        .with_service_base(self.service_base.as_deref().unwrap_or("./"));
        package.connect = self.connect;
        package.resources = self.resources;
        package.page = self.page.as_deref();
        package.npm_lock = self.npm_lock.as_deref();
        for [feature, directory] in &self.companions {
            package = package.with_companion(feature, directory);
        }
        for companion in &self.workspace_companion {
            package = package.with_workspace_companion(WorkspaceCompanion {
                package: &companion.package,
                feature: &companion.feature,
                output_name: &companion.output_name,
                destination: &companion.destination,
            });
        }
        Ok(package)
    }
}

/// Prepare the browser bundle before starting the host Cargo build.
///
/// Settings come from `browser.toml` beside the application manifest.
/// # Errors
/// Returns an error for invalid settings, failed tools, or invalid artifacts.
#[cfg(feature = "browser-package")]
pub fn prepare_browser(manifest: &Path, release: bool, offline: bool) -> io::Result<PathBuf> {
    let settings = BrowserSettings::read(&manifest.with_file_name("browser.toml"))?;
    settings.package()?.prepare(manifest, release, offline)
}

#[cfg(feature = "browser-package")]
pub(crate) fn stage_browser(target: TargetBundler<'_>) -> io::Result<Staged> {
    let directory = env::var_os("CARGO_MANIFEST_DIR")
        .ok_or_else(|| io::Error::other("Cargo did not set CARGO_MANIFEST_DIR"))?;
    let manifest = PathBuf::from(directory).join("browser.toml");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let settings = BrowserSettings::read(&manifest)?;
    WebBundler {
        target,
        browser: settings.package()?,
    }
    .build()
}

/// Configure browser producers for an explicit web target.
#[cfg(feature = "browser-package")]
pub struct WebBundler<'target, 'entry> {
    target: TargetBundler<'target>,
    browser: BrowserPackage<'entry>,
}

#[cfg(feature = "browser-package")]
impl<'target, 'entry> WebBundler<'target, 'entry> {
    pub(crate) fn new(target: TargetBundler<'target>, entry: &'entry Path) -> Self {
        Self {
            target,
            browser: BrowserPackage::new(entry),
        }
    }

    /// Set the destination directory for the web resources.
    #[must_use]
    pub fn with_destination(mut self, destination: impl Into<PathBuf>) -> Self {
        self.target = self.target.with_destination(destination);
        self
    }

    /// Set the relative payload directory.
    #[must_use]
    pub fn with_payload(mut self, payload: impl Into<String>) -> Self {
        self.target = self.target.with_payload(payload);
        self
    }

    /// Control publication beside the development server.
    #[must_use]
    pub fn with_dev_preview(mut self, enabled: bool) -> Self {
        self.target = self.target.with_dev_preview(enabled);
        self
    }

    /// Generate the mount page from a package-relative template.
    #[must_use]
    pub fn with_page(mut self, template: &'entry Path) -> Self {
        self.browser = self.browser.with_page(template);
        self
    }

    /// Set the page's asset directory. The default is `pkg`.
    #[must_use]
    pub fn with_asset_directory(mut self, directory: &'entry str) -> Self {
        self.browser = self.browser.with_asset_directory(directory);
        self
    }

    /// Set the service address used by browser assets.
    #[must_use]
    pub fn with_service_base(mut self, base: &'entry str) -> Self {
        self.browser = self.browser.with_service_base(base);
        self
    }

    /// Set the feature that enables the application's browser library.
    #[must_use]
    pub fn with_feature(mut self, feature: &'entry str) -> Self {
        self.browser = self.browser.with_feature(feature);
        self
    }

    /// Set the public path to the application's WebAssembly binary.
    #[must_use]
    pub fn with_module_path(mut self, path: &'entry str) -> Self {
        self.browser = self.browser.with_module_path(path);
        self
    }

    /// Package the Connect browser transport.
    #[must_use]
    pub fn with_connect(mut self) -> Self {
        self.browser = self.browser.with_connect();
        self
    }

    /// Package the framework's browser resource reader.
    #[must_use]
    pub fn with_resources(mut self) -> Self {
        self.browser = self.browser.with_resources();
        self
    }

    /// Load runtime modules from the archive named in the project lockfile.
    #[must_use]
    pub fn with_npm_runtime(mut self, lock: &'entry Path) -> Self {
        self.browser = self.browser.with_npm_runtime(lock);
        self
    }

    /// Produce another WebAssembly library from the application package.
    #[must_use]
    pub fn with_companion(mut self, feature: &'entry str, directory: &'entry str) -> Self {
        self.browser = self.browser.with_companion(feature, directory);
        self
    }

    /// Produce and publish the selected web resources.
    ///
    /// # Errors
    /// Returns an error if inputs are invalid or a producer fails.
    pub fn build(self) -> io::Result<Staged> {
        if self.target.target() != ResourceTarget::Web {
            return Err(io::Error::other(
                "Browser assets need the web resource target",
            ));
        }
        if env::var_os("CARGO_CFG_TARGET_FAMILY").as_deref() == Some(OsStr::new("wasm")) {
            return Err(io::Error::other(
                "Skip browser packaging in the WebAssembly library build",
            ));
        }
        self.browser.validate_browser()?;
        browser::build(&self.browser, |outputs| {
            self.target.build_with_files(outputs)
        })
    }
}
