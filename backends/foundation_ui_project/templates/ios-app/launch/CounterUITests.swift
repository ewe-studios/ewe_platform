import XCTest

final class CounterUITests: XCTestCase {
    @MainActor
    func testCounter() throws {
        continueAfterFailure = false
        let environment = ProcessInfo.processInfo.environment
        let title = try XCTUnwrap(environment["EWE_COUNTER_TITLE"])
        let label = try XCTUnwrap(environment["EWE_COUNTER_BUTTON"])
        let counts = try XCTUnwrap(environment["EWE_COUNTER_VALUES"]).split(separator: ",")
        XCTAssertFalse(counts.isEmpty)
        let app = XCUIApplication()
{% if HOST == "server" %}        app.launchEnvironment["EWE_SERVER"] = try XCTUnwrap(environment["EWE_COUNTER_SERVER"])
        app.launchEnvironment["EWE_SERVER_ACTIONS"] = "increment"
{% endif %}        app.launch()
        let button = app.buttons[label]
        for (step, count) in counts.enumerated() {
            if step > 0 { button.tap() }
            for item in [button, app.staticTexts[title], app.staticTexts[String(count)]] {
                XCTAssertTrue(item.waitForExistence(timeout: executionTimeAllowance))
                XCTAssertTrue(item.isHittable)
            }
            let capture = XCTAttachment(screenshot: app.screenshot())
            capture.name = "step-\(step)"
            capture.lifetime = .keepAlways
            add(capture)
        }
    }
}
