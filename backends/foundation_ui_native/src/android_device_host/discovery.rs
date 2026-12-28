//! Discover host Java runtimes, JVM libraries, and the standalone JAR.

use super::{DeviceError, HostMode};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub(super) enum ResolvedMode {
    Helper { java: PathBuf, jar: PathBuf },
    Embedded { jvm: PathBuf, jar: PathBuf },
}

/// Searches explicit settings, `JAVA_HOME`, `PATH`, and standard JDK paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeDiscovery {
    java_home: Option<PathBuf>,
    path_dirs: Vec<PathBuf>,
    standard_roots: Vec<PathBuf>,
    env_jar: Option<PathBuf>,
    workspace_roots: Vec<PathBuf>,
}

impl RuntimeDiscovery {
    /// Read discovery inputs from the current host environment.
    #[must_use]
    pub fn system() -> Self {
        let java_home = env::var_os("JAVA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let path_dirs = env::var_os("PATH").map_or_default(|value| {
            env::split_paths(&value)
                .filter(|dir| !dir.as_os_str().is_empty())
                .collect()
        });
        let env_jar = env::var_os("EWE_DEVICE_JAR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let workspace_roots = env::current_dir().ok().map_or_default(|dir| {
            dir.ancestors()
                .take(6)
                .map(Path::to_path_buf)
                .collect::<Vec<_>>()
        });
        Self {
            java_home,
            path_dirs,
            standard_roots: standard_jdk_roots(),
            env_jar,
            workspace_roots,
        }
    }

    /// Build a discovery configuration with explicit search inputs.
    #[must_use]
    pub fn new(
        java_home: Option<PathBuf>,
        path_dirs: Vec<PathBuf>,
        standard_roots: Vec<PathBuf>,
    ) -> Self {
        Self {
            java_home,
            path_dirs,
            standard_roots,
            env_jar: None,
            workspace_roots: Vec::new(),
        }
    }

    /// Set the fallback `EWE_DEVICE_JAR` path for JAR discovery.
    #[must_use]
    pub fn with_env_jar(mut self, jar: Option<PathBuf>) -> Self {
        self.env_jar = jar;
        self
    }

    /// Set the workspace roots checked for Gradle build outputs.
    #[must_use]
    pub fn with_workspace_roots(mut self, roots: Vec<PathBuf>) -> Self {
        self.workspace_roots = roots;
        self
    }

    /// Locate the helper `java` executable in discovery order.
    ///
    /// # Errors
    /// Returns [`DeviceError::Startup`] when an explicit override is missing or no executable exists.
    pub fn resolve_java(&self, explicit: Option<&Path>) -> Result<PathBuf, DeviceError> {
        if let Some(path) = explicit {
            return ensure_file(path, "Configured Java executable");
        }
        if let Some(home) = &self.java_home {
            if let Some(found) = find_java_in_root(home) {
                return Ok(found);
            }
        }
        for dir in &self.path_dirs {
            let candidate = dir.join(java_executable_name());
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
        for root in &self.standard_roots {
            if let Some(found) = find_java_in_root(root) {
                return Ok(found);
            }
        }
        Err(DeviceError::Startup(
            "No Java runtime executable was found in config, JAVA_HOME, PATH, or standard JDK locations."
                .into(),
        ))
    }

    /// Locate the embedded `libjvm` shared library in discovery order.
    ///
    /// # Errors
    /// Returns [`DeviceError::Startup`] when an explicit override is missing or no library exists.
    pub fn resolve_jvm(&self, explicit: Option<&Path>) -> Result<PathBuf, DeviceError> {
        if let Some(path) = explicit {
            return ensure_file(path, "Configured JVM library");
        }
        if let Some(home) = &self.java_home {
            if let Some(found) = find_jvm_in_root(home) {
                return Ok(found);
            }
        }
        for dir in &self.path_dirs {
            let candidate = dir.join(java_executable_name());
            if !candidate.is_file() {
                continue;
            }
            let resolved = fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone());
            if let Some(bin) = resolved.parent() {
                if let Some(home) = bin.parent() {
                    if let Some(found) = find_jvm_in_direct_home(home) {
                        return Ok(found);
                    }
                }
            }
            if let Some(home) = query_java_home(&candidate) {
                if let Some(found) = find_jvm_in_direct_home(&home) {
                    return Ok(found);
                }
            }
        }
        for root in &self.standard_roots {
            if let Some(found) = find_jvm_in_root(root) {
                return Ok(found);
            }
        }
        Err(DeviceError::Startup(
            "No Java Virtual Machine (JVM) library was found in config, JAVA_HOME, PATH, or standard JDK locations."
                .into(),
        ))
    }

    /// Locate the standalone device-host JAR in discovery order.
    ///
    /// # Errors
    /// Returns [`DeviceError::Startup`] when an explicit override is missing or no JAR exists.
    pub fn resolve_jar(&self, explicit: Option<&Path>) -> Result<PathBuf, DeviceError> {
        if let Some(path) = explicit {
            return ensure_file(path, "Configured Android device host JAR");
        }
        if let Some(path) = &self.env_jar {
            if path.is_file() {
                return Ok(path.clone());
            }
        }
        for root in &self.workspace_roots {
            let libs = root.join("mobile/android/device-host/build/libs");
            let preferred = libs.join("device-host-standalone.jar");
            if preferred.is_file() {
                return Ok(preferred);
            }
            if let Some(found) = find_standalone_jar(&libs) {
                return Ok(found);
            }
        }
        Err(DeviceError::Startup(
            "No Android device host standalone JAR was found. Build :device-host:standaloneJar or set EWE_DEVICE_JAR."
                .into(),
        ))
    }

    pub(super) fn resolve_mode(&self, mode: &HostMode) -> Result<ResolvedMode, DeviceError> {
        match mode {
            HostMode::Helper { java, jar } => Ok(ResolvedMode::Helper {
                java: self.resolve_java(java.as_deref())?,
                jar: self.resolve_jar(jar.as_deref())?,
            }),
            HostMode::Embedded { jvm, jar } => Ok(ResolvedMode::Embedded {
                jvm: self.resolve_jvm(jvm.as_deref())?,
                jar: self.resolve_jar(jar.as_deref())?,
            }),
        }
    }
}

