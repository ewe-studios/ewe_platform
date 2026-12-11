import XCTest

@testable import EweObservationSupport

final class ObservationValidationTests: XCTestCase {
  func testNamedTextRequestAcceptsAChangeForARequestedName() throws {
    let request = NamedTextRequest(
      names: ["local-hello", "shared-hello"],
      changing: NamedTextChange(name: "shared-hello", previous: "hello")
    )

    XCTAssertNoThrow(try request.validate())
  }

  func testNamedTextRequestRejectsEmptyNames() {
    XCTAssertThrowsError(try NamedTextRequest(names: []).validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .emptyNames)
    }
  }

  func testNamedTextRequestRejectsAnEmptyIdentifier() {
    XCTAssertThrowsError(try NamedTextRequest(names: [""]).validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .emptySelectorName)
    }
  }

  func testNamedTextRequestRejectsDuplicateNames() {
    XCTAssertThrowsError(try NamedTextRequest(names: ["hello", "hello"]).validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .duplicateNames(["hello"]))
    }
  }

  func testNamedTextRequestRejectsAnUnknownChangeName() {
    let request = NamedTextRequest(
      names: ["local-hello"],
      changing: NamedTextChange(name: "shared-hello", previous: "hello")
    )

    XCTAssertThrowsError(try request.validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .unknownChangeName("shared-hello"))
    }
  }

  func testDesktopRequestRejectsAMissingChangeTarget() {
    let request = DesktopObservationRequest(
      window: nil,
      required: [ElementSelector(id: "shared-hello", role: .text, requireBounds: true)],
      absent: [],
      textChange: TextChange(name: "missing", previous: "hello"),
      capture: nil,
      pixels: [],
      timeoutMillis: 1
    )

    XCTAssertThrowsError(try request.validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .unknownChangeName("missing"))
    }
  }

  func testDesktopRequestRejectsPixelCoordinatesOutsideTheImage() {
    let request = DesktopObservationRequest(
      window: nil,
      required: [],
      absent: [],
      textChange: nil,
      capture: nil,
      pixels: [PixelSample(xPercent: 100, yPercent: 50, colors: [[0, 0, 0]], tolerance: 0)],
      timeoutMillis: 1
    )

    XCTAssertThrowsError(try request.validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .invalidPixelCoordinate(100, 50))
    }
  }

  func testDesktopRequestRejectsColorValuesWithTheWrongChannelCount() {
    let request = DesktopObservationRequest(
      window: nil,
      required: [],
      absent: [],
      textChange: nil,
      capture: nil,
      pixels: [PixelSample(xPercent: 50, yPercent: 50, colors: [[0, 0]], tolerance: 0)],
      timeoutMillis: 1
    )

    XCTAssertThrowsError(try request.validate()) { error in
      XCTAssertEqual(error as? ObservationValidationError, .invalidPixelColor)
    }
  }
}
