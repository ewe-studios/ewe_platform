import CoreGraphics
import EweWire
import SwiftUI
import XCTest

@testable import EweUI

@MainActor
final class NavigationStateTests: XCTestCase {
  func testScrollPositionStorePreservesClampsEvictsAndClearsOffsets() {
    let store = EweScrollPositionStore(maxEntries: 2)
    XCTAssertEqual(store.offset(for: "component-results-scroll"), .zero)

    store.save(CGPoint(x: 12, y: 480), for: "a")
    store.save(CGPoint(x: 0, y: 240), for: "b")
    XCTAssertEqual(store.offset(for: "a"), CGPoint(x: 12, y: 480))
    store.save(CGPoint(x: 0, y: 600), for: "c")
    // "a" was accessed after "b", so "b" is evicted by LRU.
    XCTAssertEqual(store.offset(for: "a"), CGPoint(x: 12, y: 480))
    XCTAssertEqual(store.offset(for: "b"), .zero)
    XCTAssertEqual(store.offset(for: "c"), CGPoint(x: 0, y: 600))

    store.save(CGPoint(x: -10, y: -40), for: "c")
    XCTAssertEqual(store.offset(for: "c"), .zero)

    store.clear("a")
    XCTAssertEqual(store.offset(for: "a"), .zero)

    store.clearAll()
    XCTAssertEqual(store.offset(for: "c"), .zero)
  }

  func testStorageKeyScopesReusedScrollViewsGenerically() {
    XCTAssertNil(EweScrollPositionStore.storageKey(scrollId: nil, navigationScope: "Dialog"))
    XCTAssertEqual(
      EweScrollPositionStore.storageKey(scrollId: "results-scroll", navigationScope: nil),
      "results-scroll"
    )
    XCTAssertEqual(
      EweScrollPositionStore.storageKey(scrollId: "detail-scroll", navigationScope: "Dialog"),
      "detail-scroll::Dialog"
    )
    XCTAssertNotEqual(
      EweScrollPositionStore.storageKey(scrollId: "detail-scroll", navigationScope: "Dialog"),
      EweScrollPositionStore.storageKey(scrollId: "detail-scroll", navigationScope: "Tabs")
    )
  }

  func testFindBackButtonSkipsHiddenAndDisabledNodesAndFindsPanelBackOrShowCatalog() {
    let store = NodeStore()
    let container = NodeRecord(2, .stack)
    let back = NodeRecord(3, .toolbarButton)
    back.props[.id] = .text("panel-back")
    back.actions[.tap] = "server:select_explorer_panel"
    container.children = [3]
    container.props[.hidden] = .bool(true)
    store.records[2] = container
    store.records[3] = back

    XCTAssertNil(EweNavigationHelper.findBackButton(in: [container], store: store))

    container.props[.hidden] = .bool(false)
    XCTAssertEqual(EweNavigationHelper.findBackButton(in: [container], store: store)?.id, 3)

    back.props[.enabled] = .bool(false)
    XCTAssertNil(EweNavigationHelper.findBackButton(in: [container], store: store))

    let storyBack = NodeRecord(4, .button)
    storyBack.props[.id] = .text("show-catalog")
    storyBack.actions[.tap] = "server:component_catalog"
    container.children.append(4)
    store.records[4] = storyBack
    XCTAssertEqual(EweNavigationHelper.findBackButton(in: [container], store: store)?.id, 4)
  }

  func testEdgeSwipeBackGestureThresholdSupportsLtrAndRtl() {
    XCTAssertTrue(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 12,
        translation: CGSize(width: 90, height: 10),
        layoutDirection: .leftToRight
      )
    )
    XCTAssertFalse(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 120,
        translation: CGSize(width: 90, height: 10),
        layoutDirection: .leftToRight
      )
    )
    XCTAssertFalse(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 10,
        translation: CGSize(width: 35, height: 5),
        layoutDirection: .leftToRight
      )
    )
    XCTAssertFalse(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 10,
        translation: CGSize(width: 70, height: 80),
        layoutDirection: .leftToRight
      )
    )
    XCTAssertTrue(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 380,
        translation: CGSize(width: -90, height: 10),
        layoutDirection: .rightToLeft,
        containerWidth: 393
      )
    )
    XCTAssertFalse(
      EweNavigationHelper.shouldTriggerEdgeSwipeBack(
        startX: 12,
        translation: CGSize(width: 90, height: 10),
        layoutDirection: .rightToLeft,
        containerWidth: 393
      )
    )
  }

  func testHasOpenModalDetectsVisibleModalSheetAndOverlayOnly() {
    let store = NodeStore()
    let modal = NodeRecord(2, .modal)
    modal.props[.hidden] = .bool(true)
    let sheet = NodeRecord(3, .bottomSheet)
    sheet.props[.hidden] = .bool(true)
    let overlay = NodeRecord(4, .overlay)
    overlay.props[.hidden] = .bool(true)
    store.records[1]?.children = [2, 3, 4]
    store.records[2] = modal
    store.records[3] = sheet
    store.records[4] = overlay

    XCTAssertFalse(EweNavigationHelper.hasOpenModal(in: store))

    overlay.props[.hidden] = .bool(false)
    XCTAssertTrue(EweNavigationHelper.hasOpenModal(in: store))
    overlay.props[.hidden] = .bool(true)

    sheet.props[.hidden] = .bool(false)
    XCTAssertTrue(EweNavigationHelper.hasOpenModal(in: store))
    sheet.props[.hidden] = .bool(true)

    modal.props[.hidden] = .bool(false)
    XCTAssertTrue(EweNavigationHelper.hasOpenModal(in: store))
  }

  #if os(iOS)
    func testScrollOffsetPersistenceSavesOldKeyBeforeSwitchAndResetsReusedScrollView() {
      let store = EweScrollPositionStore()
      let scrollView = UIScrollView(frame: CGRect(x: 0, y: 0, width: 320, height: 400))
      scrollView.contentSize = CGSize(width: 320, height: 1600)
      let probe = EweScrollOffsetPersistence.ProbeView(frame: .zero)
      scrollView.addSubview(probe)

      let coordinator = EweScrollOffsetPersistence.Coordinator(store: store, currentKey: "detail::Dialog")
      coordinator.reattach(from: probe)

      // Scroll Route A to y = 300.
      scrollView.setContentOffset(CGPoint(x: 0, y: 300), animated: false)
      XCTAssertEqual(store.offset(for: "detail::Dialog").y, 300, accuracy: 0.5)

      // Switch reused UIScrollView to Route B (fresh .zero offset).
      coordinator.update(from: probe, key: "detail::Tabs", store: store)
      XCTAssertEqual(store.offset(for: "detail::Dialog").y, 300, accuracy: 0.5)
      XCTAssertEqual(store.offset(for: "detail::Tabs"), .zero)
      XCTAssertEqual(scrollView.contentOffset, .zero)

      // Switch back to Route A and verify Route A restores y = 300 while Route B stays .zero.
      coordinator.update(from: probe, key: "detail::Dialog", store: store)
      let restored = expectation(description: "Restore Route A offset")
      DispatchQueue.main.async {
        restored.fulfill()
      }
      wait(for: [restored], timeout: 1.0)
      XCTAssertEqual(scrollView.contentOffset.y, 300, accuracy: 0.5)
      XCTAssertEqual(store.offset(for: "detail::Tabs"), .zero)

      coordinator.detach()
    }
  #endif
}
