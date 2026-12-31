import EweCore
import EweUI
import Observation
import SwiftUI

/// This test host delays a real Local reply until the test focuses the English command.
@main
struct LocalLanguageApp: App {
  private let hold = ProcessInfo.processInfo.environment["EWE_EXPLORER_HOLD_LANGUAGE"] == "YES"
  @State private var gate = LanguageGate()
  @State private var preferredScheme: ColorScheme?
  @State private var designStyle: EweDesignStyle = {
    let raw = ProcessInfo.processInfo.environment["EWE_DESIGN_STYLE"]?.lowercased()
    return raw == "gpuikit" ? .gpuiKit : .appleIOS
  }()

  var body: some Scene {
    WindowGroup {
      LocalScreen { store in
        let core = try createExplorerCore(platform: .ios)
        core.installResources(source: BundleResourceSource())
        let first = try await initialExplorerFrame(core: core)
        let native = NativeActionCore(core, store: store)
        if !hold { return (native, first) }
        return (DelayedLanguageAction(native: native, gate: gate), first)
      }
      .preferredColorScheme(preferredScheme)
      .environment(\.eweDesignStyle, designStyle)
      .environment(\.eweToggleAppearance) { current in
        preferredScheme = current == .dark ? .light : .dark
      }
      .environment(\.eweToggleDesignStyle) { current in
        designStyle = current == .appleIOS ? .gpuiKit : .appleIOS
      }
      #if DEBUG
        .modifier(VoiceOverObservation())
      #endif
      .safeAreaInset(edge: .bottom) {
        if hold {
          Text(gate.waiting ? "Language reply waiting" : "Ready")
            .accessibilityIdentifier("probe-language-status")
        }
      }
    }
  }
}

@MainActor @Observable private final class LanguageGate {
  private(set) var waiting = false

  func waitForFocus() async throws {
    let stream = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
    let center = CFNotificationCenterGetDarwinNotifyCenter()
    let name = CFNotificationName(
      rawValue: "io.ewe.examples.componentexplorer.releaseLanguage" as CFString)
    let observer = Unmanaged.passUnretained(self).toOpaque()
    release = stream.continuation
    CFNotificationCenterAddObserver(
      center, observer,
      { _, context, _, _, _ in
        guard let context else { return }
        let gate = Unmanaged<LanguageGate>.fromOpaque(context).takeUnretainedValue()
        Task { @MainActor in gate.release?.yield(()) }
      }, name.rawValue, nil, .deliverImmediately)
    defer {
      CFNotificationCenterRemoveObserver(center, observer, name, nil)
      release = nil
      waiting = false
    }
    waiting = true
    var pending = stream.stream.makeAsyncIterator()
    guard await pending.next() != nil else { throw CancellationError() }
  }

  @ObservationIgnored private var release: AsyncStream<Void>.Continuation?
}

@MainActor private final class DelayedLanguageAction: ActionCore {
  private let native: NativeActionCore
  private let gate: LanguageGate

  init(native: NativeActionCore, gate: LanguageGate) {
    self.native = native
    self.gate = gate
  }

  func applyCapsFrame(_ frame: Data) throws { try native.applyCapsFrame(frame) }

  func trigger(reference: String, event: EweUI.EventInput) async throws -> Data? {
    let frame = try await native.trigger(reference: reference, event: event)
    if reference == "host:change_language" { try await gate.waitForFocus() }
    return frame
  }
}
