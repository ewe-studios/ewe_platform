#![cfg(not(feature = "hello-desktop-only"))]
//! Read the window reports from the Android and iOS fixtures.

use super::{artifact_path, Example, WindowEvidence};
use ewe_specs::Fixture;
use foundation_inspect::window::{CaptureScope, WindowFacts, WindowSource};
use foundation_mobile::inspection::Device;
use std::{fs, io, path::Path};

pub(super) struct Android;
pub(super) struct Ios;
fixture!(Android);
fixture!(Ios);

impl WindowEvidence for Android {
    fn example(&self) -> Example {
        Example {
            element: "greeting",
            before: "hello",
            after: "hello after refresh",
            source: WindowSource::Android,
            scope: CaptureScope::FullDisplay,
        }
    }

    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2] {
        let path = artifact_path("android-inspection/kotlin");
        read_device_reports(Device::Android, &path, ["before", "after"], example.element)
    }
}

impl WindowEvidence for Ios {
    fn example(&self) -> Example {
        Example {
            element: "shared-hello",
            before: "hello from the server",
            after: "hello from the live stream",
            source: WindowSource::Ios,
            scope: CaptureScope::SelectedWindow,
        }
    }

    fn read_before_and_after(&mut self, example: &Example) -> [WindowFacts; 2] {
        let path = artifact_path("ios-inspection");
        let phases = ios_report_phases(&path);
        read_device_reports(Device::Ios, &path, phases, example.element)
    }
}

/// Select the exported iOS Hello report pair when present, or the generic pair.
fn ios_report_phases(directory: &Path) -> [&'static str; 2] {
    let server_phases = ["server-ios-initial", "server-ios-updated"];
    let has_server_capture = server_phases.iter().any(|phase| {
        directory.join(format!("{phase}.json")).exists()
            || directory.join(format!("{phase}.png")).exists()
    });
    if has_server_capture {
        server_phases
    } else {
        ["before", "after"]
    }
}

fn read_device_reports(
    device: Device,
    path: &Path,
    phases: [&str; 2],
    element: &str,
) -> [WindowFacts; 2] {
    phases.map(|phase| {
        let report = fs::File::open(path.join(format!("{phase}.json")))
            .expect("Collect the device window report before running this specification");
        let mut capture = fs::File::open(path.join(format!("{phase}.png")))
            .expect("Collect the device image before running this specification");
        device
            .read_window(
                "hello",
                &[element],
                io::BufReader::new(report),
                Some(&mut capture),
            )
            .expect("Decode the window report and image")
    })
}
