//! Verify the streamed Cloudflare deployment in the authenticated Worker.

use std::io::Cursor;

use flate2::{Compression, write::GzEncoder};
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::{SandboxProvider, SandboxRpcClient};
use foundation_sandbox::shared::guest_deploy::{
    ProgramRuntimeRequirements, WorkloadActivationEvent, WorkloadBegin, WorkloadKind,
    WorkloadManifest, WorkloadReceipt, WorkloadRequirements, WorkloadResult, WorkloadUpload,
};
use foundation_sandbox::shared::spec::GuestArch;
use futures::{StreamExt as _, TryStreamExt as _};
use sha2::{Digest, Sha256};

fn upload(requirements: WorkloadRequirements, value: &str) -> (WorkloadBegin, Vec<u8>) {
    package(
        requirements,
        b"FROM alpine:3.22\nCMD [\"sh\", \"start.sh\"]\n",
        "start.sh",
        format!("printf '%s\\n' '{value}' > status.txt\n").as_bytes(),
        vec!["sh".into(), "start.sh".into()],
        None,
    )
}

fn package(
    requirements: WorkloadRequirements,
    recipe: &[u8],
    program_name: &str,
    program: &[u8],
    startup: Vec<String>,
    service_port: Option<u16>,
) -> (WorkloadBegin, Vec<u8>) {
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (name, contents) in [("Sandboxfile", recipe), (program_name, program)] {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(contents.len() as u64);
        header.set_cksum();
        archive
            .append_data(&mut header, name, Cursor::new(contents))
            .unwrap();
    }
    let bytes = archive.into_inner().unwrap().finish().unwrap();
    let begin = WorkloadBegin {
        requirements,
        length: bytes.len() as u64,
        sha256: format!("{:x}", Sha256::digest(&bytes)),
        manifest: WorkloadManifest {
            sandboxfile_sha256: format!("{:x}", Sha256::digest(recipe)),
            startup,
            service_port,
            guest: None,
            worker: None,
        },
    };
    (begin, bytes)
}

async fn stage(
    client: &SandboxRpcClient,
    requirements: WorkloadRequirements,
    value: &str,
) -> WorkloadReceipt {
    let (begin, bytes) = upload(requirements, value);
    let input = Box::pin(futures::stream::iter([
        WorkloadUpload::Begin(begin),
        WorkloadUpload::Chunk(bytes),
    ]));
    client
        .workload_stage(input, None)
        .await
        .expect("the Worker verifies the received archive")
}

async fn activate(
    client: &SandboxRpcClient,
    receipt: WorkloadReceipt,
) -> foundation_sandbox::shared::error::SandboxResult<WorkloadResult> {
    let mut events = client.workload_activate(receipt, None).await?;
    while let Some(event) = events.next().await {
        if let WorkloadActivationEvent::Ready(result) = event? {
            return Ok(result);
        }
    }
    Err(foundation_sandbox::shared::error::SandboxError::StreamLost.into())
}

#[test]
fn e2e_cloudflare_streamed_workload() {
    if super::skip("Cloudflare streamed workload") {
        return;
    }
    super::run(async {
        let client = super::client(Some(&super::token()));
        let name = "stage-proof".parse().unwrap();
        let requirements = WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            name,
            kind: WorkloadKind::Program {
                arch: GuestArch::X86_64,
            },
            expected_id: None,
            preset: None,
            runtime: Some(
                ProgramRuntimeRequirements::from_recipe(
                    b"FROM alpine:3.22\nCMD [\"sh\",\"start.sh\"]\n",
                )
                .unwrap(),
            ),
        };
        assert!(
            client
                .workload_preflight(requirements.clone())
                .await
                .unwrap()
                .existing_id
                .is_none()
        );
        let receipt = stage(&client, requirements, "streamed-workload").await;
        let result = activate(&client, receipt.clone())
            .await
            .expect("the staged workload is ready");
        let guest = client.get(result.id.clone()).await.unwrap();
        let outcome = guest
            .run(Command::new([
                "cat",
                &format!("/tmp/ewe-workload-{}/status.txt", result.id),
            ]))
            .await;
        let retry = activate(&client, receipt).await;
        let stop = guest.stop().await;
        assert_eq!(
            String::from_utf8(outcome.unwrap().stdout).unwrap(),
            "streamed-workload\n"
        );
        assert_eq!(retry.unwrap(), result);
        stop.expect("the named workload stops");
    });
}

