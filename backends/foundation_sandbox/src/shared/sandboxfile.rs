//! The build file grammar (feature 14, section 6.1).
//!
//! [`Sandboxfile::parse`] turns the text of a build file into [`Step`] values.
//! [`Sandboxfile::print`] gives the canonical form: parsing that form gives the
//! same steps (invariant I2).
//!
//! Parsing is total: every input gives a [`Sandboxfile`] or a typed
//! [`SandboxError::InvalidSpec`] with the line number in its reason (invariant
//! I1). It never panics.
//!
//! One instruction is one logical line. A line that ends with a backslash
//! continues on the next line. A line whose first character after spaces is
//! `#` is a comment. A `RUN` line that ends with `<<WORD` takes the lines that
//! follow, up to a line that is exactly `WORD`, as its script.

use std::collections::BTreeMap;
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};

use foundation_errstacks::ErrorTrace;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::BuildLimits;
use crate::shared::spec::{ImageRef, NetworkMode};

/// The parsed build file: one instruction for each step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sandboxfile {
    /// The steps, in file order. The first step is `FROM`.
    pub steps: Vec<Step>,
}

/// One instruction with its line number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The number of the first physical line of the instruction, starting at 1.
    pub line: u32,
    /// The instruction.
    pub kind: StepKind,
}

/// The base image of a `FROM` step.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BaseRef {
    /// A versioned program recipe from the installed release catalog.
    Preset(String),
    /// A version of feature 03's Alpine manifest, for example `3.22`.
    Alpine(String),
    /// A tag or a key in the local image store.
    Image(ImageRef),
    /// An image name or identifier in the local Docker daemon.
    Docker(String),
    /// A container image in a registry (feature 15).
    Oci(String),
    /// A tar file of a root file system on the host.
    Tar(PathBuf),
    /// A Worker build recipe with a pinned tool.
    Worker(WorkerBase),
}

/// The build tool selected by a Worker recipe.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WorkerBase {
    /// A version of the Ewe Cloudflare deployment crate.
    Ewe(String),
    /// A version of the Wrangler build tool.
    Wrangler(String),
}

/// The storage kind of a Durable Object (DO) migration directive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MigrationKind {
    /// Durable Object classes that use Structured Query Language (SQL) storage.
    Sqlite,
    /// Classic Durable Object classes.
    Class,
}

/// One Durable Object binding declared in a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurableObjectBind {
    /// The binding name exposed to the Worker.
    pub name: String,
    /// The exported Durable Object class name.
    pub class_name: String,
    /// The optional external Worker script name.
    pub script_name: Option<String>,
}

/// One Cloudflare Email Sending binding declared in a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendEmailBind {
    /// The binding name exposed to the Worker.
    pub name: String,
    /// An optional single allowed destination email address.
    pub destination_address: Option<String>,
    /// An optional list of allowed destination email addresses.
    pub allowed_destination_addresses: Vec<String>,
}

/// One Cloudflare D1 database binding declared in a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct D1Bind {
    /// The binding name exposed to the Worker.
    pub name: String,
    /// The Cloudflare D1 database identifier.
    pub database_id: String,
}

/// One Cloudflare Worker service binding declared in a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceBind {
    /// The binding name exposed to the Worker.
    pub name: String,
    /// The target Cloudflare Worker service name.
    pub service: String,
}

/// One Durable Object migration declared in a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurableObjectMigrate {
    /// The migration tag, for example `v1`.
    pub tag: String,
    /// The Durable Object storage kind.
    pub kind: MigrationKind,
    /// One or more Durable Object class names.
    pub classes: Vec<String>,
}

/// The Cloudflare configuration declared in an `ewe/Cloudflare` `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EweCloudflareConfig {
    /// A configuration file path inside the build context (`CONFIG <path>`).
    ConfigFile(PathBuf),
    /// Inline directives declared directly in the `Sandboxfile`.
    Inline(EweCloudflareInlineConfig),
}

/// Inline `ewe/Cloudflare` directives extracted from a `Sandboxfile`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct EweCloudflareInlineConfig {
    /// The optional explicit Cloudflare Worker script name.
    pub name: Option<String>,
    /// The declared compatibility date (`YYYY-MM-DD`).
    pub compatibility_date: Option<String>,
    /// The relative Worker entry path inside the build context.
    pub main: Option<PathBuf>,
    /// Plain-text Worker variables from `ENV` and `VAR` instructions.
    pub vars: BTreeMap<String, String>,
    /// All `BIND DO` directives in file order.
    pub bindings: Vec<DurableObjectBind>,
    /// All `BIND D1` directives in file order.
    pub d1_bindings: Vec<D1Bind>,
    /// All `BIND SERVICE` directives in file order.
    pub service_bindings: Vec<ServiceBind>,
    /// All `BIND SEND_EMAIL` directives in file order.
    pub send_email_bindings: Vec<SendEmailBind>,
    /// All `MIGRATE` directives in file order.
    pub migrations: Vec<DurableObjectMigrate>,
}

/// One instruction of a build file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepKind {
    /// The base image. It is always the first step.
    From(BaseRef),
    /// The kernel name of feature 03's manifest, or `default`.
    Kernel(String),
    /// One environment entry.
    Env {
        /// The key.
        key: String,
        /// The value.
        value: String,
    },
    /// The work directory. It is absolute.
    Workdir(String),
    /// The user of the final image: `uid`, `uid:gid`, `name` or
    /// `name:group`.
    User(String),
    /// Copy files from the build context into the image.
    Add {
        /// The source, relative to the build context.
        source: String,
        /// The absolute destination in the image.
        destination: String,
        /// The file mode, when the instruction names one.
        mode: Option<u32>,
    },
    /// Download one file and put it in the image.
    Fetch {
        /// The `http://` or `https://` address.
        url: String,
        /// The expected SHA-256, in lowercase hexadecimal.
        sha256: String,
        /// The absolute destination file path in the image.
        destination: String,
    },
    /// Run one program in a build sandbox.
    Run {
        /// The program and its arguments. The default is `/bin/sh -e -s`.
        shell: Vec<String>,
        /// The network mode of this step only.
        network: NetworkMode,
        /// The program text, on standard input.
        script: String,
    },
    /// The start command of the final image.
    Cmd(Vec<String>),
    /// A service port that deployment can publish.
    Expose(NonZeroU16),
    /// The explicit Cloudflare Worker script name.
    Name(String),
    /// The Cloudflare Worker compatibility date (`YYYY-MM-DD`).
    CompatibilityDate(String),
    /// The relative path of the Worker entry module inside the build context.
    Main(String),
    /// One Durable Object binding for an `ewe/Cloudflare` Worker.
    BindDo(DurableObjectBind),
    /// One Cloudflare D1 database binding for an `ewe/Cloudflare` Worker.
    BindD1(D1Bind),
    /// One Cloudflare Worker service binding for an `ewe/Cloudflare` Worker.
    BindService(ServiceBind),
    /// One Cloudflare Email Sending binding for an `ewe/Cloudflare` Worker.
    BindSendEmail(SendEmailBind),
    /// One Durable Object migration for an `ewe/Cloudflare` Worker.
    Migrate(DurableObjectMigrate),
    /// One plain-text variable for an `ewe/Cloudflare` Worker.
    Var {
        /// The variable name.
        key: String,
        /// The variable value.
        value: String,
    },
    /// The relative path of a Cloudflare configuration file inside the build context.
    Config(String),
}

