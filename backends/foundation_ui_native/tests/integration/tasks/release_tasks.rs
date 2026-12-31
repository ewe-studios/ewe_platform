//! Exercise publication with local artifacts and a registry double.
use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, NativeProcess, OutputStream, ProcessCommand, ProcessConfig, TaskEnv, TaskError,
    TaskOutput, TaskProcess, TaskResult, TaskRunner, TaskSet,
};
use foundation_ui_native::tasks::{self, NativeBuildEnv};
use futures_util::future::BoxFuture;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
};
use zip::{write::SimpleFileOptions, ZipWriter};

const SIGNER: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
const ID: &str = "46a8097f-a23d-4974-a0c7-c935abf36660";
const REVISION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[derive(clap::Args)]
struct SwiftCandidateArgs {}

#[foundation_core::valtron::valtron_test]
async fn swift_candidate_replaces_the_published_archive_only_in_staged_source() {
    const PUBLISHED_URL: &str = "https://github.com/ewe-studios/ewe_platform/releases/download/native-ui-v0.1.2/EweCoreFFI.xcframework.zip";
    const PUBLISHED_DIGEST: &str =
        "b67a81a5f89f6f5d35bb2a8fd10856147ad34597cec042278e0e6fd9ccd5e132";
    const CANDIDATE_URL: &str = "https://github.com/ewe-studios/ewe_platform/releases/download/native-ui-v0.1.5/EweCoreFFI.xcframework.zip";
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().to_path_buf();
    let manifest =
        format!("binaryTarget(url: \"{PUBLISHED_URL}\", checksum: \"{PUBLISHED_DIGEST}\")\n");
    fs::write(root.join("Package.swift"), &manifest).unwrap();
    fs::create_dir(root.join("release")).unwrap();
    fs::write(
        root.join("release/native-ui.toml"),
        r#"
version = "0.1.2"
candidate_version = "0.1.5"
repository = "ewe-studios/ewe_platform"
apple_archive = "EweCoreFFI.xcframework.zip"
maven_group = "io.github.ewe-studios"
maven_modules = []
android_targets = []
swift_product = "EweUI"
"#,
    )
    .unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--quiet"]);
    git(&["add", "Package.swift", "release/native-ui.toml"]);
    git(&[
        "-c",
        "user.name=Native Fixture",
        "-c",
        "user.email=native-fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "--quiet",
        "-m",
        "Add the published manifest fixture",
    ]);
    let source = git(&["rev-parse", "HEAD"]);
    let ctx = Ctx::host();
    ctx.store(NativeBuildEnv::new(root.clone()));
    ctx.store(TaskEnv {
        process: Arc::new(NativeProcess::new(ProcessConfig::default())),
        output: Arc::new(Quiet),
        cancellation: Cancellation::new(),
    });
    let checkout = root.clone();
    let original = manifest.clone();
    let mut tasks = TaskSet::new("fixture").with_namespace("fixture");
    tasks
        .add(
            "swift",
            "Check candidate manifest",
            move |task, _: SwiftCandidateArgs| {
                let (root, source, manifest) = (checkout.clone(), source.clone(), original.clone());
                async move {
                    let published = tasks::swift::release(
                        &task,
                        &root,
                        &source,
                        PUBLISHED_URL,
                        PUBLISHED_DIGEST,
                    )
                    .await?;
                    assert_eq!(published, (source.clone(), manifest));
                    let digest = "ab".repeat(32);
                    let (revision, candidate) =
                        tasks::swift::release(&task, &root, &source, CANDIDATE_URL, &digest)
                            .await?;
                    assert_ne!(revision, source);
                    assert_eq!(
                        candidate,
                        format!("binaryTarget(url: \"{CANDIDATE_URL}\", checksum: \"{digest}\")\n")
                    );
                    Ok(())
                }
            },
        )
        .unwrap();
    let mut runner = TaskRunner::new(
        ctx,
        ["fixture", "task", "run", "fixture:swift"]
            .into_iter()
            .map(Into::into)
            .collect(),
    );
    runner.register(tasks).unwrap();
    runner.run().await.unwrap();
    assert_eq!(
        fs::read_to_string(root.join("Package.swift")).unwrap(),
        manifest
    );
    assert_eq!(git(&["tag", "--list"]), "");
    assert_eq!(git(&["status", "--porcelain"]), "");
}