fn ensure_file(path: &Path, label: &str) -> Result<PathBuf, DeviceError> {
    if path.is_file() {
        Ok(path.to_path_buf())
    } else {
        Err(DeviceError::Startup(format!(
            "{label} does not exist: {}",
            path.display()
        )))
    }
}

const fn java_executable_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "java.exe"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "java"
    }
}

const fn jvm_relative_paths() -> &'static [&'static str] {
    #[cfg(target_os = "macos")]
    {
        &["lib/server/libjvm.dylib", "jre/lib/server/libjvm.dylib"]
    }
    #[cfg(target_os = "linux")]
    {
        &[
            "lib/server/libjvm.so",
            "lib/client/libjvm.so",
            "jre/lib/server/libjvm.so",
            "jre/lib/amd64/server/libjvm.so",
            "jre/lib/aarch64/server/libjvm.so",
        ]
    }
    #[cfg(target_os = "windows")]
    {
        &[
            "bin/server/jvm.dll",
            "bin/client/jvm.dll",
            "jre/bin/server/jvm.dll",
        ]
    }
}

fn standard_jdk_roots() -> Vec<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let mut roots = vec![
            PathBuf::from("/Library/Java/JavaVirtualMachines"),
            PathBuf::from("/opt/homebrew/opt/openjdk"),
            PathBuf::from("/opt/homebrew/opt"),
            PathBuf::from("/opt/homebrew/Cellar/openjdk"),
            PathBuf::from("/usr/local/opt/openjdk"),
            PathBuf::from("/usr/local/Cellar/openjdk"),
        ];
        if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
            roots.push(PathBuf::from(home).join(".local/share/mise/installs/java"));
        }
        roots
    }
    #[cfg(target_os = "linux")]
    {
        let mut roots = vec![
            PathBuf::from("/usr/lib/jvm/default-java"),
            PathBuf::from("/usr/lib/jvm"),
            PathBuf::from("/usr/java"),
            PathBuf::from("/opt/java"),
            PathBuf::from("/opt/jdk"),
            PathBuf::from("/opt/mise/installs/java"),
        ];
        if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
            roots.push(PathBuf::from(home).join(".local/share/mise/installs/java"));
        }
        roots
    }
    #[cfg(target_os = "windows")]
    {
        vec![
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\Microsoft"),
            PathBuf::from(r"C:\Program Files\BellSoft"),
            PathBuf::from(r"C:\Program Files\Amazon Corretto"),
        ]
    }
}

fn query_java_home(java: &Path) -> Option<PathBuf> {
    let output = std::process::Command::new(java)
        .args(["-XshowSettings:properties", "-version"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines() {
        if let Some(value) = line.trim().strip_prefix("java.home = ") {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
    }
    None
}

fn find_java_in_root(root: &Path) -> Option<PathBuf> {
    candidate_homes(root)
        .into_iter()
        .map(|home| home.join("bin").join(java_executable_name()))
        .find(|candidate| candidate.is_file())
}

fn find_jvm_in_root(root: &Path) -> Option<PathBuf> {
    candidate_homes(root)
        .into_iter()
        .find_map(|home| find_jvm_in_direct_home(&home))
}

fn find_jvm_in_direct_home(home: &Path) -> Option<PathBuf> {
    for relative in jvm_relative_paths() {
        let candidate = home.join(relative);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn candidate_homes(root: &Path) -> Vec<PathBuf> {
    let mut homes = Vec::new();
    push_home_variants(root, &mut homes);
    if let Ok(entries) = fs::read_dir(root) {
        let mut children: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        children.sort();
        children.reverse();
        for child in children {
            push_home_variants(&child, &mut homes);
        }
    }
    homes
}

fn push_home_variants(base: &Path, homes: &mut Vec<PathBuf>) {
    homes.push(base.to_path_buf());
    homes.push(base.join("Contents/Home"));
    homes.push(base.join("libexec/openjdk.jdk/Contents/Home"));
}

fn find_standalone_jar(libs: &Path) -> Option<PathBuf> {
    let Ok(entries) = fs::read_dir(libs) else {
        return None;
    };
    let mut candidates: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with("-standalone.jar"))
        })
        .collect();
    candidates.sort();
    candidates.pop()
}
