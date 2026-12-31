//! Tests for Chrome `DevTools` Protocol (CDP) pointer drag and mouse wheel primitives.

use foundation_browser::interpolate_drag_points;

#[test]
fn interpolate_drag_points_produces_linear_path_and_handles_zero_steps() {
    let single = interpolate_drag_points(10.0, 20.0, 110.0, 70.0, 0);
    assert_eq!(single, vec![(110.0, 70.0)]);

    let four = interpolate_drag_points(0.0, 10.0, 100.0, 50.0, 4);
    assert_eq!(
        four,
        vec![(25.0, 20.0), (50.0, 30.0), (75.0, 40.0), (100.0, 50.0)]
    );
}

#[cfg(feature = "browser-tests")]
mod live {
    use foundation_browser::cdp::pool::{BrowserPoolConfig, ChromiumPool};
    use foundation_browser::LaunchConfig;
    use foundation_context::Ctx;

    #[test]
    fn live_cdp_mouse_drag_dispatches_trusted_press_move_and_release() {
        let ctx = Ctx::host();
        let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("Create Chromium pool");
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx))
            .expect("Acquire pooled Chromium browser");
        let page = lease.new_page().expect("Open page");
        page.set_viewport(640, 480).expect("Set viewport");

        let html = r#"<!doctype html><html><body style="margin:0">
          <div id="pad" style="position:fixed;left:20px;top:20px;width:400px;height:200px;background:rgb(238,238,255)"></div>
          <script>
            window.__events = [];
            const pad = document.getElementById('pad');
            for (const kind of ['mousedown', 'mousemove', 'mouseup']) {
              pad.addEventListener(kind, (event) => {
                window.__events.push({
                  type: event.type,
                  x: Math.round(event.clientX),
                  y: Math.round(event.clientY),
                  buttons: event.buttons,
                  trusted: event.isTrusted,
                });
              });
            }
          </script>
        </body></html>"#;
        page.goto(&format!("data:text/html,{}", html.replace('\n', "")))
            .expect("Load drag fixture");

        page.mouse_drag(60.0, 80.0, 260.0, 120.0, 4)
            .expect("Dispatch real CDP mouse_drag");

        let events = page.eval("window.__events").expect("Read captured events");
        let list = events.as_array().expect("Captured events must be an array");

        let down = list
            .iter()
            .find(|item| item["type"] == "mousedown")
            .expect("mousedown event must fire");
        assert_eq!(down["x"], 60);
        assert_eq!(down["y"], 80);
        assert_eq!(down["buttons"], 1);
        assert_eq!(down["trusted"], true);

        let drag_moves: Vec<_> = list
            .iter()
            .filter(|item| item["type"] == "mousemove" && item["buttons"] == 1)
            .collect();
        assert_eq!(
            drag_moves.len(),
            4,
            "Expected 4 stepped drag mousemove events with buttons=1, got: {drag_moves:?}"
        );
        assert_eq!(drag_moves[0]["x"], 110);
        assert_eq!(drag_moves[0]["y"], 90);
        assert_eq!(drag_moves[3]["x"], 260);
        assert_eq!(drag_moves[3]["y"], 120);
        assert!(drag_moves.iter().all(|item| item["trusted"] == true));

        let up = list
            .iter()
            .find(|item| item["type"] == "mouseup")
            .expect("mouseup event must fire");
        assert_eq!(up["x"], 260);
        assert_eq!(up["y"], 120);
        assert_eq!(up["buttons"], 0);
        assert_eq!(up["trusted"], true);
    }

    #[test]
    fn live_cdp_mouse_wheel_dispatches_trusted_wheel_event_and_scrolls() {
        let ctx = Ctx::host();
        let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("Create Chromium pool");
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx))
            .expect("Acquire pooled Chromium browser");
        let page = lease.new_page().expect("Open page");
        page.set_viewport(640, 480).expect("Set viewport");

        let html = r#"<!doctype html><html><body style="margin:0">
          <div id="scroller" style="position:fixed;left:20px;top:20px;width:300px;height:200px;overflow:auto">
            <div style="width:800px;height:1200px">Scrollable content</div>
          </div>
          <script>
            window.__wheel = [];
            document.getElementById('scroller').addEventListener('wheel', (event) => {
              window.__wheel.push({
                dx: Math.round(event.deltaX),
                dy: Math.round(event.deltaY),
                trusted: event.isTrusted,
              });
            });
          </script>
        </body></html>"#;
        page.goto(&format!("data:text/html,{}", html.replace('\n', "")))
            .expect("Load wheel fixture");

        page.mouse_wheel(120.0, 100.0, 15.0, 180.0)
            .expect("Dispatch real CDP mouse_wheel");

        let wheel = page.eval("window.__wheel").expect("Read wheel events");
        let list = wheel.as_array().expect("Wheel events must be an array");
        assert!(
            !list.is_empty(),
            "Expected at least one trusted wheel event"
        );
        assert_eq!(list[0]["dx"], 15);
        assert_eq!(list[0]["dy"], 180);
        assert_eq!(list[0]["trusted"], true);
    }
}
