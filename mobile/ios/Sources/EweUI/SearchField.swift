#if os(iOS)
  import SwiftUI
  import UIKit

  /// Display the system search field at the position specified by the application.
  @MainActor struct EweSearchField: UIViewRepresentable {
    let node: NodeRecord
    let bridge: EventBridge
    @Environment(\.eweDesignStyle) private var designStyle
    @Environment(\.colorScheme) private var colorScheme

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> UISearchBar {
      let bar = UISearchBar()
      bar.searchBarStyle = .minimal
      bar.backgroundImage = UIImage()
      bar.backgroundColor = .clear
      bar.isTranslucent = true
      bar.autocapitalizationType = .none
      bar.returnKeyType = .search
      bar.searchTextField.font = .preferredFont(forTextStyle: .body)
      bar.searchTextField.adjustsFontForContentSizeCategory = true
      bar.delegate = context.coordinator
      applyAppearance(to: bar)
      return bar
    }

    func updateUIView(_ bar: UISearchBar, context: Context) {
      let coordinator = context.coordinator
      coordinator.field = self
      bar.placeholder = node.props[.placeholder]?.description
      bar.searchTextField.accessibilityLabel = node.props[.a11yLabel]?.description
      bar.searchTextField.isEnabled = node.isEnabled
      applyAppearance(to: bar)
      if coordinator.edits.apply(node.value, editing: bar.searchTextField.isFirstResponder),
        bar.text != node.value
      {
        bar.text = node.value
      }
    }

    private func applyAppearance(to bar: UISearchBar) {
      bar.searchBarStyle = .minimal
      bar.backgroundImage = UIImage()
      bar.backgroundColor = .clear
      let field = bar.searchTextField
      if designStyle == .appleIOS {
        field.backgroundColor = .tertiarySystemFill
        field.layer.borderWidth = 0
        field.layer.borderColor = nil
        field.layer.cornerRadius = 0
      } else {
        let dark = colorScheme == .dark
        field.backgroundColor = dark
          ? UIColor(red: 0x18 / 255.0, green: 0x18 / 255.0, blue: 0x1B / 255.0, alpha: 1)
          : UIColor(red: 0xF7 / 255.0, green: 0xF7 / 255.0, blue: 0xFA / 255.0, alpha: 1)
        field.layer.cornerRadius = 12
        field.layer.masksToBounds = true
        field.layer.borderWidth = 1
        field.layer.borderColor = (dark
          ? UIColor(red: 0x27 / 255.0, green: 0x27 / 255.0, blue: 0x2A / 255.0, alpha: 1)
          : UIColor(red: 0xC4 / 255.0, green: 0xC6 / 255.0, blue: 0xCE / 255.0, alpha: 1)).cgColor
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