/// The default shell of a `RUN` step.
pub const DEFAULT_SHELL: [&str; 3] = ["/bin/sh", "-e", "-s"];

/// A physical or logical line with its number.
struct LogicalLine {
    /// The number of the first physical line.
    number: u32,
    /// The text with continuations joined.
    text: String,
    /// The body of a here-document, when the line names one.
    heredoc: Option<String>,
}

impl Sandboxfile {
    /// Parses a build file with the default limits.
    ///
    /// # Errors
    /// [`SandboxError::InvalidSpec`] with `field = "sandboxfile"` and a reason
    /// that starts with `line <n>: `.
    pub fn parse(text: &str) -> SandboxResult<Self> {
        Self::parse_with_limits(text, &BuildLimits::default())
    }

    /// Parses a build file with `limits`.
    ///
    /// # Errors
    /// [`SandboxError::InvalidSpec`] with `field = "sandboxfile"` and a reason
    /// that starts with `line <n>: `.
    pub fn parse_with_limits(text: &str, limits: &BuildLimits) -> SandboxResult<Self> {
        if u64::try_from(text.len()).unwrap_or(u64::MAX) > limits.max_file_bytes {
            return Err(invalid(
                1,
                format!(
                    "the build file is larger than {} bytes",
                    limits.max_file_bytes
                ),
            ));
        }
        let lines = logical_lines(text)?;
        let Some((first, rest)) = lines.split_first() else {
            return Err(invalid(1, "the first instruction must be FROM"));
        };
        if limits.max_steps == 0 {
            return Err(invalid(
                first.number,
                format!("the build file has more than {} steps", limits.max_steps),
            ));
        }
        let base = parse_from_line(first)?;
        let mut steps = vec![Step {
            line: first.number,
            kind: StepKind::From(base.clone()),
        }];
        let remaining = match &base {
            BaseRef::Worker(WorkerBase::Ewe(_)) => parse_ewe_cloudflare_recipe(rest, limits)?,
            BaseRef::Worker(WorkerBase::Wrangler(_)) => parse_wrangler_recipe(rest, limits)?,
            BaseRef::Preset(_) => parse_program_recipe(rest, limits)?,
            BaseRef::Alpine(_)
            | BaseRef::Image(_)
            | BaseRef::Docker(_)
            | BaseRef::Oci(_)
            | BaseRef::Tar(_) => parse_container_recipe(rest, limits)?,
        };
        steps.extend(remaining);
        Ok(Self { steps })
    }

    /// Returns the base image declared by the `FROM` instruction.
    #[must_use]
    pub fn base(&self) -> Option<&BaseRef> {
        match self.steps.first().map(|step| &step.kind) {
            Some(StepKind::From(base)) => Some(base),
            _ => None,
        }
    }

    /// Returns the Worker build tool when `FROM` selects a Worker base.
    #[must_use]
    pub fn worker_tool(&self) -> Option<&WorkerBase> {
        match self.base() {
            Some(BaseRef::Worker(tool)) => Some(tool),
            _ => None,
        }
    }

    /// Returns all `ADD` copy operations declared in the build file.
    #[must_use]
    pub fn copies(&self) -> Vec<(&str, &str, Option<u32>)> {
        self.steps
            .iter()
            .filter_map(|step| match &step.kind {
                StepKind::Add {
                    source,
                    destination,
                    mode,
                } => Some((source.as_str(), destination.as_str(), *mode)),
                _ => None,
            })
            .collect()
    }

    /// Extracts the `ewe/Cloudflare` configuration when the recipe declares one.
    #[must_use]
    pub fn ewe_cloudflare_config(&self) -> Option<EweCloudflareConfig> {
        if !matches!(self.worker_tool(), Some(WorkerBase::Ewe(_))) {
            return None;
        }
        let mut inline = EweCloudflareInlineConfig::default();
        let mut has_inline = false;
        for step in &self.steps {
            match &step.kind {
                StepKind::Config(path) => {
                    return Some(EweCloudflareConfig::ConfigFile(PathBuf::from(path)));
                }
                StepKind::Name(name) => {
                    inline.name = Some(name.clone());
                    has_inline = true;
                }
                StepKind::CompatibilityDate(date) => {
                    inline.compatibility_date = Some(date.clone());
                    has_inline = true;
                }
                StepKind::Main(path) => {
                    inline.main = Some(PathBuf::from(path));
                    has_inline = true;
                }
                StepKind::Env { key, value } | StepKind::Var { key, value } => {
                    inline.vars.insert(key.clone(), value.clone());
                    has_inline = true;
                }
                StepKind::BindDo(bind) => {
                    inline.bindings.push(bind.clone());
                    has_inline = true;
                }
                StepKind::BindD1(bind) => {
                    inline.d1_bindings.push(bind.clone());
                    has_inline = true;
                }
                StepKind::BindService(bind) => {
                    inline.service_bindings.push(bind.clone());
                    has_inline = true;
                }
                StepKind::BindSendEmail(bind) => {
                    inline.send_email_bindings.push(bind.clone());
                    has_inline = true;
                }
                StepKind::Migrate(migration) => {
                    inline.migrations.push(migration.clone());
                    has_inline = true;
                }
                _ => {}
            }
        }
        has_inline.then_some(EweCloudflareConfig::Inline(inline))
    }

    /// The canonical text of this build file.
    ///
    /// `parse` of this text gives the same steps (invariant I2).
    #[must_use]
    pub fn print(&self) -> String {
        let mut text = String::new();
        for step in &self.steps {
            text.push_str(&print_step(step));
        }
        text
    }

    /// The canonical text of each step, in order.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.steps.iter().map(print_step).collect()
    }
}

