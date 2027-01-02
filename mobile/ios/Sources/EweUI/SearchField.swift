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

  /// Display a UIKit text field for embedded picker and combobox search bars.
  @MainActor struct EweEmbeddedTextField: View {
    static var uncontrolledDrafts: [String: String] = [:]
    let node: NodeRecord
    let bridge: EventBridge
    var store: NodeStore? = nil
    @State private var holder = FieldHolder()

    @MainActor final class FieldHolder {
      weak var field: UITextField?
    }

    var body: some View {
      EweEmbeddedTextFieldRepresentable(
        node: node, bridge: bridge, store: store, holder: holder
      )
      .contentShape(Rectangle())
      .onTapGesture {
        holder.field?.becomeFirstResponder()
      }
    }
  }

  @MainActor private struct EweEmbeddedTextFieldRepresentable: UIViewRepresentable {
    let node: NodeRecord
    let bridge: EventBridge
    var store: NodeStore? = nil
    let holder: EweEmbeddedTextField.FieldHolder

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> UITextField {
      let field = UITextField()
      holder.field = field
      field.borderStyle = .none
      field.backgroundColor = .clear
      field.autocapitalizationType = .none
      field.autocorrectionType = .no
      field.spellCheckingType = .no
      if #available(iOS 17.0, *) {
        field.inlinePredictionType = .no
      }
      field.returnKeyType = .search
      field.font = .preferredFont(forTextStyle: .subheadline)
      field.adjustsFontForContentSizeCategory = true
      field.isUserInteractionEnabled = true
      field.setContentHuggingPriority(.defaultLow, for: .horizontal)
      field.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
      field.delegate = context.coordinator
      field.addTarget(
        context.coordinator,
        action: #selector(Coordinator.editingChanged(_:)),
        for: .editingChanged
      )
      if node.actions[.change] == nil,
        let nodeId = node.props[.id]?.description,
        let savedDraft = EweEmbeddedTextField.uncontrolledDrafts[nodeId]
      {
        field.text = savedDraft
      }
      return field
    }

    func sizeThatFits(
      _ proposal: ProposedViewSize, uiView: UITextField, context: Context
    ) -> CGSize? {
      let intrinsic = uiView.intrinsicContentSize
      let width = proposal.width ?? max(intrinsic.width, 120)
      let height = max(proposal.height ?? intrinsic.height, max(intrinsic.height, 28))
      return CGSize(width: width, height: height)
    }

    func updateUIView(_ field: UITextField, context: Context) {
      holder.field = field
      let coordinator = context.coordinator
      coordinator.field = self
      field.placeholder = node.props[.placeholder]?.description
      field.accessibilityLabel = node.props[.a11yLabel]?.description
      field.accessibilityIdentifier = node.props[.id]?.description
      field.isEnabled = node.isEnabled
      let isUncontrolled = node.actions[.change] == nil
      if isUncontrolled {
        let nodeId = node.props[.id]?.description
        if let nodeId, let savedDraft = EweEmbeddedTextField.uncontrolledDrafts[nodeId] {
          if !field.isFirstResponder && field.text != savedDraft {
            field.text = savedDraft
          }
        } else if !field.isFirstResponder && field.text != node.value {
          field.text = node.value
        }
        return
      }
      let serverControlled = node.props[.value] != nil
      let previousServer = coordinator.lastServerValue ?? ""
      if serverControlled {
        coordinator.lastServerValue = node.value
      }
      if serverControlled && node.value.isEmpty && !previousServer.isEmpty
        && !(field.text ?? "").isEmpty
      {
        coordinator.edits.pending = nil
        _ = coordinator.edits.apply("", editing: false)
        field.text = ""
      } else if serverControlled,
        coordinator.edits.apply(node.value, editing: field.isFirstResponder),
        field.text != node.value
      {
        field.text = node.value
      }
    }

    @MainActor final class Coordinator: NSObject, UITextFieldDelegate {
      var field: EweEmbeddedTextFieldRepresentable
      var edits = EweSearchField.Edits()
      var lastServerValue: String?
      var pendingChangeTask: Task<Void, Never>?
      init(_ field: EweEmbeddedTextFieldRepresentable) { self.field = field }

      @objc func editingChanged(_ sender: UITextField) {
        let text = sender.text ?? ""
        edits.pending = text
        if field.node.actions[.change] == nil,
          let nodeId = field.node.props[.id]?.description
        {
          if text.isEmpty {
            EweEmbeddedTextField.uncontrolledDrafts.removeValue(forKey: nodeId)
          } else {
            EweEmbeddedTextField.uncontrolledDrafts[nodeId] = text
          }
        } else {
          pendingChangeTask?.cancel()
          let bridge = field.bridge
          let nodeId = field.node.id
          pendingChangeTask = Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(60))
            guard !Task.isCancelled else { return }
            bridge.send(.change, node: nodeId, value: text)
          }
        }
      }

      func textFieldDidEndEditing(_ textField: UITextField) {
        pendingChangeTask?.cancel()
        pendingChangeTask = nil
        let text = textField.text ?? ""
        if field.node.actions[.change] == nil {
          if let nodeId = field.node.props[.id]?.description {
            if text.isEmpty {
              EweEmbeddedTextField.uncontrolledDrafts.removeValue(forKey: nodeId)
            } else {
              EweEmbeddedTextField.uncontrolledDrafts[nodeId] = text
            }
          }
        } else {
          field.bridge.send(.change, node: field.node.id, value: text)
        }
      }

      func textFieldShouldReturn(_ textField: UITextField) -> Bool {
        pendingChangeTask?.cancel()
        pendingChangeTask = nil
        textField.resignFirstResponder()
        let text = textField.text ?? ""
        if field.node.actions[.change] == nil,
          let nodeId = field.node.props[.id]?.description
        {
          EweEmbeddedTextField.uncontrolledDrafts.removeValue(forKey: nodeId)
        } else if field.node.actions[.change] != nil {
          field.bridge.send(.change, node: field.node.id, value: text)
        }
        if field.node.actions[.submit] != nil {
          field.bridge.send(.submit, node: field.node.id, value: text)
        }
        return true
      }
    }
  }
#endif