#[derive(Default)]
struct Quiet;
impl TaskOutput for Quiet {
    fn write<'a>(&'a self, _: OutputStream, _: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}
#[derive(Default, PartialEq, Eq)]
enum DraftLookup {
    #[default]
    Visible,
    Hidden,
    Absent,
    Denied,
}

#[derive(Default)]
struct Remote {
    assets: BTreeMap<String, String>,
    states: VecDeque<String>,
    operations: Vec<String>,
    receipt: Value,
    signer: String,
    /// The number of product signatures the publisher verified.
    verifications: usize,
    ambiguous: bool,
    changed_tag: bool,
    draft: DraftLookup,
}
impl Remote {
    fn release(&self) -> Value {
        let assets = self
            .assets
            .iter()
            .map(|(name, digest)| json!({"name": name, "digest": digest}));
        json!({"draft": true, "assets": assets.collect::<Vec<_>>()})
    }

    fn lookup(&self, route: &str) -> (String, TaskResult) {
        let (status, object, result) = if route.contains("git/ref/tags/") {
            let revision = if self.changed_tag {
                "changed"
            } else {
                REVISION
            };
            ("200 OK", json!({"type": "commit", "sha": revision}), Ok(()))
        } else if route.contains("git/commits/") {
            ("200 OK", json!({"sha": REVISION}), Ok(()))
        } else if route.contains("releases/tags/") {
            let status = match self.draft {
                DraftLookup::Visible => "200 OK",
                DraftLookup::Hidden | DraftLookup::Absent => "404 Not Found",
                DraftLookup::Denied => "403 Forbidden",
            };
            if self.draft == DraftLookup::Visible {
                (status, self.release(), Ok(()))
            } else {
                (
                    status,
                    json!({}),
                    Err(TaskError::Exit {
                        program: "gh".into(),
                        code: 1,
                    }),
                )
            }
        } else {
            panic!("Unknown GitHub lookup {route}")
        };
        (
            format!("HTTP/2.0 {status}\r\nX-Test: local\r\n\r\n{object}\n"),
            result,
        )
    }

    fn central(&mut self, operation: &str) -> Result<String, TaskError> {
        self.operations.push(operation.into());
        if operation.starts_with("status?") {
            let state = self.states.pop_front().expect("Unexpected poll");
            Ok(
                json!({"deploymentName": self.receipt["name"], "deploymentState": state})
                    .to_string(),
            )
        } else if operation.starts_with("upload?") {
            if self.ambiguous {
                return Err(TaskError::operation("Response interrupted"));
            }
            Ok(ID.into())
        } else if operation == format!("deployment/{ID}") {
            Ok(String::new())
        } else {
            panic!("Unexpected Central request")
        }
    }
}

