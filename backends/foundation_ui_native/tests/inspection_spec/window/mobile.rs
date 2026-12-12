#![cfg(not(feature = "hello-desktop-only"))]
//! Read the window reports from the Android and iOS fixtures.

use super::{artifact_path, Example, WindowEvidence};
use ewe_specs::Fixture;
use foundation_inspect::window::{CaptureScope, WindowFacts, WindowSource};
use foundation_mobile::inspection::Device;
use std::{fs, io};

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
        read_device_reports(
            Device::Android,
            "android-inspection/kotlin",
            example.element,
        )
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
        read_device_reports(Device::Ios, "ios-inspection", example.element)
    }
}

fn read_device_reports(device: Device, directory: &str, element: &str) -> [WindowFacts; 2] {
    let path = artifact_path(directory);
    ["before", "after"].map(|phase| {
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
