#if os(iOS)
  import SwiftUI
  import UIKit

  /// Display the system search field at the position specified by the application.
  @MainActor struct EweSearchField: UIViewRepresentable {
    let node: NodeRecord
    let bridge: EventBridge

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> UISearchBar {
      let bar = UISearchBar()
      bar.searchBarStyle = .minimal
      bar.autocapitalizationType = .none
      bar.returnKeyType = .search
      bar.searchTextField.font = .preferredFont(forTextStyle: .body)
      bar.searchTextField.adjustsFontForContentSizeCategory = true
      bar.delegate = context.coordinator
      return bar
    }

    func updateUIView(_ bar: UISearchBar, context: Context) {
      let coordinator = context.coordinator
      coordinator.field = self
      bar.placeholder = node.props[.placeholder]?.description
      bar.searchTextField.accessibilityLabel = node.props[.a11yLabel]?.description
      bar.searchTextField.isEnabled = node.isEnabled
      if coordinator.edits.apply(node.value, editing: bar.searchTextField.isFirstResponder),
        bar.text != node.value
      {
        bar.text = node.value
      }
    }

    func sizeThatFits(_ proposal: ProposedViewSize, uiView: UISearchBar, context: Context) -> CGSize? {
      Self.fittingSize(for: proposal.width, in: uiView)
    }

    static func fittingSize(for proposedWidth: CGFloat?, in bar: UISearchBar) -> CGSize {
      let finiteWidth = proposedWidth.flatMap { $0.isFinite ? $0 : nil }
      // UIKit uses finite fitting widths for the ideal size and the largest size.
      let fittingWidth = finiteWidth ?? (proposedWidth == nil
        ? UIView.layoutFittingCompressedSize.width
        : UIView.layoutFittingExpandedSize.width)
      let fitted = bar.sizeThatFits(CGSize(width: fittingWidth, height: .greatestFiniteMagnitude))
      return CGSize(width: finiteWidth ?? fitted.width, height: fitted.height)
    }

    /// Keep a newer local edit when the model returns an earlier query.
    struct Edits {
      private var model: String?
      var pending: String?

      mutating func apply(_ value: String, editing: Bool) -> Bool {
        if editing, let pending, pending != value { return false }
        pending = nil
        guard value != model else { return false }
        model = value
        return true
      }
    }

    @MainActor final class Coordinator: NSObject, UISearchBarDelegate {
      var field: EweSearchField
      var edits = Edits()
      init(_ field: EweSearchField) { self.field = field }

      func searchBar(_ searchBar: UISearchBar, textDidChange text: String) {
        edits.pending = text
        field.bridge.send(.change, node: field.node.id, value: text)
      }

      func searchBarSearchButtonClicked(_ searchBar: UISearchBar) {
        searchBar.resignFirstResponder()
        if field.node.actions[.submit] != nil {
          field.bridge.send(.submit, node: field.node.id, value: searchBar.text ?? "")
        }
      }
    }
  }
#endif