#[derive(Default)]
struct Registry(Mutex<Remote>);
impl TaskProcess for Registry {
    fn run(
        &self,
        cmd: ProcessCommand,
        out: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            let args = cmd
                .args
                .iter()
                .map(|s| s.to_str().unwrap())
                .collect::<Vec<_>>();
            assert!(args.iter().all(|s| !s.contains("dGVzdDpwYXNz")));
            let mut exit = Ok(());
            let response = {
                let mut remote = self.0.lock().unwrap();
                let op = cmd.program.to_str().unwrap();
                match (op, args.as_slice()) {
                    ("gpg", ["--batch", "--status-fd", "1", "--verify", sig, product]) => {
                        assert_eq!(fs::read(sig).unwrap(), b"signature");
                        assert_eq!(fs::read(product).unwrap(), b"package");
                        remote.verifications += 1;
                        format!("[GNUPG:] VALIDSIG {} signer\n", remote.signer)
                    }
                    ("gh", ["api", "--include", route, "--jq", _]) => {
                        let (reply, result) = remote.lookup(route);
                        exit = result;
                        reply
                    }
                    ("gh", ["api", "--paginate", route, "--jq", filter]) => {
                        assert_eq!(*route, "repos/demo/project/releases?per_page=100");
                        assert!(filter.contains("select(.tag_name == \"native-ui-v1.2.3\")"));
                        if remote.draft == DraftLookup::Absent {
                            String::new()
                        } else {
                            remote.release().to_string()
                        }
                    }
                    (
                        "gh",
                        ["release", "create", "native-ui-v1.2.3", "--repo", "demo/project", ..],
                    ) => {
                        assert!(
                            remote.draft == DraftLookup::Absent,
                            "An existing draft must not be recreated"
                        );
                        remote.draft = DraftLookup::Hidden;
                        remote.operations.push("create draft".into());
                        String::new()
                    }
                    (
                        "gh",
                        ["release", "download", _, "--repo", _, "--pattern", file, "--dir", dir],
                    ) => {
                        fs::write(
                            Path::new(dir).join(file),
                            serde_json::to_vec(&remote.receipt).unwrap(),
                        )
                        .unwrap();
                        remote.operations.push(format!("download {file}"));
                        String::new()
                    }
                    ("gh", ["release", "upload", _, "--repo", _, file]) => {
                        let name = Path::new(file).file_name().unwrap().to_str().unwrap();
                        let digest = hash(&fs::read(file).unwrap());
                        remote
                            .assets
                            .insert(name.into(), format!("sha256:{digest}"));
                        remote.operations.push(format!("upload {name}"));
                        String::new()
                    }
                    ("gh", ["release", "delete-asset", _, "--repo", _, file, "--yes"]) => {
                        remote.assets.remove(*file);
                        remote.operations.push(format!("delete {file}"));
                        String::new()
                    }
                    ("gh", ["release", "edit", _, "--repo", _, "--draft=false"]) => {
                        remote.operations.push("release".into());
                        String::new()
                    }
                    ("curl", _) => {
                        let operation = args
                            .last()
                            .unwrap()
                            .strip_prefix("https://central.sonatype.com/api/v1/publisher/")
                            .unwrap();
                        remote.central(operation)?
                    }
                    ("sleep", _) => String::new(),
                    _ => panic!("Unexpected task tool {op}: {args:?}"),
                }
            };
            out.write(OutputStream::Stdout, response.as_bytes())
                .await
                .map_err(TaskError::operation)?;
            exit
        })
    }
}

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
struct ImmediateTimer;
impl foundation_context::env::Timer for ImmediateTimer {
    fn sleep_until(
        &self,
        _: Ctx,
        _: foundation_context::Instant,
    ) -> foundation_context::env::TimerFuture {
        Box::pin(async {})
    }
}
struct Fixture {
    root: tempfile::TempDir,
    candidate: PathBuf,
    remote: Arc<Registry>,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("Cargo.toml"), "").unwrap();
        fs::create_dir(root.path().join("release")).unwrap();
        fs::write(
            root.path().join("release/native-ui.toml"),
            r#"version="1.2.3"
repository="demo/project"
apple_archive="EweCoreFFI.xcframework.zip"
maven_group="example"
maven_modules=["sample"]
android_targets=["arm64-v8a"]
swift_product="EweUI"
"#,
        )
        .unwrap();
        let candidate = root.path().join("candidate");
        fs::create_dir(&candidate).unwrap();
        fs::write(candidate.join("EweCoreFFI.xcframework.zip"), b"apple").unwrap();
        let android = candidate.join("android-publication.zip");
        let mut writer = ZipWriter::new(File::create(&android).unwrap());
        for (name, bytes) in [
            ("sample.pom", &b"package"[..]),
            ("sample.pom.asc", &b"signature"[..]),
        ] {
            writer
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
        let sums = BTreeMap::from([
            ("EweCoreFFI.xcframework.zip", hash(b"apple")),
            ("android-publication.zip", hash(&fs::read(android).unwrap())),
        ]);
        let record = json!({"version":"1.2.3","repositories":{"repository":"demo/project"},"source_revision":REVISION,"swift_tag_revision":REVISION,"central_signed":true,"sha256":sums});
        let manifest = serde_json::to_vec(&record).unwrap();
        fs::write(candidate.join("native-ui.json"), &manifest).unwrap();
        let name = format!("native-ui-v1.2.3-{}", hash(&manifest));
        let mut assets = sums
            .into_iter()
            .map(|(k, v)| (k.into(), format!("sha256:{v}")))
            .collect::<BTreeMap<_, _>>();
        assets.insert(
            "native-ui.json".into(),
            format!("sha256:{}", hash(&manifest)),
        );
        let remote = Arc::new(Registry(Mutex::new(Remote {
            assets,
            receipt: json!({"name":name,"id":ID}),
            signer: SIGNER.into(),
            ..Remote::default()
        })));
        Self {
            root,
            candidate,
            remote,
        }
    }
    fn run(&self) -> TaskResult {
        let ctx = Ctx::host();
        let env = foundation_core::env::simulated(&ctx, 17)
            .unwrap()
            .with_timer(Arc::new(ImmediateTimer));
        ctx.store(env);
        ctx.store(
            NativeBuildEnv::new(self.root.path().into()).with_publication_credentials(
                SIGNER.into(),
                "test",
                "pass",
            ),
        );
        ctx.store(TaskEnv {
            process: self.remote.clone(),
            output: Arc::new(Quiet),
            cancellation: Cancellation::new(),
        });
        let mut runner = TaskRunner::new(
            ctx,
            [
                "native-task",
                "task",
                "run",
                "native:release:publish",
                "--candidate",
                "candidate",
                "--resume",
            ]
            .into_iter()
            .map(Into::into)
            .collect(),
        );
        runner.register(tasks::set()?)?;
        futures_lite::future::block_on(runner.run())
    }
    fn resume(&self, states: &[&str]) {
        let mut remote = self.remote.0.lock().unwrap();
        remote
            .assets
            .insert("central-deployment.json".into(), "fixture".into());
        remote.states.extend(states.iter().map(ToString::to_string));
    }
}

