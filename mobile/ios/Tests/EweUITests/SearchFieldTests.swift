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

    @MainActor private func makeSearchBar() -> UISearchBar {
      let bar = UISearchBar()
      bar.searchBarStyle = .minimal
      return bar
    }
  }
#endif
