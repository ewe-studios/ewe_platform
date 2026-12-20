#![cfg(feature = "desktop-launch")]

use foundation_resources::build::DesktopLaunch;
use image::{Rgba, RgbaImage};
use std::fs;

#[test]
fn desktop_launch_replaces_the_bundle_after_valid_changes() {
    let root = tempfile::tempdir().unwrap();
    let png = root.path().join("image.png");
    let theme = root.path().join("colors.toml");
    let output = root.path().join("desktop-launch");
    let launch = DesktopLaunch::from_inputs(&png, &theme);

    for (red, light) in [(32, "F8FAFC"), (97, "A12345")] {
        RgbaImage::from_pixel(8, 8, Rgba([red, 0, 0, 255]))
            .save(&png)
            .unwrap();
        fs::write(
            &theme,
            format!("[background]\nlight='#{light}'\ndark='#101820'\n"),
        )
        .unwrap();
        launch.stage(&output).unwrap();

        let bundle = fs::read(output.join("assets.bin")).unwrap();
        assert_eq!(&bundle[8..], fs::read(&png).unwrap());
        assert_eq!(
            &bundle[..4],
            &u32::from_str_radix(light, 16).unwrap().to_le_bytes()
        );
        assert_eq!(&bundle[4..8], &0x0010_1820_u32.to_le_bytes());
    }

    let valid = fs::read(output.join("assets.bin")).unwrap();
    fs::write(&theme, "[background]\nlight='red'\ndark='#101820'").unwrap();
    let error = launch.stage(&output).unwrap_err().to_string();
    assert!(error.contains(&theme.display().to_string()), "{error}");
    assert_eq!(fs::read(output.join("assets.bin")).unwrap(), valid);

    fs::write(&theme, "[background]\nlight='#A12345'\ndark='#101820'").unwrap();
    fs::write(&png, "bad").unwrap();
    let error = launch.stage(&output).unwrap_err().to_string();
    assert!(error.contains(&png.display().to_string()), "{error}");
    assert_eq!(fs::read(output.join("assets.bin")).unwrap(), valid);
}