/// The canonical text of one step, with its final line break.
fn print_step(step: &Step) -> String {
    match &step.kind {
        StepKind::From(base) => format!("FROM {}\n", print_base(base)),
        StepKind::Kernel(name) => format!("KERNEL {name}\n"),
        StepKind::Env { key, value } => {
            format!("ENV {key}={}\n", quote_value(value))
        }
        StepKind::Workdir(path) => format!("WORKDIR {}\n", quote_token(path)),
        StepKind::User(user) => format!("USER {}\n", quote_token(user)),
        StepKind::Add {
            source,
            destination,
            mode,
        } => {
            let mode = mode.map_or_else(String::new, |mode| format!("--mode {mode:04o} "));
            format!(
                "ADD {mode}{} {}\n",
                quote_token(source),
                quote_token(destination)
            )
        }
        StepKind::Fetch {
            url,
            sha256,
            destination,
        } => format!(
            "FETCH {url} sha256:{sha256} AS {}\n",
            quote_token(destination)
        ),
        StepKind::Run {
            shell,
            network,
            script,
        } => print_run(shell, *network, script),
        StepKind::Cmd(argv) => {
            let json = serde_json::to_string(argv).unwrap_or_else(|_| "[]".to_string());
            format!("CMD {json}\n")
        }
        StepKind::Expose(port) => format!("EXPOSE {port}\n"),
        StepKind::Name(name) => format!("NAME {name}\n"),
        StepKind::CompatibilityDate(date) => format!("COMPATIBILITY_DATE {date}\n"),
        StepKind::Main(path) => format!("MAIN {}\n", quote_token(path)),
        StepKind::BindDo(bind) => match &bind.script_name {
            Some(script) => format!(
                "BIND DO {} {} {}\n",
                quote_token(&bind.name),
                quote_token(&bind.class_name),
                quote_token(script)
            ),
            None => format!(
                "BIND DO {} {}\n",
                quote_token(&bind.name),
                quote_token(&bind.class_name)
            ),
        },
        StepKind::BindD1(bind) => format!(
            "BIND D1 {} {}\n",
            quote_token(&bind.name),
            quote_token(&bind.database_id)
        ),
        StepKind::BindService(bind) => format!(
            "BIND SERVICE {} {}\n",
            quote_token(&bind.name),
            quote_token(&bind.service)
        ),
        StepKind::BindSendEmail(bind) => {
            let mut line = format!("BIND SEND_EMAIL {}", quote_token(&bind.name));
            if let Some(address) = &bind.destination_address {
                line.push(' ');
                line.push_str(&quote_token(address));
            } else {
                for address in &bind.allowed_destination_addresses {
                    line.push(' ');
                    line.push_str(&quote_token(address));
                }
            }
            line.push('\n');
            line
        }
        StepKind::Migrate(migration) => {
            let kind = match migration.kind {
                MigrationKind::Sqlite => "sqlite",
                MigrationKind::Class => "class",
            };
            let classes = migration
                .classes
                .iter()
                .map(|class_name| quote_token(class_name))
                .collect::<Vec<_>>()
                .join(" ");
            format!("MIGRATE {} {kind} {classes}\n", quote_token(&migration.tag))
        }
        StepKind::Var { key, value } => {
            format!("VAR {key}={}\n", quote_value(value))
        }
        StepKind::Config(path) => format!("CONFIG {}\n", quote_token(path)),
    }
}

/// The canonical text of one base reference.
fn print_base(base: &BaseRef) -> String {
    match base {
        BaseRef::Preset(name) => name.clone(),
        BaseRef::Alpine(version) => format!("alpine:{version}"),
        BaseRef::Image(ImageRef::Tag(tag)) if tag.starts_with("ewe/agent-rpc:") => tag.clone(),
        BaseRef::Image(ImageRef::Tag(tag)) => format!("image:{tag}"),
        BaseRef::Image(ImageRef::Key(key)) => format!("image:{key}"),
        BaseRef::Docker(name) => format!("docker:{name}"),
        BaseRef::Oci(reference) => format!("oci:{reference}"),
        BaseRef::Tar(path) => format!("tar:{}", path.display()),
        BaseRef::Worker(WorkerBase::Ewe(version)) => format!("ewe/Cloudflare:{version}"),
        BaseRef::Worker(WorkerBase::Wrangler(version)) => format!("Cloudflare/wrangler:{version}"),
    }
}

/// The canonical text of one `RUN` step.
///
/// A single-line script stays on the instruction line. A script with a line
/// break goes to a here-document with a terminator that the script does not
/// contain.
fn print_run(shell: &[String], network: NetworkMode, script: &str) -> String {
    let mut head = String::from("RUN");
    if shell != DEFAULT_SHELL {
        head.push_str(" --shell ");
        head.push_str(&quote_token(&shell_join(shell)));
    }
    if network == NetworkMode::Host {
        head.push_str(" --network host");
    }
    if !script.contains('\n') && !script.is_empty() {
        return format!("{head} {script}\n");
    }
    let terminator = heredoc_terminator(script);
    let mut body = script.to_string();
    if !body.is_empty() && !body.ends_with('\n') {
        body.push('\n');
    }
    format!("{head} <<{terminator}\n{body}{terminator}\n")
}

/// A terminator that no line of `script` is equal to.
fn heredoc_terminator(script: &str) -> String {
    let mut word = String::from("EOF");
    while script.lines().any(|line| line == word) {
        word.push('_');
    }
    word
}