#[test]
fn published_receipt_avoids_a_second_upload() {
    let f = Fixture::new();
    f.resume(&["PUBLISHED"]);
    f.run().unwrap();
    let remote = f.remote.0.lock().unwrap();
    assert_eq!(
        remote.verifications, 1,
        "the resume test must verify the signed candidate"
    );
    assert_eq!(
        remote.operations,
        [
            "download central-deployment.json",
            &format!("status?id={ID}"),
            "release"
        ]
    );
}
#[test]
fn a_draft_hidden_from_tag_lookup_reuses_its_published_receipt() {
    let f = Fixture::new();
    f.remote.0.lock().unwrap().draft = DraftLookup::Hidden;
    f.resume(&["PUBLISHED"]);
    f.run().unwrap();
    let remote = f.remote.0.lock().unwrap();
    assert_eq!(
        remote.verifications, 1,
        "the resume test must verify the signed candidate"
    );
    assert_eq!(
        remote.operations,
        [
            "download central-deployment.json",
            &format!("status?id={ID}"),
            "release"
        ]
    );
}

#[test]
fn a_new_draft_is_found_after_creation() {
    let f = Fixture::new();
    let mut remote = f.remote.0.lock().unwrap();
    remote.draft = DraftLookup::Absent;
    remote.assets.clear();
    remote
        .states
        .extend(["VALIDATED".into(), "PUBLISHED".into()]);
    drop(remote);
    f.run().unwrap();
    let remote = f.remote.0.lock().unwrap();
    assert_eq!(remote.operations.first().unwrap(), "create draft");
    assert_eq!(remote.operations.last().unwrap(), "release");
    assert!(remote.assets.contains_key("native-ui.json"));
    assert!(remote.assets.contains_key("central-deployment.json"));
}

#[test]
fn denied_tag_lookup_stops_before_fallback_and_writes() {
    let f = Fixture::new();
    f.remote.0.lock().unwrap().draft = DraftLookup::Denied;
    assert!(f.run().is_err());
    assert_eq!(f.remote.0.lock().unwrap().operations.len(), 0);
}

