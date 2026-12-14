#if DEBUG
  import SwiftUI

  /// Count system notifications without changing VoiceOver focus.
  struct VoiceOverObservation: ViewModifier {
    @State private var changes = 0
    @State private var announcements: [String] = []

    func body(content: Content) -> some View {
      if ProcessInfo.processInfo.environment["EWE_EXPLORER_OBSERVE_SPEECH"] == "YES" {
        content
          .safeAreaInset(edge: .bottom) {
            HStack {
              Text("Changes: \(changes)")
                .accessibilityIdentifier("probe-focus-changes")
              Text(
                "Speech: "
                  + (announcements.isEmpty ? "none" : announcements.joined(separator: ", "))
              )
              .accessibilityIdentifier("probe-announcements")
            }.font(.caption)
          }
          .onReceive(
            NotificationCenter.default.publisher(for: UIAccessibility.elementFocusedNotification)
          ) { note in
            guard
              let technology = note.userInfo?[UIAccessibility.assistiveTechnologyUserInfoKey]
                as? String,
              technology
                == UIAccessibility.AssistiveTechnologyIdentifier.notificationVoiceOver.rawValue
            else { return }
            changes += 1
          }
          .onReceive(
            NotificationCenter.default.publisher(
              for: UIAccessibility.announcementDidFinishNotification)
          ) { note in
            let spoken =
              note.userInfo?[UIAccessibility.announcementStringValueUserInfoKey] as? String
            let success =
              note.userInfo?[UIAccessibility.announcementWasSuccessfulUserInfoKey] as? Bool
            announcements.append(success == true ? spoken ?? "missing" : "failed")
          }
      } else {
        content
      }
    }
  }
#endif