/// Splits `text` into logical lines, with continuations and here-documents.
fn logical_lines(text: &str) -> SandboxResult<Vec<LogicalLine>> {
    let mut physical: Vec<(u32, &str)> = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let line = line.strip_suffix('\r').unwrap_or(line);
        physical.push((number, line));
    }
    // `split('\n')` gives one empty last item for text that ends with a line
    // break. It is not a line.
    if text.ends_with('\n') {
        physical.pop();
    }
    let mut lines = Vec::new();
    let mut index = 0;
    while index < physical.len() {
        let (number, first) = physical[index];
        index += 1;
        let mut text = first.to_string();
        while text.ends_with('\\') && index < physical.len() {
            text.pop();
            text.push_str(physical[index].1);
            index += 1;
        }
        let trimmed = text.trim_start_matches(' ');
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (text, heredoc_word) = split_heredoc(&text);
        let mut heredoc = None;
        if let Some(word) = heredoc_word {
            let mut body = String::new();
            let mut closed = false;
            while index < physical.len() {
                let (_, line) = physical[index];
                index += 1;
                if line == word {
                    closed = true;
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            if !closed {
                return Err(invalid(
                    number,
                    format!("the here-document {word} is not ended"),
                ));
            }
            heredoc = Some(body);
        }
        lines.push(LogicalLine {
            number,
            text,
            heredoc,
        });
    }
    Ok(lines)
}

/// Removes a trailing `<<WORD` from `text` and gives it back.
fn split_heredoc(text: &str) -> (String, Option<String>) {
    let trimmed = text.trim_end();
    let Some(start) = trimmed.rfind("<<") else {
        return (text.to_string(), None);
    };
    let word = &trimmed[start + 2..];
    let valid = !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    if !valid {
        return (text.to_string(), None);
    }
    let before = trimmed[..start].trim_end().to_string();
    (before, Some(word.to_string()))
}

/// Parses the first logical line as a `FROM` instruction.
fn parse_from_line(line: &LogicalLine) -> SandboxResult<BaseRef> {
    let (word, rest) = split_word(line.text.as_str());
    if word.is_empty() {
        return Err(invalid(line.number, "the line has no instruction"));
    }
    if !word.eq_ignore_ascii_case("FROM") {
        return Err(invalid(line.number, "the first instruction must be FROM"));
    }
    let value = rest.trim();
    if value.is_empty() {
        return Err(invalid(line.number, "FROM needs a base"));
    }
    parse_base(value, line.number)
}

/// Checks the step count limit before adding another instruction.
fn check_step_limit(parsed_count: usize, line: u32, limits: &BuildLimits) -> SandboxResult<()> {
    if 1 + parsed_count >= limits.max_steps {
        return Err(invalid(
            line,
            format!("the build file has more than {} steps", limits.max_steps),
        ));
    }
    Ok(())
}

/// Tracks mutually exclusive mode while parsing an `ewe/Cloudflare` recipe.
#[derive(Default)]
enum EweCloudflareMode {
    #[default]
    Unset,
    Config,
    Inline {
        seen_name: bool,
        seen_compatibility_date: bool,
        seen_main: bool,
    },
}

impl EweCloudflareMode {
    fn parse_step(&mut self, line: &LogicalLine) -> SandboxResult<StepKind> {
        let (word, rest) = split_word(line.text.as_str());
        if word.is_empty() {
            return Err(invalid(line.number, "the line has no instruction"));
        }
        let upper = word.to_ascii_uppercase();
        match upper.as_str() {
            "FROM" => Err(invalid(
                line.number,
                "the build file has more than one FROM",
            )),
            "EXPOSE" => Err(invalid(
                line.number,
                "a Worker receives requests on its declared route",
            )),
            "CONFIG" => self.parse_config_step(rest, line.number),
            "NAME" => self.parse_name_step(rest, line.number),
            "COMPATIBILITY_DATE" => self.parse_compatibility_date_step(rest, line.number),
            "MAIN" => self.parse_main_step(rest, line.number),
            "BIND" => {
                self.enter_inline("BIND", line.number)?;
                parse_bind(rest, line.number)
            }
            "MIGRATE" => {
                self.enter_inline("MIGRATE", line.number)?;
                parse_migrate(rest, line.number)
            }
            "VAR" => {
                self.enter_inline("VAR", line.number)?;
                parse_var(rest, line.number)
            }
            "ADD" => parse_add(rest, line.number, true),
            "ENV" => {
                self.enter_inline("ENV", line.number)?;
                parse_env(rest, line.number)
            }
            "RUN" => parse_run(rest, line, line.number),
            other => Err(invalid(line.number, format!("unknown instruction {other}"))),
        }
    }

    fn enter_inline(&mut self, directive: &str, line: u32) -> SandboxResult<()> {
        match self {
            Self::Config => Err(invalid(
                line,
                format!("{directive} cannot be combined with CONFIG"),
            )),
            Self::Unset => {
                *self = Self::Inline {
                    seen_name: false,
                    seen_compatibility_date: false,
                    seen_main: false,
                };
                Ok(())
            }
            Self::Inline { .. } => Ok(()),
        }
    }

    fn parse_config_step(&mut self, rest: &str, line: u32) -> SandboxResult<StepKind> {
        match self {
            Self::Config => Err(invalid(line, "the build file has more than one CONFIG")),
            Self::Inline { .. } => Err(invalid(
                line,
                "CONFIG cannot be combined with inline Cloudflare directives",
            )),
            Self::Unset => {
                *self = Self::Config;
                parse_config(rest, line)
            }
        }
    }

    fn parse_name_step(&mut self, rest: &str, line: u32) -> SandboxResult<StepKind> {
        self.enter_inline("NAME", line)?;
        if let Self::Inline { seen_name, .. } = self {
            if *seen_name {
                return Err(invalid(line, "the build file has more than one NAME"));
            }
            *seen_name = true;
        }
        parse_name(rest, line)
    }

    fn parse_compatibility_date_step(&mut self, rest: &str, line: u32) -> SandboxResult<StepKind> {
        self.enter_inline("COMPATIBILITY_DATE", line)?;
        if let Self::Inline {
            seen_compatibility_date,
            ..
        } = self
        {
            if *seen_compatibility_date {
                return Err(invalid(
                    line,
                    "the build file has more than one COMPATIBILITY_DATE",
                ));
            }
            *seen_compatibility_date = true;
        }
        parse_compatibility_date(rest, line)
    }

    fn parse_main_step(&mut self, rest: &str, line: u32) -> SandboxResult<StepKind> {
        self.enter_inline("MAIN", line)?;
        if let Self::Inline { seen_main, .. } = self {
            if *seen_main {
                return Err(invalid(line, "the build file has more than one MAIN"));
            }
            *seen_main = true;
        }
        parse_main(rest, line)
    }
}

/// Parses instructions for a `FROM ewe/Cloudflare:<version>` recipe.
fn parse_ewe_cloudflare_recipe(
    lines: &[LogicalLine],
    limits: &BuildLimits,
) -> SandboxResult<Vec<Step>> {
    let mut mode = EweCloudflareMode::default();
    let mut steps = Vec::with_capacity(lines.len());
    for line in lines {
        check_step_limit(steps.len(), line.number, limits)?;
        let kind = mode.parse_step(line)?;
        steps.push(Step {
            line: line.number,
            kind,
        });
    }
    Ok(steps)
}

/// Parses instructions for a `FROM Cloudflare/wrangler:<version>` recipe.
fn parse_wrangler_recipe(lines: &[LogicalLine], limits: &BuildLimits) -> SandboxResult<Vec<Step>> {
    let mut steps = Vec::with_capacity(lines.len());
    for line in lines {
        check_step_limit(steps.len(), line.number, limits)?;
        let (word, rest) = split_word(line.text.as_str());
        if word.is_empty() {
            return Err(invalid(line.number, "the line has no instruction"));
        }
        let upper = word.to_ascii_uppercase();
        let kind = match upper.as_str() {
            "FROM" => {
                return Err(invalid(
                    line.number,
                    "the build file has more than one FROM",
                ));
            }
            "EXPOSE" => {
                return Err(invalid(
                    line.number,
                    "a Worker receives requests on its declared route",
                ));
            }
            "CONFIG" | "NAME" | "COMPATIBILITY_DATE" | "MAIN" | "BIND" | "MIGRATE" | "VAR" => {
                return Err(invalid(
                    line.number,
                    format!("{upper} is only valid with FROM ewe/Cloudflare:<version>"),
                ));
            }
            "ADD" => parse_add(rest, line.number, true)?,
            "ENV" => parse_env(rest, line.number)?,
            "RUN" => parse_run(rest, line, line.number)?,
            other => {
                return Err(invalid(line.number, format!("unknown instruction {other}")));
            }
        };
        steps.push(Step {
            line: line.number,
            kind,
        });
    }
    Ok(steps)
}

/// Parses instructions for a container base (`alpine`, `image`, `docker`, `oci`, `tar`).
fn parse_container_recipe(lines: &[LogicalLine], limits: &BuildLimits) -> SandboxResult<Vec<Step>> {
    parse_image_or_program_recipe(lines, limits)
}

/// Parses instructions for a versioned program preset (`FROM ewe/<program>:<version>`).
fn parse_program_recipe(lines: &[LogicalLine], limits: &BuildLimits) -> SandboxResult<Vec<Step>> {
    parse_image_or_program_recipe(lines, limits)
}

/// Parses instructions shared by container and program recipes.
fn parse_image_or_program_recipe(
    lines: &[LogicalLine],
    limits: &BuildLimits,
) -> SandboxResult<Vec<Step>> {
    let mut steps = Vec::with_capacity(lines.len());
    let mut seen_cmd = false;
    let mut seen_kernel = false;
    for line in lines {
        check_step_limit(steps.len(), line.number, limits)?;
        let (word, rest) = split_word(line.text.as_str());
        if word.is_empty() {
            return Err(invalid(line.number, "the line has no instruction"));
        }
        let upper = word.to_ascii_uppercase();
        let kind = match upper.as_str() {
            "FROM" => {
                return Err(invalid(
                    line.number,
                    "the build file has more than one FROM",
                ));
            }
            "CONFIG" | "NAME" | "COMPATIBILITY_DATE" | "MAIN" | "BIND" | "MIGRATE" | "VAR" => {
                return Err(invalid(
                    line.number,
                    format!("{upper} is only valid with FROM ewe/Cloudflare:<version>"),
                ));
            }
            "KERNEL" => {
                if seen_kernel {
                    return Err(invalid(
                        line.number,
                        "the build file has more than one KERNEL",
                    ));
                }
                seen_kernel = true;
                parse_kernel(rest, line.number)?
            }
            "ENV" => parse_env(rest, line.number)?,
            "WORKDIR" => parse_workdir(rest, line.number)?,
            "USER" => parse_user(rest, line.number)?,
            "ADD" => parse_add(rest, line.number, false)?,
            "FETCH" => parse_fetch(rest, line.number)?,
            "RUN" => parse_run(rest, line, line.number)?,
            "EXPOSE" => parse_expose(rest, line.number)?,
            "CMD" => {
                if seen_cmd {
                    return Err(invalid(line.number, "the build file has more than one CMD"));
                }
                seen_cmd = true;
                parse_cmd(rest, line.number)?
            }
            other => {
                return Err(invalid(line.number, format!("unknown instruction {other}")));
            }
        };
        steps.push(Step {
            line: line.number,
            kind,
        });
    }
    Ok(steps)
}

/// Parses a `KERNEL` instruction.
fn parse_kernel(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let value = rest.trim();
    if value.is_empty() {
        return Err(invalid(line, "KERNEL needs a name"));
    }
    if value.split_whitespace().count() != 1 {
        return Err(invalid(line, "KERNEL takes one name"));
    }
    Ok(StepKind::Kernel(value.to_string()))
}

/// Parses a `WORKDIR` instruction.
fn parse_workdir(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let value = rest.trim();
    if value.is_empty() {
        return Err(invalid(line, "WORKDIR needs a path"));
    }
    if !Path::new(value).is_absolute() {
        return Err(invalid(line, "the WORKDIR path is not absolute"));
    }
    Ok(StepKind::Workdir(value.to_string()))
}

/// Parses a `USER` instruction.
fn parse_user(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let value = rest.trim();
    if value.is_empty() {
        return Err(invalid(line, "USER needs a user"));
    }
    if value.split_whitespace().count() != 1 {
        return Err(invalid(line, "USER takes one user"));
    }
    Ok(StepKind::User(value.to_string()))
}

/// Parses an `EXPOSE` instruction.
fn parse_expose(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let value = rest.trim();
    let value = value.strip_suffix("/tcp").unwrap_or(value);
    let port = value
        .parse()
        .map_err(|_| invalid(line, "EXPOSE needs one TCP port from 1 to 65535"))?;
    Ok(StepKind::Expose(port))
}

/// Parses a `CMD` instruction.
fn parse_cmd(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let value = rest.trim();
    if value.is_empty() {
        return Err(invalid(line, "CMD needs a JSON array of strings"));
    }
    let argv: Vec<String> = serde_json::from_str(value)
        .map_err(|_| invalid(line, "CMD needs a JSON array of strings"))?;
    if argv.is_empty() {
        return Err(invalid(
            line,
            "CMD needs a JSON array with at least one element",
        ));
    }
    Ok(StepKind::Cmd(argv))
}

/// Checks that `value` is a valid Cloudflare Worker script name.
pub(crate) fn is_valid_worker_script_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.starts_with("ewe-ph-")
        && !value.starts_with("ewe-wl-")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Parses a `NAME <script-name>` instruction.
fn parse_name(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(name) = words.next() else {
        return Err(invalid(line, "NAME needs a Worker script name"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "NAME takes one Worker script name"));
    }
    if name.starts_with("ewe-ph-") || name.starts_with("ewe-wl-") {
        return Err(invalid(
            line,
            "NAME cannot use reserved platform prefixes ewe-ph- or ewe-wl-",
        ));
    }
    if !is_valid_worker_script_name(&name) {
        return Err(invalid(
            line,
            "NAME must use 1 to 63 lowercase letters, digits, or hyphens without outer hyphens",
        ));
    }
    Ok(StepKind::Name(name))
}

/// Parses a `COMPATIBILITY_DATE <YYYY-MM-DD>` instruction.
fn parse_compatibility_date(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(date) = words.next() else {
        return Err(invalid(line, "COMPATIBILITY_DATE needs a YYYY-MM-DD date"));
    };
    if words.next().is_some() {
        return Err(invalid(
            line,
            "COMPATIBILITY_DATE takes one YYYY-MM-DD date",
        ));
    }
    if !is_valid_iso_date(&date) {
        return Err(invalid(
            line,
            "COMPATIBILITY_DATE must use YYYY-MM-DD format",
        ));
    }
    Ok(StepKind::CompatibilityDate(date))
}

/// Checks that `value` matches `YYYY-MM-DD` with valid month and day ranges.
fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let year = &value[0..4];
    let month = &value[5..7];
    let day = &value[8..10];
    if !year.bytes().all(|b| b.is_ascii_digit())
        || !month.bytes().all(|b| b.is_ascii_digit())
        || !day.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let Ok(month) = month.parse::<u8>() else {
        return false;
    };
    let Ok(day) = day.parse::<u8>() else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Parses a `MAIN <relative-path>` instruction.
fn parse_main(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(path) = words.next() else {
        return Err(invalid(line, "MAIN needs a relative path"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "MAIN takes one relative path"));
    }
    if Path::new(&path).is_absolute() || !is_build_path(&path) {
        return Err(invalid(
            line,
            "the MAIN path must stay relative to the build context",
        ));
    }
    Ok(StepKind::Main(path))
}

/// Parses a `CONFIG <relative-path>` instruction.
fn parse_config(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(path) = words.next() else {
        return Err(invalid(line, "CONFIG needs a relative path"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "CONFIG takes one relative path"));
    }
    if Path::new(&path).is_absolute() || !is_build_path(&path) {
        return Err(invalid(
            line,
            "the CONFIG path must stay relative to the build context",
        ));
    }
    Ok(StepKind::Config(path))
}

/// Parses a `BIND DO`, `BIND D1`, `BIND SERVICE`, or `BIND SEND_EMAIL` instruction.
fn parse_bind(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(kind) = words.next() else {
        return Err(invalid(
            line,
            "BIND needs DO <binding_name> <class_name> [script_name], D1 <binding_name> <database_id>, SERVICE <binding_name> <service>, or SEND_EMAIL <binding_name> [destination_address ...]",
        ));
    };
    if kind.eq_ignore_ascii_case("DO") {
        return parse_bind_do(&mut words, line);
    }
    if kind.eq_ignore_ascii_case("D1") {
        return parse_bind_d1(&mut words, line);
    }
    if kind.eq_ignore_ascii_case("SERVICE") {
        return parse_bind_service(&mut words, line);
    }
    if kind.eq_ignore_ascii_case("SEND_EMAIL") {
        return parse_bind_send_email(&mut words, line);
    }
    Err(invalid(
        line,
        "BIND only supports DO, D1, SERVICE, or SEND_EMAIL",
    ))
}

fn parse_bind_do(words: &mut Words<'_>, line: u32) -> SandboxResult<StepKind> {
    let Some(name) = words.next() else {
        return Err(invalid(
            line,
            "BIND DO needs <binding_name> <class_name> [script_name]",
        ));
    };
    let Some(class_name) = words.next() else {
        return Err(invalid(
            line,
            "BIND DO needs <binding_name> <class_name> [script_name]",
        ));
    };
    let script_name = words.next();
    if words.next().is_some() {
        return Err(invalid(
            line,
            "BIND DO takes <binding_name> <class_name> [script_name]",
        ));
    }
    if name.is_empty() || class_name.is_empty() {
        return Err(invalid(
            line,
            "BIND DO requires non-empty binding and class names",
        ));
    }
    if script_name.as_deref().is_some_and(str::is_empty) {
        return Err(invalid(line, "the BIND DO script name is empty"));
    }
    Ok(StepKind::BindDo(DurableObjectBind {
        name,
        class_name,
        script_name,
    }))
}

fn parse_bind_d1(words: &mut Words<'_>, line: u32) -> SandboxResult<StepKind> {
    let Some(name) = words.next() else {
        return Err(invalid(line, "BIND D1 needs <binding_name> <database_id>"));
    };
    let Some(database_id) = words.next() else {
        return Err(invalid(line, "BIND D1 needs <binding_name> <database_id>"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "BIND D1 takes <binding_name> <database_id>"));
    }
    if name.trim().is_empty() || database_id.trim().is_empty() {
        return Err(invalid(
            line,
            "BIND D1 requires non-empty binding and database identifier values",
        ));
    }
    Ok(StepKind::BindD1(D1Bind { name, database_id }))
}

fn parse_bind_service(words: &mut Words<'_>, line: u32) -> SandboxResult<StepKind> {
    let Some(name) = words.next() else {
        return Err(invalid(
            line,
            "BIND SERVICE needs <binding_name> <service>",
        ));
    };
    let Some(service) = words.next() else {
        return Err(invalid(
            line,
            "BIND SERVICE needs <binding_name> <service>",
        ));
    };
    if words.next().is_some() {
        return Err(invalid(
            line,
            "BIND SERVICE takes <binding_name> <service>",
        ));
    }
    if name.trim().is_empty() || service.trim().is_empty() {
        return Err(invalid(
            line,
            "BIND SERVICE requires non-empty binding and service names",
        ));
    }
    Ok(StepKind::BindService(ServiceBind { name, service }))
}

fn parse_bind_send_email(words: &mut Words<'_>, line: u32) -> SandboxResult<StepKind> {
    let Some(name) = words.next() else {
        return Err(invalid(
            line,
            "BIND SEND_EMAIL needs <binding_name> [destination_address ...]",
        ));
    };
    if name.trim().is_empty() {
        return Err(invalid(
            line,
            "BIND SEND_EMAIL requires a non-empty binding name",
        ));
    }
    let mut addresses = Vec::new();
    while let Some(address) = words.next() {
        if address.trim().is_empty() {
            return Err(invalid(
                line,
                "the BIND SEND_EMAIL destination address is empty",
            ));
        }
        addresses.push(address);
    }
    let (destination_address, allowed_destination_addresses) = match addresses.len() {
        0 => (None, Vec::new()),
        1 => (addresses.into_iter().next(), Vec::new()),
        _ => (None, addresses),
    };
    Ok(StepKind::BindSendEmail(SendEmailBind {
        name,
        destination_address,
        allowed_destination_addresses,
    }))
}

/// Parses a `MIGRATE <tag> <sqlite|class> <class_name> [class_name ...]` instruction.
fn parse_migrate(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(tag) = words.next() else {
        return Err(invalid(
            line,
            "MIGRATE needs <tag> <sqlite|class> <class_name> [class_name ...]",
        ));
    };
    let Some(kind_word) = words.next() else {
        return Err(invalid(
            line,
            "MIGRATE needs <tag> <sqlite|class> <class_name> [class_name ...]",
        ));
    };
    let kind = match kind_word.to_ascii_lowercase().as_str() {
        "sqlite" => MigrationKind::Sqlite,
        "class" => MigrationKind::Class,
        _ => {
            return Err(invalid(line, "MIGRATE kind must be sqlite or class"));
        }
    };
    let mut classes = Vec::new();
    while let Some(class_name) = words.next() {
        if class_name.is_empty() {
            return Err(invalid(line, "the MIGRATE class name is empty"));
        }
        classes.push(class_name);
    }
    if tag.is_empty() || classes.is_empty() {
        return Err(invalid(
            line,
            "MIGRATE needs a tag and at least one class name",
        ));
    }
    Ok(StepKind::Migrate(DurableObjectMigrate {
        tag,
        kind,
        classes,
    }))
}

/// Parses a `FROM` base.
fn parse_base(value: &str, line: u32) -> SandboxResult<BaseRef> {
    if value.starts_with("ewe/") && !value.starts_with("ewe/Cloudflare:") {
        foundation_sandbox_release::preset::PresetReference::versioned_base(value)
            .ok_or_else(|| invalid(line, "the release base requires an exact version"))?;
        if value.starts_with("ewe/agent-rpc:") {
            return Ok(BaseRef::Image(ImageRef::Tag(value.to_string())));
        }
        return Ok(BaseRef::Preset(value.to_string()));
    }
    if let Some(version) = value.strip_prefix("ewe/Cloudflare:") {
        return Ok(BaseRef::Worker(WorkerBase::Ewe(worker_version(
            version, line,
        )?)));
    }
    if let Some(version) = value.strip_prefix("Cloudflare/wrangler:") {
        return Ok(BaseRef::Worker(WorkerBase::Wrangler(worker_version(
            version, line,
        )?)));
    }
    if let Some(version) = value.strip_prefix("alpine:") {
        if version.is_empty() {
            return Err(invalid(line, "the Alpine version is empty"));
        }
        return Ok(BaseRef::Alpine(version.to_string()));
    }
    if let Some(name) = value.strip_prefix("image:") {
        if name.is_empty() {
            return Err(invalid(line, "the image reference is empty"));
        }
        let reference = if name.len() == 32 && name.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            ImageRef::Key(name.to_string())
        } else {
            ImageRef::Tag(name.to_string())
        };
        return Ok(BaseRef::Image(reference));
    }
    if let Some(name) = value.strip_prefix("docker:") {
        if name.is_empty() {
            return Err(invalid(line, "the Docker image name is empty"));
        }
        return Ok(BaseRef::Docker(name.to_string()));
    }
    if let Some(path) = value.strip_prefix("tar:") {
        if path.is_empty() {
            return Err(invalid(line, "the tar path is empty"));
        }
        return Ok(BaseRef::Tar(PathBuf::from(path)));
    }
    if let Some(reference) = value.strip_prefix("oci:") {
        if reference.is_empty() {
            return Err(invalid(line, "the registry reference is empty"));
        }
        crate::shared::image_reference::OciReference::parse(reference)
            .map_err(|_| invalid(line, "the registry reference is not valid"))?;
        return Ok(BaseRef::Oci(reference.to_string()));
    }
    Err(invalid(
        line,
        "FROM needs an Alpine, image, Docker, tar, registry, or pinned Worker base",
    ))
}

