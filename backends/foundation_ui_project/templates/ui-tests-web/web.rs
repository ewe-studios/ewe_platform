use super::{Result, Scenario};
use foundation_browser::web;

pub fn run(scenario: Scenario) -> Result {
    let captures = super::captures("web")?;
    #[cfg(unix)]
    let server = {
        use foundation_browser::test::{Encoding, PageSource, StaticMount, TestServer};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/dist");
        let index = dir.join("index.html");
        if !index.is_file() {
            return Err("Run ewe_ui build --target web before the browser test".into());
        }
        TestServer::start(
            "127.0.0.1:0",
            PageSource::File(index),
            &[StaticMount { mount: "/".into(), dir }],
            vec![],
            Encoding::Frame,
            false,
        )?
    };
    #[cfg(unix)]
    let url = server.url();
    #[cfg(not(unix))]
    let url = std::env::var("EWE_WEB_URL").expect("Serve web/dist and set EWE_WEB_URL");
    let browser = web::launch(foundation_core::env::host())?;
    let page = browser.new_page()?;
    page.goto(&url)?;
    let button = page.locator("button:enabled");
    let count = page.locator("output");
    let title = page.locator("h1");
    for (step, expected) in scenario.counts.iter().enumerate() {
        if step > 0 {
            button.click()?;
        }
        button.expect().to_be_visible()?;
        button.expect().to_have_text(scenario.button)?;
        title.expect().to_be_visible()?;
        title.expect().to_have_text(scenario.title)?;
        count.expect().to_be_visible()?;
        count.expect().to_have_text(expected)?;
        page.screenshot(captures.join(format!("step-{step}.png")))?;
    }
    drop(page);
    browser.close()?;
    Ok(())
}
