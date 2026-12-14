import EweUI
import SwiftUI

@main struct component_explorerApp: App {
    private static let defaultServer = "http://127.0.0.1:8080"
    private let indexPath = ProcessInfo.processInfo.environment["EWE_INDEX_PATH"] ?? "/"
    private let actions = (ProcessInfo.processInfo.environment["EWE_SERVER_ACTIONS"] ?? "")
        .split(separator: ",").map(String.init)
    @State private var address = ProcessInfo.processInfo.environment["EWE_SERVER"] ?? defaultServer

    var body: some Scene {
        WindowGroup {
            if let endpoint = URL(string: address), let host = endpoint.host, !host.isEmpty,
               let scheme = endpoint.scheme?.lowercased(), ["http", "https"].contains(scheme) {
                if actions.isEmpty {
                    ServerScreen(readOnlyAt: endpoint, initial: indexPath)
                } else {
                    ServerScreen(base: endpoint, initial: indexPath, actions: actions)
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
}