/// Read a stable tool version in major, minor, and patch form.
fn worker_version(version: &str, line: u32) -> SandboxResult<String> {
    let mut parts = version.split('.');
    let valid = (0..3).all(|_| {
        parts.next().is_some_and(|part| {
            (part == "0" || !part.starts_with('0'))
                && part.parse::<u64>().is_ok()
                && part.bytes().all(|byte| byte.is_ascii_digit())
        })
    });
    if !valid || parts.next().is_some() {
        return Err(invalid(
            line,
            "the Worker tool needs an exact major.minor.patch version",
        ));
    }
    Ok(version.to_string())
}

/// Parses an `ENV` instruction.
fn parse_env(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let Some((key, value)) = rest.trim_start().split_once('=') else {
        return Err(invalid(line, "ENV needs KEY=value"));
    };
    if key.is_empty() {
        return Err(invalid(line, "the ENV key is empty"));
    }
    if key.contains(char::is_whitespace) {
        return Err(invalid(line, "the ENV key contains a space"));
    }
    let value = unquote_value(value.trim_end(), line)?;
    Ok(StepKind::Env {
        key: key.to_string(),
        value,
    })
}

/// Parses a `VAR` instruction in `KEY=value` or `KEY value` form.
fn parse_var(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let trimmed = rest.trim_start();
    if trimmed.is_empty() {
        return Err(invalid(line, "VAR needs KEY=value or KEY value"));
    }
    let eq_pos = trimmed.find('=');
    let ws_pos = trimmed.find(char::is_whitespace);
    let (key, raw_value) = match (eq_pos, ws_pos) {
        (Some(eq), None) => (&trimmed[..eq], trimmed[eq + 1..].trim_end()),
        (Some(eq), Some(ws)) if eq < ws => (&trimmed[..eq], trimmed[eq + 1..].trim_end()),
        (_, Some(ws)) => {
            let value = trimmed[ws..].trim();
            if value.is_empty() {
                return Err(invalid(line, "VAR needs KEY=value or KEY value"));
            }
            (&trimmed[..ws], value)
        }
        (None, None) => {
            return Err(invalid(line, "VAR needs KEY=value or KEY value"));
        }
    };
    if key.is_empty() {
        return Err(invalid(line, "the VAR key is empty"));
    }
    if key.contains(char::is_whitespace) {
        return Err(invalid(line, "the VAR key contains a space"));
    }
    let value = unquote_value(raw_value, line)?;
    Ok(StepKind::Var {
        key: key.to_string(),
        value,
    })
}

