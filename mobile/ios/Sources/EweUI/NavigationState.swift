import EweWire
import Foundation
import SwiftUI

#if os(iOS)
  import UIKit
#endif

private struct EweNavigationScopeKey: EnvironmentKey {
  static let defaultValue: String? = nil
}

extension EnvironmentValues {
  /// Optional route scope provided by the active navigation page to distinguish reused scroll views.
  var eweNavigationScope: String? {
    get { self[EweNavigationScopeKey.self] }
    set { self[EweNavigationScopeKey.self] = newValue }
  }
}

/// Stores bounded scroll offsets across route transitions within a host session.
///
/// The default cap of 64 entries bounds in-memory state per session with least-recently-used
/// eviction.
@MainActor public final class EweScrollPositionStore {
  public let maxEntries: Int
  private var offsets: [String: CGPoint] = [:]
  private var accessOrder: [String] = []

  public init(maxEntries: Int = 64) {
    self.maxEntries = max(0, maxEntries)
  }

  /// Build a generic storage key for a named scroll view within an optional navigation scope.
  public static func storageKey(scrollId: String?, navigationScope: String?) -> String? {
    guard let scrollId, !scrollId.isEmpty else { return nil }
    guard let scope = navigationScope, !scope.isEmpty else { return scrollId }
    return "\(scrollId)::\(scope)"
  }

  /// Return the saved scroll offset for `key`, or `.zero` when absent.
  public func offset(for key: String) -> CGPoint {
    guard let value = offsets[key] else { return .zero }
    touch(key)
    return value
  }

  /// Save a non-negative scroll offset for `key`, evicting the oldest entry above `maxEntries`.
  public func save(_ offset: CGPoint, for key: String) {
    guard maxEntries > 0 else {
      clearAll()
      return
    }
    offsets[key] = CGPoint(x: max(0, offset.x), y: max(0, offset.y))
    touch(key)
    while accessOrder.count > maxEntries {
      let oldest = accessOrder.removeFirst()
      offsets.removeValue(forKey: oldest)
    }
  }

  /// Remove the saved scroll offset for `key`.
  public func clear(_ key: String) {
    offsets.removeValue(forKey: key)
    accessOrder.removeAll { $0 == key }
  }

  /// Remove all saved scroll offsets.
  public func clearAll() {
    offsets.removeAll()
    accessOrder.removeAll()
  }

  private func touch(_ key: String) {
    accessOrder.removeAll { $0 == key }
    accessOrder.append(key)
  }
}

/// Resolves in-app back navigation actions and edge-swipe back gestures.
@MainActor public enum EweNavigationHelper {
  private static let backActionIds: Set<String> = ["panel-back", "show-catalog"]

  /// Find the first visible, enabled in-app back button in `nodes`.
  public static func findBackButton(in nodes: [NodeRecord], store: NodeStore) -> NodeRecord? {
    for node in nodes {
      if node.props[.hidden] == .bool(true) { continue }
      let isEnabled = node.props[.enabled] != .bool(false)
      let idName = node.props[.id]?.description
      let isBackKind = node.kind == .toolbarButton || node.kind == .button
      if isEnabled, isBackKind, let idName, backActionIds.contains(idName),
        node.actions[.tap] != nil
      {
        return node
      }
      let children = node.children.compactMap(store.record)
      if let found = findBackButton(in: children, store: store) {
        return found
      }
    }
    return nil
  }

  /// Return true when a visible modal, confirmation dialog, bottom sheet, or overlay is open.
  public static func hasOpenModal(in store: NodeStore, rootId: UInt32 = 1) -> Bool {
    var stack: [UInt32] = [rootId]
    while let id = stack.popLast() {
      guard let node = store.record(id) else { continue }
      if node.props[.hidden] == .bool(true) { continue }
      if node.kind == .modal || node.kind == .confirmationDialog || node.kind == .bottomSheet
        || node.kind == .overlay
      {
        return true
      }
      stack.append(contentsOf: node.children)
    }
    return false
  }

  /// Evaluate whether a horizontal drag starting near the leading edge triggers back navigation.
  ///
  /// In left-to-right layouts the leading edge is x in `[0, edgeWidth]` with positive width.
  /// In right-to-left layouts the leading edge is x in `[containerWidth - edgeWidth, containerWidth]`
  /// with negative width.
  public static func shouldTriggerEdgeSwipeBack(
    startX: CGFloat,
    translation: CGSize,
    layoutDirection: LayoutDirection = .leftToRight,
    containerWidth: CGFloat = 0,
    edgeWidth: CGFloat = 32,
    minHorizontalDistance: CGFloat = 60
  ) -> Bool {
    let horizontalDominates = abs(translation.width) > abs(translation.height) * 1.5
    guard horizontalDominates else { return false }
    switch layoutDirection {
    case .leftToRight:
      return startX >= 0
        && startX <= edgeWidth
        && translation.width >= minHorizontalDistance
    case .rightToLeft:
      return containerWidth > 0
        && startX >= containerWidth - edgeWidth
        && startX <= containerWidth
        && translation.width <= -minHorizontalDistance
    @unknown default:
      return false
    }
  }
}

