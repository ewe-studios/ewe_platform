//! Contract and live browser tests for screenshot capture modes and PNG header validation.

use foundation_browser::{
    decode_png_dimensions, normalize_clip, BrowserError, Rect, ScreenshotLimits, ScreenshotMode,
};

/// Build a minimal synthetic PNG header with the requested width and height.
fn synthetic_png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(33);
    bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    // Bit depth (8), color type (6 = RGBA), compression (0), filter (0), interlace (0).
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    // Placeholder 4-byte CRC for header-only validation tests.
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes
}

#[test]
fn screenshot_limits_defaults_builders_and_enforcement() {
    let defaults = ScreenshotLimits::default();
    assert_eq!(defaults.max_width, 4_096);
    assert_eq!(defaults.max_height, 12_000);
    assert_eq!(defaults.max_tile_count, 240);
    assert_eq!(defaults.max_png_bytes, 32 * 1024 * 1024);
    assert!(defaults.validate().is_ok());

    let custom = ScreenshotLimits::new()
        .with_max_width(1_920)
        .with_max_height(3_000)
        .with_max_tile_count(16)
        .with_max_png_bytes(1024);
    assert_eq!(custom.max_width, 1_920);
    assert_eq!(custom.max_height, 3_000);
    assert_eq!(custom.max_tile_count, 16);
    assert_eq!(custom.max_png_bytes, 1024);
    assert!(custom.validate().is_ok());

    assert!(matches!(
        ScreenshotLimits::new().with_max_width(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        ScreenshotLimits::new().with_max_height(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        ScreenshotLimits::new().with_max_tile_count(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        ScreenshotLimits::new().with_max_png_bytes(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));

    let small_png = synthetic_png_header(120, 80);
    assert!(custom.check_png(&small_png, 120, 80).is_ok());

    let width_err = custom
        .check_png(&small_png, 2_000, 80)
        .expect_err("width cap must reject oversized width");
    assert!(matches!(width_err, BrowserError::Protocol { .. }));

    let height_err = custom
        .check_png(&small_png, 120, 4_000)
        .expect_err("height cap must reject oversized height");
    assert!(matches!(height_err, BrowserError::Protocol { .. }));

    let oversized_bytes = vec![0_u8; 2048];
    let bytes_err = custom
        .check_png(&oversized_bytes, 120, 80)
        .expect_err("byte cap must reject oversized payload");
    assert!(matches!(bytes_err, BrowserError::Protocol { .. }));
}

#[test]
fn decode_png_dimensions_validates_headers_and_rejects_corrupt_bytes() {
    let valid = synthetic_png_header(640, 480);
    assert_eq!(
        decode_png_dimensions(&valid).expect("valid PNG"),
        (640, 480)
    );

    // Empty and truncated buffers must fail explicitly.
    assert!(matches!(
        decode_png_dimensions(&[]),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        decode_png_dimensions(&valid[..20]),
        Err(BrowserError::Protocol { .. })
    ));

    // Wrong signature must fail explicitly.
    let mut bad_sig = valid.clone();
    bad_sig[0] = 0;
    assert!(matches!(
        decode_png_dimensions(&bad_sig),
        Err(BrowserError::Protocol { .. })
    ));

    // Wrong IHDR chunk type must fail explicitly.
    let mut bad_chunk = valid.clone();
    bad_chunk[12..16].copy_from_slice(b"IDAT");
    assert!(matches!(
        decode_png_dimensions(&bad_chunk),
        Err(BrowserError::Protocol { .. })
    ));

    // Wrong IHDR length must fail explicitly.
    let mut bad_len = valid;
    bad_len[8..12].copy_from_slice(&12_u32.to_be_bytes());
    assert!(matches!(
        decode_png_dimensions(&bad_len),
        Err(BrowserError::Protocol { .. })
    ));

    // Zero width or height must fail explicitly.
    let zero_w = synthetic_png_header(0, 100);
    assert!(matches!(
        decode_png_dimensions(&zero_w),
        Err(BrowserError::Protocol { .. })
    ));
    let zero_h = synthetic_png_header(100, 0);
    assert!(matches!(
        decode_png_dimensions(&zero_h),
        Err(BrowserError::Protocol { .. })
    ));
}

#[test]
fn screenshot_mode_serialization_and_clip_normalization() {
    let modes = [
        ScreenshotMode::Viewport,
        ScreenshotMode::Clip(Rect {
            x: 10.0,
            y: 20.0,
            width: 300.0,
            height: 150.0,
        }),
        ScreenshotMode::FullPage,
        ScreenshotMode::Stitched,
        ScreenshotMode::Element {
            selector: "#hero".to_owned(),
        },
    ];

    for mode in &modes {
        let encoded = serde_json::to_string(mode).expect("serialize ScreenshotMode");
        let decoded: ScreenshotMode =
            serde_json::from_str(&encoded).expect("deserialize ScreenshotMode");
        assert_eq!(&decoded, mode);
    }

    let flipped = normalize_clip(Rect {
        x: 50.2,
        y: 80.7,
        width: -20.4,
        height: -30.2,
    })
    .expect("flip negative clip extents");
    assert_eq!(
        flipped,
        Rect {
            x: 30.0,
            y: 51.0,
            width: 20.0,
            height: 30.0,
        }
    );

    assert!(matches!(
        normalize_clip(Rect {
            x: f64::NAN,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        }),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        normalize_clip(Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 10.0,
        }),
        Err(BrowserError::Protocol { .. })
    ));
}

#[cfg(feature = "browser-tests")]
fn assert_valid_png_capture(capture: &foundation_browser::ScreenshotCapture) {
    assert_ne!(capture.png_bytes.len(), 0);
    assert_eq!(
        decode_png_dimensions(&capture.png_bytes).expect("decode captured PNG"),
        (capture.width, capture.height)
    );
}

#[cfg(feature = "browser-tests")]
#[test]
fn live_chromium_captures_viewport_clip_full_page_stitched_and_element() {
    use foundation_browser::{BrowserDriver, LaunchConfig};
    use foundation_context::Ctx;

    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!foundation_browser::web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach a page");
    page.set_viewport(640, 400).expect("set viewport");

    let html = concat!(
        "data:text/html,",
        "<!doctype html><html><head><style>",
        "html,body{margin:0;padding:0;width:640px;background:%23f4f4f6;}",
        "%23hero{margin-left:40px;margin-top:30px;width:200px;height:120px;background:%232255cc;}",
        "%23spacer{height:900px;background:linear-gradient(%23ffffff,%23ddeeff);}",
        "%23footer{height:150px;background:%23222222;color:%23ffffff;}",
        "</style></head><body>",
        "<div id='hero'>Hero</div>",
        "<div id='spacer'></div>",
        "<footer id='footer'>Footer</footer>",
        "</body></html>"
    );
    page.goto(html).expect("navigate to screenshot fixture");

    let limits = ScreenshotLimits::default();

    // 1. Viewport capture matches the 640x400 viewport.
    let viewport = page
        .capture_screenshot_mode(&ScreenshotMode::Viewport, &limits)
        .expect("capture viewport screenshot");
    assert_valid_png_capture(&viewport);
    assert_eq!((viewport.width, viewport.height), (640, 400));
    assert_eq!(viewport.clip, None);
    assert_eq!(viewport.tile_count, 1);

    // 2. Clip capture matches the requested 240x160 rectangle.
    let clip_rect = Rect {
        x: 20.0,
        y: 20.0,
        width: 240.0,
        height: 160.0,
    };
    let clipped = page
        .capture_screenshot_mode(&ScreenshotMode::Clip(clip_rect), &limits)
        .expect("capture clipped screenshot");
    assert_valid_png_capture(&clipped);
    assert_eq!((clipped.width, clipped.height), (240, 160));
    assert_eq!(clipped.clip, Some(clip_rect));

    // 3. Full-page capture exceeds the 400px viewport height.
    let full_page = page
        .capture_screenshot_mode(&ScreenshotMode::FullPage, &limits)
        .expect("capture full-page screenshot");
    assert_valid_png_capture(&full_page);
    assert_eq!(full_page.width, 640);
    assert!(
        full_page.height >= 1_100,
        "expected full-page height >= 1100, got {}",
        full_page.height
    );

    // 4. Stitched capture records multiple tiles and restores scroll position.
    let stitched = page
        .capture_screenshot_mode(&ScreenshotMode::Stitched, &limits)
        .expect("capture stitched screenshot");
    assert_valid_png_capture(&stitched);
    assert!(
        stitched.tile_count >= 2,
        "expected stitched capture to record multiple tiles, got {}",
        stitched.tile_count
    );
    let restored_scroll_y = page
        .eval("window.scrollY")
        .expect("read scrollY after stitch")
        .as_f64()
        .unwrap_or(-1.0);
    assert!(
        restored_scroll_y.abs() < 1.0,
        "expected scrollY restored to 0, got {restored_scroll_y}"
    );

    // 5. Element capture resolves #hero (200x120) and rejects missing selectors.
    let element = page
        .capture_screenshot_mode(
            &ScreenshotMode::Element {
                selector: "#hero".to_owned(),
            },
            &limits,
        )
        .expect("capture #hero element screenshot");
    assert_valid_png_capture(&element);
    assert_eq!((element.width, element.height), (200, 120));
    assert!(element.clip.is_some());

    let missing = page
        .capture_screenshot_mode(
            &ScreenshotMode::Element {
                selector: "#does-not-exist".to_owned(),
            },
            &limits,
        )
        .expect_err("missing selector must return SelectorNotFound");
    assert!(matches!(missing, BrowserError::SelectorNotFound(_)));
}