#[test]
fn validated_receipt_publishes_once() {
    let f = Fixture::new();
    f.resume(&["VALIDATING", "VALIDATED", "PUBLISHED"]);
    f.run().unwrap();
    let remote = f.remote.0.lock().unwrap();
    assert_eq!(
        remote.verifications, 1,
        "the resume test must verify the signed candidate"
    );
    assert_eq!(
        remote
            .operations
            .iter()
            .filter(|s| s.starts_with("deployment/"))
            .count(),
        1
    );
    assert!(!remote.operations.iter().any(|s| s.starts_with("upload")));
}
#[test]
fn changed_release_tag_prevents_remote_writes() {
    let f = Fixture::new();
    f.remote.0.lock().unwrap().changed_tag = true;
    assert!(f.run().unwrap_err().to_string().contains("Tag conflict"));
    assert_eq!(f.remote.0.lock().unwrap().operations, Vec::<String>::new());
}

#[test]
fn untrusted_signer_and_remote_conflict_prevent_writes() {
    let f = Fixture::new();
    f.remote.0.lock().unwrap().signer = "untrusted".into();
    let err = f.run().unwrap_err().to_string();
    assert!(
        err.contains("Unexpected signer"),
        "expected Unexpected signer, got: {err}"
    );
    assert_eq!(f.remote.0.lock().unwrap().operations, Vec::<String>::new());
    let mut remote = f.remote.0.lock().unwrap();
    remote.signer = SIGNER.into();
    remote
        .assets
        .insert("native-ui.json".into(), "sha256:wrong".into());
    drop(remote);
    let err = f.run().unwrap_err().to_string();
    assert!(
        err.contains("Asset conflict"),
        "expected Asset conflict, got: {err}"
    );
    assert_eq!(f.remote.0.lock().unwrap().operations, Vec::<String>::new());
}
#[test]
fn ambiguous_upload_requires_a_receipt_before_retry() {
    let f = Fixture::new();
    f.remote.0.lock().unwrap().ambiguous = true;
    let err = f.run().unwrap_err().to_string();
    assert!(
        err.contains("unresolved"),
        "expected unresolved, got: {err}"
    );
    assert!(f
        .candidate
        .join(".central-deployment-pending.json")
        .exists());
    let err = f.run().unwrap_err().to_string();
    assert!(
        err.contains("unresolved"),
        "expected unresolved, got: {err}"
    );
    assert_eq!(
        f.remote
            .0
            .lock()
            .unwrap()
            .operations
            .iter()
            .filter(|s| s.starts_with("upload?"))
            .count(),
        1
    );
}
#[test]
fn new_deployment_records_its_receipt_before_releasing() {
    let f = Fixture::new();
    f.remote
        .0
        .lock()
        .unwrap()
        .states
        .push_back("PUBLISHED".into());
    f.run().unwrap();
    let local: Value =
        serde_json::from_reader(File::open(f.candidate.join(".central-deployment.json")).unwrap())
            .unwrap();
    assert_eq!(local["id"], ID);
    assert!(!f
        .candidate
        .join(".central-deployment-pending.json")
        .exists());
    let remote = f.remote.0.lock().unwrap();
    let position = |op: &str| remote.operations.iter().position(|x| x == op).unwrap();
    assert!(
        position("upload central-deployment.json")
            < position("delete central-deployment-pending.json")
    );
    assert!(position("delete central-deployment-pending.json") < position("release"));
}