#if os(iOS)
  /// Persists and restores the enclosing `UIScrollView` content offset for a named scroll view.
  struct EweScrollOffsetPersistence: UIViewRepresentable {
    let key: String?
    let store: EweScrollPositionStore

    func makeCoordinator() -> Coordinator {
      Coordinator(store: store, currentKey: key)
    }

    func makeUIView(context: Context) -> ProbeView {
      let view = ProbeView()
      view.isUserInteractionEnabled = false
      view.backgroundColor = .clear
      view.onSuperviewChange = { [weak coordinator = context.coordinator] probe in
        coordinator?.reattach(from: probe)
      }
      return view
    }

    func updateUIView(_ uiView: ProbeView, context: Context) {
      context.coordinator.update(from: uiView, key: key, store: store)
    }

    static func dismantleUIView(_ uiView: ProbeView, coordinator: Coordinator) {
      coordinator.detach()
    }

    final class ProbeView: UIView {
      var onSuperviewChange: ((ProbeView) -> Void)?

      override func didMoveToWindow() {
        super.didMoveToWindow()
        onSuperviewChange?(self)
      }

      override func didMoveToSuperview() {
        super.didMoveToSuperview()
        onSuperviewChange?(self)
      }
    }

    @MainActor final class Coordinator {
      private var store: EweScrollPositionStore
      private var currentKey: String?
      private weak var scrollView: UIScrollView?
      private var offsetObservation: NSKeyValueObservation?
      private var sizeObservation: NSKeyValueObservation?
      private var pendingRestore: CGPoint?

      init(store: EweScrollPositionStore, currentKey: String?) {
        self.store = store
        self.currentKey = currentKey
      }

      func update(from probe: ProbeView, key: String?, store: EweScrollPositionStore) {
        let storeChanged = self.store !== store
        let keyChanged = self.currentKey != key
        if storeChanged || keyChanged {
          detach()
          self.store = store
          self.currentKey = key
          reattach(from: probe)
        } else if scrollView == nil {
          reattach(from: probe)
        }
      }

      func reattach(from probe: ProbeView) {
        detach()
        guard let key = currentKey, !key.isEmpty else { return }
        var current: UIView? = probe.superview
        while let view = current {
          if let found = view as? UIScrollView {
            bind(found, key: key)
            return
          }
          current = view.superview
        }
      }

      private func isUserInteracting(_ scrollView: UIScrollView) -> Bool {
        scrollView.isDragging || scrollView.isTracking || scrollView.isDecelerating
      }

      private func bind(_ scrollView: UIScrollView, key: String) {
        self.scrollView = scrollView
        let saved = store.offset(for: key)
        if saved.x > 0 || saved.y > 0 {
          pendingRestore = saved
        } else {
          pendingRestore = nil
          if scrollView.contentOffset != .zero {
            scrollView.setContentOffset(.zero, animated: false)
          }
        }

        sizeObservation = scrollView.observe(\.contentSize, options: [.new]) {
          [weak self] sv, _ in
          MainActor.assumeIsolated {
            self?.tryRestoreIfNeeded(on: sv)
          }
        }

        offsetObservation = scrollView.observe(\.contentOffset, options: [.new]) {
          [weak self] sv, _ in
          MainActor.assumeIsolated {
            self?.handleOffsetChange(on: sv, key: key)
          }
        }

        DispatchQueue.main.async { [weak self, weak scrollView] in
          guard let self, let scrollView else { return }
          self.tryRestoreIfNeeded(on: scrollView)
        }
      }

      private func tryRestoreIfNeeded(on scrollView: UIScrollView) {
        guard let target = pendingRestore else { return }
        if isUserInteracting(scrollView) {
          pendingRestore = nil
          return
        }
        let maxX = max(0, scrollView.contentSize.width - scrollView.bounds.width)
        let maxY = max(0, scrollView.contentSize.height - scrollView.bounds.height)
        guard (target.y > 0 && maxY > 0) || (target.x > 0 && maxX > 0) else { return }
        let clamped = CGPoint(
          x: min(max(0, target.x), maxX),
          y: min(max(0, target.y), maxY)
        )
        scrollView.setContentOffset(clamped, animated: false)
        let reachedY = target.y <= 0 || maxY >= target.y
        let reachedX = target.x <= 0 || maxX >= target.x
        if reachedX && reachedY {
          pendingRestore = nil
        }
      }

      private func handleOffsetChange(on scrollView: UIScrollView, key: String) {
        if pendingRestore != nil {
          if isUserInteracting(scrollView) {
            pendingRestore = nil
          } else {
            return
          }
        }
        if scrollView.contentSize == .zero && scrollView.contentOffset == .zero {
          return
        }
        store.save(scrollView.contentOffset, for: key)
      }

      func detach() {
        if let scrollView, let key = currentKey, pendingRestore == nil,
          !(scrollView.contentSize == .zero && scrollView.contentOffset == .zero)
        {
          store.save(scrollView.contentOffset, for: key)
        }
        offsetObservation?.invalidate()
        offsetObservation = nil
        sizeObservation?.invalidate()
        sizeObservation = nil
        scrollView = nil
        pendingRestore = nil
      }
    }
  }
#endif
