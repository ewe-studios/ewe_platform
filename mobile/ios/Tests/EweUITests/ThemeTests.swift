import Foundation
import XCTest
@testable import EweUI

final class ThemeTests: XCTestCase {
  func testThemeLoadsNamedBundleResourceAndReportsMissingOrInvalidData() throws {
    let theme = try EweTheme(
      resource: "valid-theme", bundle: .module, subdirectory: "ThemeFixtures")
    XCTAssertEqual(theme.values("text-primary", dark: false), ["color": "#112233"])
    XCTAssertThrowsError(try EweTheme(
      resource: "missing-theme", bundle: .module, subdirectory: "ThemeFixtures")) { error in
      guard case ThemeResourceError.missing("missing-theme") = error else {
        return XCTFail("Unexpected missing resource error: \(error)")
      }
    }
    XCTAssertThrowsError(try EweTheme(
      resource: "invalid-theme", bundle: .module, subdirectory: "ThemeFixtures")) { error in
      XCTAssertTrue(error is DecodingError)
    }
  }

  func testPlatformClassesOverrideSharedValuesInBothAppearances() throws {
    let json = """
      {"text-primary":{"color":["#112233","#aabbcc"]},"p-md":{"padding":["16px","16px"]},
       "p-lg":{"padding":["24px","24px"]},"p-relative":{"padding":["20%","20%"]}}
      """
    let theme = try EweTheme(manifest: Data(json.utf8))
    let classes = "ios-p-lg web-only p-md ios-p-relative text-primary android-p-sm"
    XCTAssertEqual(theme.values(classes, dark: false), ["color":"#112233", "padding":"24px"])
    XCTAssertEqual(theme.values(classes, dark: true), ["color":"#aabbcc", "padding":"24px"])
  }
}