#[test]
fn e2e_cloudflare_competing_workloads_keep_one_name() {
    if super::skip("Cloudflare same-name workload activation") {
        return;
    }
    super::run(async {
        let client = super::client(Some(&super::token()));
        let name = "competing-proof".parse().unwrap();
        let mut requirements = WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            name,
            kind: WorkloadKind::Program {
                arch: GuestArch::X86_64,
            },
            expected_id: None,
            preset: None,
            runtime: Some(
                ProgramRuntimeRequirements::from_recipe(
                    b"FROM alpine:3.22\nCMD [\"sh\",\"start.sh\"]\n",
                )
                .unwrap(),
            ),
        };
        let initial = stage(&client, requirements.clone(), "original").await;
        let original = activate(&client, initial).await.unwrap();
        requirements.expected_id = Some(original.id.clone());
        let target = client
            .workload_preflight(requirements.clone())
            .await
            .unwrap();
        assert_eq!(target.existing_id, Some(original.id));
        let first = stage(&client, requirements.clone(), "one").await;
        let second = stage(&client, requirements, "two").await;
        let (one, two) = futures::join!(activate(&client, first), activate(&client, second));
        let (winner, loser) = match (one, two) {
            (Ok(ready), Err(error)) | (Err(error), Ok(ready)) => (ready, error),
            other => panic!("exactly one named candidate must be ready: {other:?}"),
        };
        let records = client.list().await.unwrap();
        let stopped = client.get(winner.id.clone()).await.unwrap().stop().await;
        assert_eq!(records.len(), 1, "the loser must not leave an index entry");
        assert_eq!(records[0].id, winner.id.as_str());
        assert!(
            matches!(
                loser.current_context(),
                foundation_sandbox::shared::error::SandboxError::NameConflict { .. }
            ),
            "the loser reached name selection: {loser}"
        );
        stopped.unwrap();
        assert_eq!(
            client.list().await.unwrap(),
            Vec::<foundation_sandbox::shared::control::SandboxInfo>::new()
        );
    });
}

async fn read_service(
    client: &SandboxRpcClient,
    id: &foundation_sandbox::shared::ids::SandboxId,
    method: &str,
    path: &str,
) -> foundation_sandbox::shared::error::SandboxResult<(u16, Vec<u8>)> {
    let response = client
        .workload_fetch(
            id.clone(),
            foundation_sandbox::shared::container::PortRequest {
                method: method.into(),
                path: path.into(),
                headers: Vec::new(),
                body: Vec::new(),
            },
        )
        .await?;
    let chunks: Vec<Vec<u8>> = response.body.try_collect().await?;
    Ok((response.status, chunks.into_iter().flatten().collect()))
}

#[test]
fn e2e_cloudflare_python_workload_relay() {
    if super::skip("Cloudflare Python workload relay") {
        return;
    }
    super::run(async {
        let client = super::client(Some(&super::token()));
        let recipe = b"FROM oci:docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419\nCMD [\"python3\", \"service.py\"]\nEXPOSE 8021\n";
        let requirements = WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            name: "python-proof".parse().unwrap(),
            kind: WorkloadKind::Program {
                arch: GuestArch::X86_64,
            },
            expected_id: None,
            runtime: Some(ProgramRuntimeRequirements::from_recipe(recipe).unwrap()),
            preset: None,
        };
        client
            .workload_preflight(requirements.clone())
            .await
            .unwrap();
        let program = br#"from http.server import BaseHTTPRequestHandler, HTTPServer

class Service(BaseHTTPRequestHandler):
    def do_HEAD(self):
        self.send_response(204)
        self.end_headers()

    def do_GET(self):
        if self.path == "/missing":
            self.send_response(404)
            self.end_headers()
            self.wfile.write(b"not found")
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"cloudflare-python-verified")

HTTPServer(("0.0.0.0", 8021), Service).serve_forever()
"#;
        let (begin, bytes) = package(
            requirements,
            recipe,
            "service.py",
            program,
            vec!["python3".into(), "service.py".into()],
            Some(8021),
        );
        let upload = || {
            Box::pin(futures::stream::iter([
                WorkloadUpload::Begin(begin.clone()),
                WorkloadUpload::Chunk(bytes.clone()),
            ]))
        };
        let receipt = client.workload_stage(upload(), None).await.unwrap();
        let result = activate(&client, receipt)
            .await
            .expect("the Python service answered its readiness probe");
        let head = read_service(&client, &result.id, "HEAD", "/").await;
        let missing = read_service(&client, &result.id, "GET", "/missing").await;
        let answer = read_service(&client, &result.id, "GET", "/").await;
        let repeat = match client.workload_stage(upload(), None).await {
            Ok(receipt) => activate(&client, receipt).await,
            Err(error) => Err(error),
        };
        let stopped = client.get(result.id.clone()).await.unwrap().stop().await;
        assert_eq!(head.unwrap(), (204, Vec::new()));
        assert_eq!(missing.unwrap(), (404, b"not found".to_vec()));
        assert_eq!(
            answer.unwrap(),
            (200, b"cloudflare-python-verified".to_vec())
        );
        assert_eq!(repeat.unwrap(), result);
        stopped.unwrap();
        assert_eq!(
            client.list().await.unwrap(),
            Vec::<foundation_sandbox::shared::control::SandboxInfo>::new()
        );
    });
}
