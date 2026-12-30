import Foundation
#if canImport(UserNotifications)
  import UserNotifications
#endif

/// Payload delivered to the native iOS Notification Center.
public struct EweNotificationPayload: Equatable, Sendable {
  public let identifier: String
  public let title: String
  public let body: String
  public let subtitle: String?

  public init(
    identifier: String = UUID().uuidString,
    title: String,
    body: String,
    subtitle: String? = nil
  ) {
    self.identifier = identifier
    self.title = title
    self.body = body
    self.subtitle = subtitle
  }
}

/// Manages real iOS UserNotifications delivery with foreground banner presentation.
@MainActor public final class EweNotificationCenter {
  public static let shared = EweNotificationCenter()

  private let dispatcher: (@Sendable (EweNotificationPayload) -> Void)?
  #if canImport(UserNotifications)
    private let foregroundDelegate = ForegroundBannerDelegate()
    private var authorizationRequested = false
  #endif

  public init(dispatcher: (@Sendable (EweNotificationPayload) -> Void)? = nil) {
    self.dispatcher = dispatcher
  }

  /// Install the foreground delegate so notifications display as banners while active.
  public func installForegroundDelegate() {
    #if canImport(UserNotifications)
      guard dispatcher == nil else { return }
      let center = UNUserNotificationCenter.current()
      if center.delegate == nil {
        center.delegate = foregroundDelegate
      }
    #endif
  }

  /// Post a native notification to the iOS Notification Center.
  public func post(_ payload: EweNotificationPayload) {
    if let dispatcher {
      dispatcher(payload)
      return
    }
    #if canImport(UserNotifications)
      installForegroundDelegate()
      let center = UNUserNotificationCenter.current()
      let content = UNMutableNotificationContent()
      content.title = payload.title
      content.body = payload.body
      if let subtitle = payload.subtitle, !subtitle.isEmpty {
        content.subtitle = subtitle
      }
      content.sound = .default
      let request = UNNotificationRequest(
        identifier: payload.identifier, content: content, trigger: nil)
      if authorizationRequested {
        center.add(request)
      } else {
        authorizationRequested = true
        center.requestAuthorization(options: [.alert, .sound, .badge]) { granted, _ in
          if granted {
            center.add(request)
          }
        }
      }
    #endif
  }

  /// Extract a notification title and message from a rendered notification subtree.
  public static func extractPayload(from node: NodeRecord, in store: NodeStore) -> EweNotificationPayload? {
    var title: String?
    var bodyParts: [String] = []
    func walk(_ current: NodeRecord) {
      let classes = current.props[.utilityClasses]?.description ?? ""
      let tokens = classes.split(whereSeparator: { $0.isWhitespace })
      if current.kind == .text, let text = current.text, !text.isEmpty {
        if tokens.contains("notification-title"), title == nil {
          title = text
        } else if tokens.contains("notification-message") {
          bodyParts.append(text)
        } else if title == nil {
          title = text
        } else {
          bodyParts.append(text)
        }
      }
      for childId in current.children {
        if let child = store.record(childId) { walk(child) }
      }
    }
    walk(node)
    let resolvedTitle = title ?? bodyParts.first ?? ""
    let resolvedBody = bodyParts.isEmpty ? (node.text ?? "") : bodyParts.joined(separator: " ")
    guard !resolvedTitle.isEmpty || !resolvedBody.isEmpty else { return nil }
    let identifier = node.props[.id]?.description ?? "ewe-notification-\(node.id)"
    return EweNotificationPayload(
      identifier: identifier,
      title: resolvedTitle.isEmpty ? "Notification" : resolvedTitle,
      body: resolvedBody)
  }
}

#if canImport(UserNotifications)
  final class ForegroundBannerDelegate: NSObject, UNUserNotificationCenterDelegate {
    nonisolated static var foregroundPresentationOptions: UNNotificationPresentationOptions {
      [.banner, .list, .sound]
    }

    nonisolated func userNotificationCenter(
      _ center: UNUserNotificationCenter,
      willPresent notification: UNNotification,
      withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
      completionHandler(Self.foregroundPresentationOptions)
    }
  }
#endif
