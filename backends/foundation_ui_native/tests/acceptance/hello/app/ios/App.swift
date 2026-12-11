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
    guard address == nil || endpoint != nil else {
      fatalError("The Hello host needs a valid optional server address.")
    }
    let theme: EweTheme
    do {
      theme = try EweTheme(resource: "theme")
    } catch {
      fatalError("The Hello host needs a valid theme resource: \(error)")
    }
    self.endpoint = endpoint
    self.theme = theme
  }

  var body: some Scene {
    WindowGroup {
      if let endpoint {
        ServerScreen(readOnlyAt: endpoint, initial: "/", theme: theme)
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
