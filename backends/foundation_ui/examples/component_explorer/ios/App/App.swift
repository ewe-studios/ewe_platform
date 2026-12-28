import EweUI
import SwiftUI

@main struct component_explorerApp: App {
    private static let defaultServer = "http://127.0.0.1:8191"
    private static let defaultIndexPath = "/catalog/frame"
    private static let defaultActions = [
        "component_catalog",
        "select_explorer_section",
        "select_explorer_category",
        "select_explorer_panel",
        "search_explorer_catalog",
        "change_explorer_checkbox",
        "change_explorer_switch",
        "activate_explorer_button",
        "submit_explorer_input",
        "select_explorer_tab",
        "change_explorer_dialog",
        "open_language",
        "change_language",
        "refresh_language_files",
        "open_language_file",
        "open_settings",
        "product_updates",
        "reset_settings",
        "open_order",
        "submit_order",
        "open_workspace",
        "select_workspace_tab",
        "workspace_more_tabs",
        "open_collection",
        "navigate_collection",
        "select_collection_row",
        "open_visuals",
        "move_visual",
        "open_interrupt_case",
        "change_interrupt_task",
        "open_message",
        "change_attachment",
    ]
    private let indexPath = ProcessInfo.processInfo.environment["EWE_INDEX_PATH"] ?? defaultIndexPath
    private let actions: [String] = {
        let raw = ProcessInfo.processInfo.environment["EWE_SERVER_ACTIONS"] ?? ""
        let parsed = raw.split(separator: ",").map(String.init)
        return parsed.isEmpty ? defaultActions : parsed
    }()
    private let theme: EweTheme = {
        (try? EweTheme(resource: "native-theme", subdirectory: "EweResources")) ?? EweTheme()
    }()
    @State private var address = ProcessInfo.processInfo.environment["EWE_SERVER"] ?? defaultServer
    @State private var preferredScheme: ColorScheme?

    var body: some Scene {
        WindowGroup {
            content
                .preferredColorScheme(preferredScheme)
                .environment(\.eweToggleAppearance) { current in
                    preferredScheme = current == .dark ? .light : .dark
                }
        }
    }

    @ViewBuilder private var content: some View {
        if let endpoint = URL(string: address), let host = endpoint.host, !host.isEmpty,
           let scheme = endpoint.scheme?.lowercased(), ["http", "https"].contains(scheme) {
            if actions.isEmpty {
                ServerScreen(readOnlyAt: endpoint, initial: indexPath, theme: theme)
            } else {
                ServerScreen(base: endpoint, initial: indexPath, actions: actions, theme: theme)
                    #if DEBUG
                    .modifier(VoiceOverObservation())
                    #endif
            }
        } else {
            EweStartupView("Connecting", issue: "Invalid server address. Use an http or https address.",
                           retryTitle: "Use default server") { address = Self.defaultServer }
        }
    }
}