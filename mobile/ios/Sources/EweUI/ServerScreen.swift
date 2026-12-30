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

  /// Opens the action connection and applies the initial native view.
  @MainActor public struct ServerScreen: View {
    public typealias CoreFactory =
      @MainActor (HostTransport, NodeStore) throws -> NativeActionCore
    #if os(iOS)
      @State private var presenter = PresentationAnchor()
    #endif
    let base: URL
    let initial: String
    private let prepare: (@MainActor (URLActionTransport, NodeStore) async throws
      -> (NativeActionCore, SocketActionConnection?))?
    private var managed: ConnectionManager?
    let session: URLSession
    @State private var connection: EventBridge?
    private let theme: EweTheme
    private let onViewReady: @MainActor (EventBridge) -> Void
    @State private var issue: String?
    @State private var attempt = 0

    public init(
      base: URL, initial: String, transport: ActionTransport = .http,
      connections: ConnectionManager? = nil, session: URLSession = .shared, theme: EweTheme = EweTheme(),
      onViewReady: @escaping @MainActor (EventBridge) -> Void = { _ in },
      create: @escaping CoreFactory
    ) {
      self.base = base
      self.initial = initial
      self.session = session
      self.theme = theme
      self.onViewReady = onViewReady
      self.managed = connections
      self.prepare = { viewTransport, store in
        let sender: HostTransport
        var socket: SocketActionConnection?
        switch transport {
        case .http:
          sender = viewTransport
        case .connect(let endpoint):
          sender = try ConnectActionSender(base: endpoint, client: URLSessionRpcClient(session: session),
            maxFrameBytes: UInt32(store.maxFrameBytes))
        case .webSocket(let endpoint):
          guard let live = store.liveHost, let manager = live.connections else { throw ConnectionError.closed }
          let connection = try SocketActionConnection(manager: manager, endpoint: endpoint,
            onReply: { [weak store] bytes in _ = store?.receive(bytes) },
            onError: { [weak store] cause in store?.error("Transport", cause) })
          live.onClose { connection.close() }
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
          return (core, socket)
        } catch { socket?.close(); throw error }
      }
    }

    public init(base: URL, initial: String, actions: [String], session: URLSession = .shared, theme: EweTheme = EweTheme()) {
      self.init(base: base, initial: initial, session: session, theme: theme) { transport, store in
        let core = try NativeCore.remote(platform: .ios, names: actions, transport: transport)
        core.installResources(source: BundleResourceSource())
        return NativeActionCore(core, store: store)
      }
    }

    /// Load the complete view and its streams without opening an action connection.
    public init(readOnlyAt base: URL, initial: String, session: URLSession = .shared, theme: EweTheme = EweTheme()) {
      self.base = base
      self.initial = initial
      self.session = session
      self.theme = theme
      self.onViewReady = { _ in }
      self.prepare = nil
    }

    public var body: some View {
      Group {
        if let connection {
          EweScreen(store: connection.store, bridge: connection, theme: theme)
            .environment(\.eweServerBaseURL, base)
            .safeAreaInset(edge: .bottom) {
              if let issue { connectionIssue(issue) }
            }
        } else {
          EweStartupView("Connecting", issue: issue, retryTitle: "Reconnect") {
            issue = nil
            attempt += 1
          }
        }
      }
      #if os(iOS)
        .background(HostAnchor(anchor: presenter).frame(width: 0, height: 0))
      #endif
      .task(id: attempt) { await connect() }.onDisappear { connection?.store.recovery?.close(); connection?.store.liveHost?.close() }
    }

    private func connectionIssue(_ message: String) -> some View {
      VStack {
        Text(message)
        Button("Reconnect") {
          issue = nil
          if let recovery = connection?.store.recovery {
            Task {
              do { try await recovery.retry(); issue = nil }
              catch {
                connection = nil
                attempt += 1
              }
            }
          } else {
            connection = nil
            attempt += 1
          }
        }
      }
    }

    @MainActor private func readInitial(_ request: URLRequest, limit: Int) async throws -> Data {
        let (bytes, response) = try await session.bytes(for: request)
        guard let status = (response as? HTTPURLResponse)?.statusCode, (200..<300).contains(status)
        else {
          throw URLError(.badServerResponse)
        }
        var first = Data()
        for try await byte in bytes {
          guard first.count < limit else { throw URLError(.dataLengthExceedsMaximum) }
          first.append(byte)
        }
        return first
    }

    private func connect() async {
      connection?.store.recovery?.close()
      connection?.store.liveHost?.close()
      issue = nil
      let capabilities = prepare == nil ? SubscriptionFrames.hello(0).base64EncodedString()
        .replacingOccurrences(of: "+", with: "-")
        .replacingOccurrences(of: "/", with: "_")
        .replacingOccurrences(of: "=", with: "") : nil
      let factory = URLSessionChannelFactory(session: session, baseURL: base) { url in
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
        let absolutePath = initial.hasPrefix("/") ? URL(string: initial, relativeTo: base)?.absoluteURL : nil
        let initialURL = absolutePath ?? base.appending(path: initial)
        if let prepare {
          let endpoint = base.appending(path: "action")
          let transport = URLActionTransport(maxFrameBytes: store.maxFrameBytes, session: session) {
            URLRequest(url: endpoint)
          }
          (core, socket) = try await prepare(transport, store)
          request = transport.viewRequest(initialURL)
        } else {
          var initialRequest = URLRequest(url: initialURL)
          initialRequest.setValue("application/vnd.ewe.frame", forHTTPHeaderField: "Accept")
          initialRequest.setValue(capabilities, forHTTPHeaderField: "X-Ewe-Hello")
          request = initialRequest
          core = ReadOnlyActionCore()
          socket = nil
        }
        let bridge = EventBridge(store: store, core: core)
        let limit = store.maxFrameBytes
        let loader = store.registerLoader {
          try await socket?.awaitReady()
          return try await readInitial(request, limit: limit)
        }
        loader.onInstalled = { [weak bridge] in
          self.issue = nil
          if let bridge { onViewReady(bridge) }
        }
        store.onError = { code, message in self.issue = code + " " + message }
        store.onLiveTransportRecovered = { message in
          if self.issue == "Transport " + message { self.issue = nil }
        }
        try await loader.open()
        connection = bridge
      } catch { if !Task.isCancelled { issue = error.localizedDescription } }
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