/// Parses an `ADD` instruction.
fn parse_add(rest: &str, line: u32, worker_build: bool) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let mut mode = None;
    if words.peek() == Some("--mode") {
        words.next();
        let Some(value) = words.next() else {
            return Err(invalid(line, "ADD --mode needs an octal mode"));
        };
        mode = Some(parse_mode(&value, line)?);
    }
    let Some(source) = words.next() else {
        return Err(invalid(line, "ADD needs a source and a destination"));
    };
    let Some(destination) = words.next() else {
        return Err(invalid(line, "ADD needs a source and a destination"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "ADD takes a source and a destination"));
    }
    if Path::new(&source).is_absolute() {
        return Err(invalid(
            line,
            "the ADD source must be relative to the build context",
        ));
    }
    if worker_build {
        if !is_build_path(&source) || !is_build_path(&destination) {
            return Err(invalid(
                line,
                "the Worker ADD paths must stay within the build context",
            ));
        }
    } else if !Path::new(&destination).is_absolute() {
        return Err(invalid(line, "the ADD destination is not absolute"));
    }
    Ok(StepKind::Add {
        source,
        destination,
        mode,
    })
}

/// Check that a path names a location under the build directory.
fn is_build_path(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path).components().all(|part| {
            matches!(
                part,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

/// Parses one octal file mode.
fn parse_mode(value: &str, line: u32) -> SandboxResult<u32> {
    let digits = value.strip_prefix("0o").unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|byte| (b'0'..=b'7').contains(&byte)) {
        return Err(invalid(line, "the ADD mode is not an octal number"));
    }
    let mode = u32::from_str_radix(digits, 8)
        .map_err(|_| invalid(line, "the ADD mode is not an octal number"))?;
    if mode > 0o7777 {
        return Err(invalid(line, "the ADD mode is larger than 07777"));
    }
    Ok(mode)
}

/// Parses a `FETCH` instruction.
fn parse_fetch(rest: &str, line: u32) -> SandboxResult<StepKind> {
    let mut words = Words::new(rest);
    let Some(url) = words.next() else {
        return Err(invalid(
            line,
            "FETCH needs a URL, a sha256: hash and AS <destination>",
        ));
    };
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(invalid(
            line,
            "the FETCH address is not http:// or https://",
        ));
    }
    let Some(hash) = words.next() else {
        return Err(invalid(
            line,
            "FETCH needs a URL, a sha256: hash and AS <destination>",
        ));
    };
    let Some(sha256) = hash.strip_prefix("sha256:") else {
        return Err(invalid(line, "the FETCH hash starts with sha256:"));
    };
    if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid(
            line,
            "the FETCH hash is not 64 hexadecimal characters",
        ));
    }
    let Some(phrase) = words.next() else {
        return Err(invalid(
            line,
            "FETCH needs a URL, a sha256: hash and AS <destination>",
        ));
    };
    if phrase != "AS" {
        return Err(invalid(line, "FETCH needs AS before the destination"));
    }
    let Some(destination) = words.next() else {
        return Err(invalid(line, "FETCH needs a destination after AS"));
    };
    if words.next().is_some() {
        return Err(invalid(line, "FETCH takes one destination"));
    }
    if !Path::new(&destination).is_absolute() {
        return Err(invalid(line, "the FETCH destination is not absolute"));
    }
    Ok(StepKind::Fetch {
        url,
        sha256: sha256.to_ascii_lowercase(),
        destination,
    })
}

