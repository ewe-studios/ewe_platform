#if os(iOS)
  import UIKit
  import XCTest

  @testable import EweUI

  final class SearchFieldTests: XCTestCase {
    @MainActor func testUnspecifiedWidthUsesTheNativeIdealFit() {
      let bar = makeSearchBar()
      let nativeWidth = UIView.layoutFittingCompressedSize.width
      let expected = bar.sizeThatFits(CGSize(width: nativeWidth, height: .greatestFiniteMagnitude))
      let size = EweSearchField.fittingSize(for: nil, in: bar)

      XCTAssertGreaterThan(size.width, 0)
      XCTAssertTrue(size.width.isFinite)
      XCTAssertEqual(size, expected)
    }

    @MainActor func testInfiniteWidthUsesTheNativeExpandedFit() {
      let bar = makeSearchBar()
      let nativeWidth = UIView.layoutFittingExpandedSize.width
      let expected = bar.sizeThatFits(CGSize(width: nativeWidth, height: .greatestFiniteMagnitude))
      let size = EweSearchField.fittingSize(for: .infinity, in: bar)

      XCTAssertGreaterThan(size.width, 0)
      XCTAssertTrue(size.width.isFinite)
      XCTAssertEqual(size, expected)
    }

    @MainActor func testFiniteWidthKeepsTheProposedWidth() {
      let bar = makeSearchBar()
      let width: CGFloat = 320
      let height = bar.sizeThatFits(CGSize(width: width, height: .greatestFiniteMagnitude)).height
      let size = EweSearchField.fittingSize(for: width, in: bar)

      XCTAssertEqual(size, CGSize(width: width, height: height))
    }

    @MainActor func testEditingKeepsTheNewestQueryUntilTheModelCatchesUp() {
      var edits = EweSearchField.Edits()
      XCTAssertTrue(edits.apply("", editing: false))
      edits.pending = "Avatar"
      XCTAssertFalse(edits.apply("A", editing: true))
      XCTAssertFalse(edits.apply("Avat", editing: true))
      XCTAssertTrue(edits.apply("Avatar", editing: true))
      XCTAssertTrue(edits.apply("", editing: true))
    }

    @MainActor func testClearingTheFieldRejectsAnEarlierResult() {
      var edits = EweSearchField.Edits()
      XCTAssertTrue(edits.apply("Av", editing: true))
      edits.pending = ""
      XCTAssertFalse(edits.apply("Avatar", editing: true))
      XCTAssertTrue(edits.apply("", editing: true))
      edits.pending = "A"
      XCTAssertTrue(edits.apply("Updated", editing: false))
    }

    @MainActor private func makeSearchBar() -> UISearchBar {
      let bar = UISearchBar()
      bar.searchBarStyle = .minimal
      return bar
    }
  }
#endif
