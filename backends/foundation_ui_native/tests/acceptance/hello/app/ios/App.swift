import EweUI
import Foundation
import SwiftUI

@main @MainActor
struct FrameHost: App {
  private let endpoint: URL?
  private let theme: EweTheme

  init() {
    let address = ProcessInfo.processInfo.environment["EWE_HELLO_SERVER"]
    let endpoint = address.flatMap(URL.init(string:))
    guard address == nil || endpoint != nil,
          let themeURL = Bundle.main.url(forResource: "theme", withExtension: "json"),
          let data = try? Data(contentsOf: themeURL),
          let theme = try? EweTheme(manifest: data) else {
      fatalError("The Hello host needs a valid optional server address and theme.")
    }
    self.endpoint = endpoint
    self.theme = theme
  }

  var body: some Scene {
    WindowGroup {
      if let endpoint {
        ServerScreen(readOnlyAt: endpoint, initial: "initial", theme: theme)
      } else {
        LocalScreen(theme: theme) { store in
          let core = createHelloCore(platform: .ios)
          let first = try await initialHelloFrame(core: core)
          return (NativeActionCore(core, store: store), first)
        }
      }
    }
  }
}
