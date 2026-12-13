//! Build and check an unmounted image from trusted fixture files.

use std::error::Error;
use std::fmt::Write as _;
use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use foundation_diskimage::{BuildRequest, Cancellation, Capacity, Compression, Layer, Limits};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let usage = "usage: build_image <output> <auto|size MiB> <layer.tar[.gz]>...";
    let output = PathBuf::from(args.next().ok_or(usage)?);
    let capacity = args.next().ok_or(usage)?.into_string().map_err(|_| usage)?;
    let capacity = if capacity == "auto" {
        Capacity::Automatic {
            reserve_bytes: 8 * 1024 * 1024,
        }
    } else {
        let mib = capacity.parse::<u64>()?;
        Capacity::Exact {
            bytes: mib.checked_mul(1024 * 1024).ok_or(usage)?,
        }
    };
    let mut layers = Vec::new();
    for path in args.map(PathBuf::from) {
        let compression = if path.extension().is_some_and(|extension| extension == "gz") {
            Compression::Gzip
        } else {
            Compression::Tar
        };
        layers.push(Layer::new(File::open(path)?, compression));
    }
    if layers.is_empty() {
        return Err(usage.into());
    }

    let verifier = std::env::var_os("EWE_DISKIMAGE_E2FSCK").unwrap_or_else(|| "e2fsck".into());
    let start = Instant::now();
    let report = futures_lite::future::block_on(foundation_diskimage::build(
        BuildRequest {
            layers,
            output,
            capacity,
            limits: Limits::default(),
            cancellation: Cancellation::default(),
        },
        move |path| {
            if verifier == "reader" {
                let image =
                    ext4_view::Ext4::load_from_path(path).map_err(|error| error.to_string())?;
                for entry in image.read_dir("/").map_err(|error| error.to_string())? {
                    let entry = entry.map_err(|error| error.to_string())?;
                    entry.metadata().map_err(|error| error.to_string())?;
                }
                return Ok(());
            }
            let result = Command::new(verifier)
                .args(["-f", "-n"])
                .arg(path)
                .stdin(Stdio::null())
                .status()
                .map_err(|error| error.to_string())?;
            if result.success() {
                Ok(())
            } else {
                Err(result.to_string())
            }
        },
    ))?;
    let mut digest = String::with_capacity(64);
    for byte in report.sha256 {
        write!(digest, "{byte:02x}")?;
    }
    println!(
        "elapsed={:.6} capacity={} free={} payload={} buffer={} sha256={}",
        start.elapsed().as_secs_f64(),
        report.capacity_bytes,
        report.free_bytes,
        report.payload_bytes,
        report.buffer_bytes,
        digest,
    );
    Ok(())
}
