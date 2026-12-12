import EweUI
import Foundation
import SwiftUI

@main @MainActor
struct GreetingHost: App {
  private let endpoint: URL?
  private let theme: EweTheme

  init() {
    let address = ProcessInfo.processInfo.environment["EWE_GREETING_SERVER"]
    let endpoint = address.flatMap(URL.init(string:))
    guard address == nil || endpoint != nil else {
      fatalError("The greeting host needs a valid optional server address.")
    }
    let theme: EweTheme
    do {
      theme = try EweTheme(resource: "theme")
    } catch {
      fatalError("The greeting host needs a valid theme resource: \(error)")
    }
    self.endpoint = endpoint
    self.theme = theme
  }

  var body: some Scene {
    WindowGroup {
      if let endpoint {
        ServerScreen(base: endpoint, initial: "/", actions: ["greeting_form"], theme: theme)
      } else {
        LocalScreen(theme: theme) { store in
          let core = createGreetingCore(platform: .ios)
          let first = try await initialGreetingFrame(core: core)
          return (NativeActionCore(core, store: store), first)
        }
      }
    }
  }
}