#[test]
fn maven_inputs_allow_managed_external_versions_but_require_matching_ewe_versions() {
    use foundation_ui_native::tasks::stage;

    let root = tempfile::tempdir().unwrap();
    let repository = root.path().join("maven");
    let release = root.path().join("release");
    fs::create_dir(&release).unwrap();
    fs::write(
        release.join("native-ui.toml"),
        r#"
version = "0.1.2"
repository = "ewe-studios/ewe_platform"
apple_archive = "EweCoreFFI.xcframework.zip"
maven_group = "io.github.ewe-studios"
maven_modules = ["ewe-ui-core", "ewe-ui-binding", "ewe-ui"]
android_targets = ["arm64-v8a", "x86_64"]
swift_product = "EweUI"
"#,
    )
    .unwrap();
    let config = stage::config(root.path()).unwrap();

    write_maven_fixture(&repository);
    let ui = repository.join("io/github/ewe-studios/ewe-ui/0.1.2/ewe-ui-0.1.2.pom");
    let inputs = || futures_lite::future::block_on(stage::maven_inputs(&repository, &config));
    assert_eq!(inputs().unwrap().len(), 15);
    let pom = fs::read_to_string(&ui).unwrap();
    let explicit = dependency(
        "io.github.ewe-studios",
        "ewe-ui-core",
        "<version>0.1.2</version>",
    );
    for wrong in ["", "<version>0.1.1</version>"] {
        let replacement = dependency("io.github.ewe-studios", "ewe-ui-core", wrong);
        fs::write(&ui, pom.replace(&explicit, &replacement)).unwrap();
        let error = inputs().unwrap_err();
        assert!(error
            .to_string()
            .contains("Missing runtime dependency ewe-ui-core"));
    }
}

fn dependency(group: &str, artifact: &str, version: &str) -> String {
    format!("<dependency><groupId>{group}</groupId><artifactId>{artifact}</artifactId>{version}</dependency>")
}

fn write_maven_fixture(repository: &Path) {
    for (module, packaging) in [
        ("ewe-ui-core", "jar"),
        ("ewe-ui-binding", "aar"),
        ("ewe-ui", "aar"),
    ] {
        let folder = repository
            .join("io/github/ewe-studios")
            .join(module)
            .join("0.1.2");
        fs::create_dir_all(&folder).unwrap();
        let stem = format!("{module}-0.1.2");
        let dependencies = if module == "ewe-ui" {
            let bom = dependency(
                "androidx.compose",
                "compose-bom",
                "<version>2026.11.01</version><type>pom</type><scope>import</scope>",
            );
            let core = dependency(
                "io.github.ewe-studios",
                "ewe-ui-core",
                "<version>0.1.2</version>",
            );
            let binding = dependency(
                "io.github.ewe-studios",
                "ewe-ui-binding",
                "<version>0.1.2</version>",
            );
            let foundation = dependency("androidx.compose.foundation", "foundation", "");
            format!(
                "<dependencyManagement><dependencies>{bom}</dependencies></dependencyManagement>
                 <dependencies>{core}{binding}{foundation}</dependencies>"
            )
        } else {
            String::new()
        };
        let pom = format!(
            "<project>
              <groupId>io.github.ewe-studios</groupId><artifactId>{module}</artifactId>
              <version>0.1.2</version><packaging>{packaging}</packaging>
              <name>{module}</name><description>Native package fixture</description>
              <url>https://github.com/ewe-studios/ewe_platform</url>
              <licenses><license><name>MIT</name></license></licenses>
              <developers><developer><name>Ewe Studios</name></developer></developers>
              <scm><connection>scm:git:https://github.com/ewe-studios/ewe_platform</connection></scm>
              {dependencies}
             </project>"
        );
        fs::write(folder.join(format!("{stem}.pom")), pom).unwrap();
        let primary = folder.join(format!("{stem}.{packaging}"));
        if module == "ewe-ui-binding" {
            let mut archive = ZipWriter::new(File::create(primary).unwrap());
            for abi in ["arm64-v8a", "x86_64"] {
                archive
                    .start_file(
                        format!("jni/{abi}/libfoundation_ui_native.so"),
                        SimpleFileOptions::default(),
                    )
                    .unwrap();
                archive.write_all(b"library fixture").unwrap();
            }
            archive.finish().unwrap();
        } else {
            fs::write(primary, b"package fixture").unwrap();
        }
        for extension in ["-sources.jar", "-javadoc.jar", ".module"] {
            fs::write(folder.join(format!("{stem}{extension}")), b"fixture").unwrap();
        }
    }
}
