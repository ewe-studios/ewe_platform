import EweUI
import SwiftUI

@main struct component_explorerApp: App {
    private static let defaultServer = "http://127.0.0.1:8080"
    private let indexPath = ProcessInfo.processInfo.environment["EWE_INDEX_PATH"] ?? "/"
    private let actions = (ProcessInfo.processInfo.environment["EWE_SERVER_ACTIONS"] ?? "")
        .split(separator: ",").map(String.init)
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