/// Parses a `RUN` instruction, with or without a here-document.
fn parse_run(rest: &str, line: &LogicalLine, number: u32) -> SandboxResult<StepKind> {
    let mut shell = DEFAULT_SHELL.map(str::to_string).to_vec();
    let mut network = NetworkMode::None;
    let mut words = Words::new(rest);
    while let Some(word) = words.peek() {
        match word {
            "--shell" => {
                words.next();
                let Some(value) = words.next() else {
                    return Err(invalid(number, "RUN --shell needs a program"));
                };
                let program = shell_split(&value);
                if program.is_empty() {
                    return Err(invalid(number, "the RUN shell is empty"));
                }
                shell = program;
            }
            "--network" => {
                words.next();
                let Some(value) = words.next() else {
                    return Err(invalid(number, "RUN --network needs none or host"));
                };
                network = parse_network(&value, number)?;
            }
            _ => break,
        }
    }
    let text = words.remaining().trim().to_string();
    if let Some(script) = &line.heredoc {
        if !text.is_empty() {
            return Err(invalid(
                number,
                "RUN has a here-document and text on the instruction line",
            ));
        }
        return Ok(StepKind::Run {
            shell,
            network,
            script: script.clone(),
        });
    }
    if text.is_empty() {
        return Err(invalid(number, "RUN needs a program or a here-document"));
    }
    Ok(StepKind::Run {
        shell,
        network,
        script: text,
    })
}

