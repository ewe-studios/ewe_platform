#if os(iOS) || os(macOS)
  import EweCore
  import Foundation

  /// Connects the generated native core to a screen and its local action references.
  @MainActor public final class NativeActionCore: ActionCore {
    public let raw: EweCore.NativeCore
    private weak var store: NodeStore?

    public init(_ core: EweCore.NativeCore, store: NodeStore, viewDataAction: String? = nil) {
      #if os(iOS)
        store.graphicsProvider = { try core.graphics() }
      #endif
      core.installWebSockets(service: AppWebSockets())
      raw = core
      self.store = store
      if let action = viewDataAction {
        precondition(action.hasPrefix("host:"))
        let previous = store.onData
        var pending: Task<Void, Never>?
        store.onData = { [weak store, weak core] id, data in
          previous?(id, data)
          guard let packet = data.msgpack else { return }
          let bytes = packet.bytes
          let prior = pending
          pending = Task { @MainActor [weak store, weak core] in
            await prior?.value
            guard let store, let core else { return }
            do {
              let input = EweCore.EventInput(nodeId: id, eventName: "data", value: "", checked: false, parentNode: 0, state: Data())
              let json = try JSONEncoder().encode(bytes)
              if let reply = try await core.triggerStructured(reference: action, event: input, json: json) {
                _ = store.receive(reply, at: id)
              }
            } catch { store.onError?("ViewData", error.localizedDescription) }
          }
        }
      }
      raw.setFrameListener(listener: FrameDelivery(store))
    }

    public func trigger(reference: String, event: EventInput) async throws -> Data? {
      let input = EweCore.EventInput(
        nodeId: event.nodeId, eventName: event.eventName, value: event.value,
        checked: event.checked, parentNode: event.parentNode, state: event.state)
      if let json = event.json {
        return try await raw.triggerStructured(reference: reference, event: input, json: json)
      }
      return try await raw.trigger(reference: reference, event: input)
    }

    public func applyCapsFrame(_ frame: Data) throws {
      try raw.applyCapsFrame(frame: frame)
      store?.subscriptionReplay = SubscriptionFrames.caps(frame)?.subscriptionResume ?? false
    }

    deinit { raw.clearFrameListener() }
  }

  private final class FrameDelivery: EweCore.FrameListener, @unchecked Sendable {
    private weak var store: NodeStore?
    @MainActor init(_ store: NodeStore) { self.store = store }
    func onFrame(frame: Data) {
      DispatchQueue.main.async { [weak store] in store?.receive(frame) }
    }
  }

  /// Sends one action request and reads one bounded, length-prefixed response.
  public final class URLActionTransport: EweCore.HostTransport, @unchecked Sendable {
    private let request: @Sendable () -> URLRequest
    private let session: URLSession
    private let limit: Int
    private let lock = NSLock()
    private var handshake = ""

    public init(
      maxFrameBytes: Int = 4 * 1024 * 1024, session: URLSession = .shared,
      request: @escaping @Sendable () -> URLRequest
    ) {
      self.limit = maxFrameBytes
      self.session = session
      self.request = request
    }

    public func configure(hello: Data) {
      lock.withLock {
        handshake = hello.base64EncodedString().replacingOccurrences(of: "+", with: "-")
          .replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: "=", with: "")
      }
    }

    func viewRequest(_ url: URL) -> URLRequest {
      var req = URLRequest(url: url)
      req.setValue(lock.withLock { handshake }, forHTTPHeaderField: "X-Ewe-Hello")
      req.setValue("application/vnd.ewe.frame", forHTTPHeaderField: "Accept")
      return req
    }

    public func send(request bytes: Data) async throws -> Data? {
      var req = request()
      req.httpMethod = "POST"
      req.httpBody = bytes
      req.setValue("application/octet-stream", forHTTPHeaderField: "Content-Type")
      req.setValue(lock.withLock { handshake }, forHTTPHeaderField: "X-Ewe-Hello")
      return try await BoundedHTTPStream.readSingleFrame(
        session: session, request: req, limit: limit
      )
    }
  }

  /// Streams HTTP response chunks via a per-task delegate so large frames avoid byte-by-byte async iteration.
  enum BoundedHTTPStream {
    private final class TaskBox: @unchecked Sendable {
      private let lock = NSLock()
      private var task: URLSessionDataTask?
      private var cancelled = false

      func attach(_ task: URLSessionDataTask) {
        let shouldCancel = lock.withLock { () -> Bool in
          self.task = task
          return cancelled
        }
        if shouldCancel { task.cancel() }
      }

      func cancel() {
        let active = lock.withLock { () -> URLSessionDataTask? in
          cancelled = true
          return task
        }
        active?.cancel()
      }
    }

    private final class Delegate<Output: Sendable>: NSObject, URLSessionDataDelegate, @unchecked Sendable {
      private let lock = NSLock()
      private var continuation: CheckedContinuation<Output, Error>?
      private let onStatus: (Int) -> Error?
      private let onChunk: (Data) throws -> Void
      private let onFinish: (Int) throws -> Output
      private var statusCode: Int = 0
      private var finished = false

      init(
        continuation: CheckedContinuation<Output, Error>,
        onStatus: @escaping (Int) -> Error?,
        onChunk: @escaping (Data) throws -> Void,
        onFinish: @escaping (Int) throws -> Output
      ) {
        self.continuation = continuation
        self.onStatus = onStatus
        self.onChunk = onChunk
        self.onFinish = onFinish
      }

      private func complete(_ result: Result<Output, Error>) {
        let active: CheckedContinuation<Output, Error>? = lock.withLock {
          guard !finished else { return nil }
          finished = true
          let next = continuation
          continuation = nil
          return next
        }
        active?.resume(with: result)
      }

      func urlSession(
        _ session: URLSession,
        dataTask: URLSessionDataTask,
        didReceive response: URLResponse,
        completionHandler: @escaping (URLSession.ResponseDisposition) -> Void
      ) {
        let code = (response as? HTTPURLResponse)?.statusCode ?? 0
        statusCode = code
        if let error = onStatus(code) {
          completionHandler(.cancel)
          complete(.failure(error))
          return
        }
        completionHandler(.allow)
      }

      func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        do {
          try lock.withLock {
            guard !finished else { return }
            try onChunk(data)
          }
        } catch {
          dataTask.cancel()
          complete(.failure(error))
        }
      }

      func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        if let error {
          complete(.failure(error))
          return
        }
        do {
          let output = try lock.withLock { () -> Output? in
            guard !finished else { return nil }
            return try onFinish(statusCode)
          }
          if let output { complete(.success(output)) }
        } catch {
          complete(.failure(error))
        }
      }
    }

    static func readSingleFrame(
      session: URLSession, request: URLRequest, limit: Int
    ) async throws -> Data? {
      var parser = LengthPrefixedFrames(limit: limit)
      var reply: Data?
      let box = TaskBox()
      return try await withTaskCancellationHandler {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Data?, Error>) in
          let delegate = Delegate<Data?>(
            continuation: continuation,
            onStatus: { status in
              guard (200..<300).contains(status) else {
                return CoreError.Transport(detail: "Action request failed with HTTP status \(status)")
              }
              return nil
            },
            onChunk: { chunk in
              try parser.append(chunk) { frame in
                if reply != nil {
                  throw CoreError.Transport(detail: "Expected one response frame")
                }
                reply = frame
              }
            },
            onFinish: { status in
              if status == 204 { return nil }
              try parser.finish()
              guard let reply else { throw CoreError.Transport(detail: "Missing response frame") }
              return reply
            }
          )
          let task = session.dataTask(with: request)
          task.delegate = delegate
          box.attach(task)
          task.resume()
        }
      } onCancel: {
        box.cancel()
      }
    }

    static func readBoundedBody(
      session: URLSession, request: URLRequest, limit: Int
    ) async throws -> Data {
      var buffer = Data()
      let box = TaskBox()
      return try await withTaskCancellationHandler {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Data, Error>) in
          let delegate = Delegate<Data>(
            continuation: continuation,
            onStatus: { status in
              guard (200..<300).contains(status) else {
                return URLError(.badServerResponse)
              }
              return nil
            },
            onChunk: { chunk in
              guard buffer.count + chunk.count <= limit else {
                throw URLError(.dataLengthExceedsMaximum)
              }
              buffer.append(chunk)
            },
            onFinish: { _ in
              return buffer
            }
          )
          let task = session.dataTask(with: request)
          task.delegate = delegate
          box.attach(task)
          task.resume()
        }
      } onCancel: {
        box.cancel()
      }
    }
  }

  @MainActor extension NativeActionCore {
    /// Opens a remote-action screen with the server's capability frame.
    public static func remote(names: [String], store: NodeStore, transport: URLActionTransport)
      async throws -> NativeActionCore
    {
      let core = try EweCore.NativeCore.remote(platform: .ios, names: names, transport: transport)
      let adapter = NativeActionCore(core, store: store)
      try await adapter.negotiate(transport)
      return adapter
    }

    public func negotiate(_ transport: URLActionTransport) async throws {
      let hello = raw.hello()
      transport.configure(hello: hello)
      guard let caps = try await transport.send(request: hello) else {
        throw CoreError.Transport(detail: "Missing server capabilities")
      }
      try applyCapsFrame(caps)
    }
  }
#endif
