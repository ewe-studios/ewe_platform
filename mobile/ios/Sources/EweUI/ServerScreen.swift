#if os(iOS) || os(macOS)
  import EweCore
  import Foundation
  import SwiftUI

  /// Selects the sender for server actions.
  public enum ActionTransport {
    case http
    case connect(URL)
    case webSocket(URL)
  }

  /// Slim top strip shown only in development mode while automatic reconnection runs.
  struct EweReconnectingStrip: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
      let background = colorScheme == .dark
        ? Color(red: 0.937, green: 0.267, blue: 0.267).opacity(0.15)
        : Color(red: 0.992, green: 0.910, blue: 0.910)
      let foreground = colorScheme == .dark
        ? Color(red: 0.988, green: 0.647, blue: 0.647)
        : Color(red: 0.725, green: 0.110, blue: 0.110)
      Text("Attempting reconnection...")
        .font(.caption.weight(.medium))
        .foregroundStyle(foreground)
        .frame(maxWidth: .infinity)
        .padding(.horizontal, 12)
        .padding(.vertical, 6)
        .background(background)
        .accessibilityIdentifier("ewe-reconnecting-strip")
    }
  }

  /// Last-resort floating modal shown only after all silent reconnect attempts fail.
  struct EweReconnectModal: View {
    @Environment(\.colorScheme) private var colorScheme
    let message: String
    let onRetry: () -> Void

    var body: some View {
      ZStack {
        Color.black.opacity(colorScheme == .dark ? 0.50 : 0.32)
          .ignoresSafeArea()
        VStack(spacing: 16) {
          ZStack {
            Text("404")
              .font(.system(size: 56, weight: .black, design: .rounded))
              .foregroundStyle(Color.primary.opacity(0.20))
            Image(systemName: "icloud.slash")
              .font(.system(size: 24, weight: .semibold))
              .foregroundStyle(.secondary)
          }
          .accessibilityHidden(true)

          Text(message)
            .font(.subheadline)
            .foregroundStyle(.secondary)
            .multilineTextAlignment(.center)

          Button("Retry", action: onRetry)
            .buttonStyle(.borderedProminent)
            .controlSize(.regular)
            .accessibilityIdentifier("ewe-reconnect-retry")
        }
        .padding(.horizontal, 24)
        .padding(.vertical, 22)
        .frame(maxWidth: 300)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
        .overlay(
          RoundedRectangle(cornerRadius: 20, style: .continuous)
            .strokeBorder(Color.primary.opacity(colorScheme == .dark ? 0.14 : 0.08), lineWidth: 1)
        )
        .shadow(color: Color.black.opacity(colorScheme == .dark ? 0.45 : 0.16), radius: 24, y: 10)
        .padding(.horizontal, 24)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("ewe-reconnect-modal")
      }
    }
  }

  @MainActor private struct PreparedServerSession {
    let core: NativeActionCore
    let socket: SocketActionConnection?
    let probe: (@MainActor () async throws -> Void)?
    let managedRetry: (@MainActor () -> Void)?
  }

  /// Opens the action connection and applies the initial native view.
  @MainActor public struct ServerScreen: View {
    public typealias CoreFactory =
      @MainActor (HostTransport, NodeStore) throws -> NativeActionCore
    #if os(iOS)
      @State private var presenter = PresentationAnchor()
    #endif
    let base: URL
    let initial: String
    private let prepare: (@MainActor (URLActionTransport, NodeStore, @escaping @MainActor () -> Void, @escaping @MainActor () -> Void) async throws
      -> PreparedServerSession)?
    private var managed: ConnectionManager?
    let session: URLSession
    let reconnectConfig: ReconnectConfig
    @State private var connection: EventBridge?
    private let theme: EweTheme
    private let onViewReady: @MainActor (EventBridge) -> Void
    @State private var reconnect: ReconnectController
    @State private var attempt = 0
    @State private var probeAction: (@MainActor () async throws -> Void)?
    @State private var retryManagedTransport: (@MainActor () -> Void)?
    @State private var usesManagedTransport = false
    @State private var probeTask: Task<Void, Never>?

    public init(
      base: URL, initial: String, transport: ActionTransport = .http,
      connections: ConnectionManager? = nil, session: URLSession = .shared, theme: EweTheme = EweTheme(),
      reconnectConfig: ReconnectConfig = ReconnectConfig(),
      onViewReady: @escaping @MainActor (EventBridge) -> Void = { _ in },
      create: @escaping CoreFactory
    ) {
      self.base = base
      self.initial = initial
      self.session = session
      self.theme = theme
      self.reconnectConfig = reconnectConfig
      self._reconnect = State(initialValue: ReconnectController(config: reconnectConfig))
      self.onViewReady = onViewReady
      self.managed = connections
      self.prepare = { viewTransport, store, onManagedDisconnect, onRecovered in
        let sender: HostTransport
        var socket: SocketActionConnection?
        var managedRetry: (@MainActor () -> Void)?
        switch transport {
        case .http:
          sender = viewTransport
        case .connect(let endpoint):
          sender = try ConnectActionSender(base: endpoint, client: URLSessionRpcClient(session: session),
            maxFrameBytes: UInt32(store.maxFrameBytes))
        case .webSocket(let endpoint):
          guard let live = store.liveHost, let manager = live.connections else { throw ConnectionError.closed }
          let connection = try SocketActionConnection(
            manager: manager,
            endpoint: endpoint,
            handshakeTimeout: reconnectConfig.handshakeTimeout,
            actionTimeout: reconnectConfig.actionTimeout,
            onReply: { [weak store] bytes in _ = store?.receive(bytes) },
            onError: { _ in },
            onRecovered: onRecovered
          )
          manager.onDisconnected = { _ in onManagedDisconnect() }
          manager.onRecovered = onRecovered
          live.onClose {
            manager.onDisconnected = nil
            manager.onRecovered = nil
            connection.close()
          }
          managedRetry = { [weak manager] in
            manager?.retryAll()
          }
          socket = connection
          sender = connection
        }
        do {
          let core = try create(sender, store)
          let hello = socket.map { core.raw.helloFor(requestTag: $0.requestTag) } ?? core.raw.hello()
          viewTransport.configure(hello: hello)
          guard let caps = try await sender.send(request: hello) else {
            throw CoreError.Transport(detail: "Missing server capabilities")
          }
          try core.applyCapsFrame(caps)
          let probe: (@MainActor () async throws -> Void)?
          if socket == nil {
            probe = {
              guard let refreshed = try await sender.send(request: hello) else {
                throw CoreError.Transport(detail: "Missing server capabilities")
              }
              try core.applyCapsFrame(refreshed)
            }
          } else {
            probe = nil
          }
          return PreparedServerSession(
            core: core,
            socket: socket,
            probe: probe,
            managedRetry: managedRetry
          )
        } catch { socket?.close(); throw error }
      }
    }

    public init(
      base: URL, initial: String, actions: [String], session: URLSession = .shared,
      theme: EweTheme = EweTheme(), reconnectConfig: ReconnectConfig = ReconnectConfig()
    ) {
      self.init(base: base, initial: initial, session: session, theme: theme, reconnectConfig: reconnectConfig) { transport, store in
        let core = try NativeCore.remote(platform: .ios, names: actions, transport: transport)
        core.installResources(source: BundleResourceSource())
        return NativeActionCore(core, store: store)
      }
    }

    /// Load the complete view and its streams without opening an action connection.
    public init(
      readOnlyAt base: URL, initial: String, session: URLSession = .shared,
      theme: EweTheme = EweTheme(), reconnectConfig: ReconnectConfig = ReconnectConfig()
    ) {
      self.base = base
      self.initial = initial
      self.session = session
      self.theme = theme
      self.reconnectConfig = reconnectConfig
      self._reconnect = State(initialValue: ReconnectController(config: reconnectConfig))
      self.onViewReady = { _ in }
      self.prepare = nil
    }

    public var body: some View {
      ZStack {
        Group {
          if let connection {
            EweScreen(store: connection.store, bridge: connection, theme: theme)
              .environment(\.eweServerBaseURL, base)
          } else {
            EweStartupView("Connecting", issue: nil) {}
          }
        }
        if reconnect.showsReconnectingStrip {
          VStack(spacing: 0) {
            EweReconnectingStrip()
            Spacer(minLength: 0)
          }
          .transition(.opacity)
        }
        if case .exhausted(let message) = reconnect.state {
          EweReconnectModal(message: message, onRetry: manualRetry)
            .transition(.opacity)
        }
      }
      #if os(iOS)
        .background(HostAnchor(anchor: presenter).frame(width: 0, height: 0))
      #endif
      .task(id: attempt) { await connect() }
      .onDisappear {
        probeTask?.cancel()
        probeTask = nil
        connection?.store.recovery?.close()
        connection?.store.liveHost?.close()
      }
    }

    private func handleManagedDisconnect() {
      guard connection != nil else { return }
      _ = reconnect.recordFailure()
    }

    private func handleTransportDisconnect() {
      let delay = reconnect.recordFailure()
      if connection != nil, let delay, probeTask == nil {
        scheduleBackgroundProbe(initialDelay: delay)
      }
    }

    private func handleTransportRecovered() {
      probeTask?.cancel()
      probeTask = nil
      reconnect.markConnected()
    }

    private func scheduleBackgroundProbe(initialDelay: Duration) {
      let fallbackRecovery = connection?.store.recovery
      guard probeAction != nil || fallbackRecovery != nil else {
        while reconnect.recordFailure() != nil {}
        return
      }
      probeTask?.cancel()
      probeTask = Task { @MainActor in
        var wait: Duration? = initialDelay
        while !Task.isCancelled && reconnect.state != .connected {
          guard let currentWait = wait else { break }
          if currentWait > .zero {
            do { try await Task.sleep(for: currentWait) }
            catch { return }
          }
          do {
            if let probeAction {
              try await probeAction()
            } else if let fallbackRecovery {
              try await fallbackRecovery.retry()
            }
            handleTransportRecovered()
            return
          } catch {
            if Task.isCancelled { return }
            wait = reconnect.recordFailure()
          }
        }
        probeTask = nil
      }
    }

    private func manualRetry() {
      reconnect.beginManualRetry()
      if connection == nil {
        managed?.retryAll()
        attempt += 1
        return
      }
      if let retryManagedTransport {
        retryManagedTransport()
        return
      }
      let fallbackRecovery = connection?.store.recovery
      guard probeAction != nil || fallbackRecovery != nil else {
        while reconnect.recordFailure() != nil {}
        return
      }
      probeTask?.cancel()
      probeTask = Task { @MainActor in
        do {
          if let probeAction {
            try await probeAction()
          } else if let fallbackRecovery {
            try await fallbackRecovery.retry()
          }
          handleTransportRecovered()
        } catch {
          if Task.isCancelled { return }
          let delay = reconnect.recordFailure()
          probeTask = nil
          if let delay {
            scheduleBackgroundProbe(initialDelay: delay)
          }
        }
      }
    }

    private nonisolated func readInitial(_ request: URLRequest, limit: Int) async throws -> Data {
      try await BoundedHTTPStream.readBoundedBody(
        session: session, request: request, limit: limit
      )
    }

    private func connect() async {
      probeTask?.cancel()
      probeTask = nil
      connection?.store.recovery?.close()
      connection?.store.liveHost?.close()
      let capabilities = prepare == nil ? SubscriptionFrames.hello(0).base64EncodedString()
        .replacingOccurrences(of: "+", with: "-")
        .replacingOccurrences(of: "/", with: "_")
        .replacingOccurrences(of: "=", with: "") : nil

      while !Task.isCancelled {
        let factory = URLSessionChannelFactory(
          session: session, baseURL: base, reconnectConfig: reconnectConfig
        ) { url in
          var request = URLRequest(url: url)
          request.setValue(capabilities, forHTTPHeaderField: "X-Ewe-Hello")
          return request
        }
        let live = LiveMountHost(factory: factory, connections: managed)
        let store = NodeStore(live: live)
        #if os(iOS)
          store.commands = presenter.commandHost()
        #endif
        do {
          let core: any ActionCore
          let request: URLRequest
          let socket: SocketActionConnection?
          let probe: (@MainActor () async throws -> Void)?
          let managedRetry: (@MainActor () -> Void)?
          let absolutePath = initial.hasPrefix("/") ? URL(string: initial, relativeTo: base)?.absoluteURL : nil
          let initialURL = absolutePath ?? base.appending(path: initial)
          if let prepare {
            let endpoint = base.appending(path: "action")
            let transport = URLActionTransport(maxFrameBytes: store.maxFrameBytes, session: session) {
              URLRequest(url: endpoint)
            }
            let prepared = try await prepare(
              transport,
              store,
              { handleManagedDisconnect() },
              { handleTransportRecovered() }
            )
            core = prepared.core
            socket = prepared.socket
            probe = prepared.probe
            managedRetry = prepared.managedRetry
            request = transport.viewRequest(initialURL)
          } else {
            var initialRequest = URLRequest(url: initialURL)
            initialRequest.setValue("application/vnd.ewe.frame", forHTTPHeaderField: "Accept")
            initialRequest.setValue(capabilities, forHTTPHeaderField: "X-Ewe-Hello")
            request = initialRequest
            core = ReadOnlyActionCore()
            socket = nil
            managedRetry = nil
            let limit = store.maxFrameBytes
            probe = { _ = try await readInitial(initialRequest, limit: limit) }
          }
          let bridge = EventBridge(store: store, core: core)
          let limit = store.maxFrameBytes
          let loader = store.registerLoader(maxAttempts: reconnectConfig.maxSilentAttempts) {
            try await socket?.awaitReady()
            return try await readInitial(request, limit: limit)
          }
          loader.onInstalled = { [weak bridge] in
            handleTransportRecovered()
            if let bridge { onViewReady(bridge) }
          }
          let isManaged = managedRetry != nil
          store.onError = { code, _ in
            if connection != nil, !isManaged, isTransportErrorCode(code) {
              handleTransportDisconnect()
            }
          }
          store.onTransportRecovered = {
            handleTransportRecovered()
          }
          try await loader.open()
          probeAction = probe
          retryManagedTransport = managedRetry
          usesManagedTransport = isManaged
          connection = bridge
          handleTransportRecovered()
          return
        } catch {
          store.recovery?.close()
          live.close()
          if Task.isCancelled { return }
          guard let delay = reconnect.recordFailure() else { return }
          do { try await Task.sleep(for: delay) }
          catch { return }
        }
      }
    }
  }

  @MainActor private final class ReadOnlyActionCore: ActionCore {
    func trigger(reference: String, event: EventInput) async throws -> Data? {
      throw CocoaError(.featureUnsupported)
    }

    func applyCapsFrame(_ frame: Data) throws {
      throw CocoaError(.featureUnsupported)
    }
  }
#endif

#if os(iOS)
  import UIKit
  @MainActor final class PresentationAnchor {
    weak var controller: UIViewController?

    func commandHost() -> SystemCommandHost {
      SystemCommandHost { [weak self] in
        var presenter = self?.controller
        while let presented = presenter?.presentedViewController { presenter = presented }
        return presenter
      }
    }
  }

  @MainActor struct HostAnchor: UIViewControllerRepresentable {
    let anchor: PresentationAnchor
    func makeUIViewController(context: Context) -> UIViewController {
      let controller = UIViewController()
      anchor.controller = controller
      return controller
    }
    func updateUIViewController(_ controller: UIViewController, context: Context) {
      anchor.controller = controller.parent ?? controller
    }
  }
#endif