/// Parses one network mode.
fn parse_network(value: &str, line: u32) -> SandboxResult<NetworkMode> {
    match value {
        "none" => Ok(NetworkMode::None),
        "host" => Ok(NetworkMode::Host),
        _ => Err(invalid(line, "the RUN network is none or host")),
    }
}

/// The text of a step that failed to parse.
fn invalid(line: u32, reason: impl std::fmt::Display) -> ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "sandboxfile".to_string(),
        reason: format!("line {line}: {reason}"),
    }
    .into()
}

/// Splits the instruction word from the rest of the line.
fn split_word(text: &str) -> (&str, &str) {
    let text = text.trim_start_matches(' ');
    match text.find(|character: char| character.is_whitespace()) {
        Some(index) => (&text[..index], text[index..].trim_start()),
        None => (text, ""),
    }
}

/// A word reader that removes surrounding double quotes and backslash
/// escapes.
struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            rest: text.trim_start(),
        }
    }

    fn peek(&self) -> Option<&'a str> {
        let rest = self.rest.trim_start();
        if rest.is_empty() {
            return None;
        }
        if let Some(inner) = rest.strip_prefix('"') {
            let end = inner.find('"')?;
            return Some(&inner[..end]);
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        Some(&rest[..end])
    }

    fn next(&mut self) -> Option<String> {
        let rest = self.rest.trim_start();
        if rest.is_empty() {
            self.rest = "";
            return None;
        }
        if let Some(inner) = rest.strip_prefix('"') {
            let end = inner.find('"')?;
            let value = unescape(&inner[..end]);
            self.rest = &inner[end + 1..];
            return Some(value);
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let value = rest[..end].to_string();
        self.rest = &rest[end..];
        Some(value)
    }

    fn remaining(&self) -> &'a str {
        self.rest
    }
}

/// Removes the surrounding double quotes of an `ENV` or `VAR` value and its escapes.
fn unquote_value(value: &str, line: u32) -> SandboxResult<String> {
    if value.contains(['\n', '\r']) {
        return Err(invalid(line, "the value cannot contain line breaks"));
    }
    let Some(rest) = value.strip_prefix('"') else {
        return Ok(value.to_string());
    };
    let mut out = String::with_capacity(rest.len());
    let mut characters = rest.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => {
                let Some(next) = characters.next() else {
                    return Err(invalid(line, "unterminated escape in quoted value"));
                };
                out.push(next);
            }
            '"' => {
                if characters.next().is_some() {
                    return Err(invalid(line, "unexpected text after closing quote"));
                }
                return Ok(out);
            }
            other => out.push(other),
        }
    }
    Err(invalid(line, "unterminated quoted value"))
}

/// Resolves the backslash escapes of a quoted value.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut characters = value.chars();
    while let Some(character) = characters.next() {
        if character == '\\' {
            if let Some(next) = characters.next() {
                out.push(next);
                continue;
            }
        }
        out.push(character);
    }
    out
}

/// The canonical `ENV` or `VAR` value: quoted only when it needs quotes.
fn quote_value(value: &str) -> String {
    let needs_quotes = value.is_empty()
        || value.trim() != value
        || value.chars().any(|character| {
            character.is_whitespace() || matches!(character, '"' | '\\' | '#' | '\n' | '\r')
        });
    if needs_quotes {
        quote_token(value)
    } else {
        value.to_string()
    }
}

/// One token with quotes and escapes when the text needs them.
fn quote_token(value: &str) -> String {
    let safe = !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(
                    character,
                    '-' | '_' | '.' | '/' | ':' | '=' | '+' | ',' | '@' | '%'
                )
        });
    if safe {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        if matches!(character, '"' | '\\') {
            out.push('\\');
        }
        out.push(character);
    }
    out.push('"');
    out
}

/// Joins an argument vector into one command line that [`shell_split`] reads
/// back.
fn shell_join(argv: &[String]) -> String {
    argv.iter()
        .map(|word| quote_token(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Splits one command line into an argument vector.
///
/// Double quotes group words, and a backslash escapes the next character.
fn shell_split(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut started = false;
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        match character {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            '\\' if quoted => {
                if let Some(next) = characters.next() {
                    word.push(next);
                }
                started = true;
            }
            character if character.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            character => {
                word.push(character);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    words
}
