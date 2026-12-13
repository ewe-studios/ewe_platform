import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

enum LaunchState {
    case pending
    case owned
    case failed
}

struct ProofState {
    var launch = LaunchState.pending
    var visible = false
    var shutdownObserved = false

    func complete(receipt: Bool) -> Bool {
        launch == .owned && visible && shutdownObserved && receipt
    }
}

if CommandLine.arguments.dropFirst().elementsEqual(["--self-test"]) {
    var proof = ProofState()
    precondition(!proof.complete(receipt: false))
    precondition(!proof.complete(receipt: true))
    proof.launch = .owned
    precondition(!proof.complete(receipt: true))
    proof.visible = true
    precondition(!proof.complete(receipt: true))
    proof.shutdownObserved = true
    precondition(!proof.complete(receipt: false))
    precondition(proof.complete(receipt: true))
    proof.launch = .failed
    precondition(!proof.complete(receipt: true))
    print("Guard state checks passed")
    exit(0)
}

let arguments = CommandLine.arguments
let chromeURL = URL(fileURLWithPath: arguments[1])
let profile = URL(fileURLWithPath: arguments[2])
let evidence = URL(fileURLWithPath: arguments[3])
let limit = Double(arguments[4]) ?? 45
let workspace = NSWorkspace.shared
let system = AXUIElementCreateSystemWide()
let hasAccessibility = AXIsProcessTrusted()
if hasAccessibility {
    AXUIElementSetMessagingTimeout(system, 0.025)
}

func focusedWindow() -> CFTypeRef? {
    var window: CFTypeRef?
    guard hasAccessibility else { return nil }
    var app: CFTypeRef?
    guard AXUIElementCopyAttributeValue(system, kAXFocusedApplicationAttribute as CFString, &app) == .success,
          let app else { return nil }
    let element = unsafeBitCast(app, to: AXUIElement.self)
    AXUIElementSetMessagingTimeout(element, 0.025)
    guard AXUIElementCopyAttributeValue(element, kAXFocusedWindowAttribute as CFString, &window) == .success
    else { return nil }
    return window
}

func report(_ line: String) {
    print(line)
    fflush(stdout)
}

func visibleWindow(of pid: pid_t) -> CGRect? {
    let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
    let windows = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] ?? []
    var blockers: [CGRect] = []
    for window in windows {
        guard let bounds = window[kCGWindowBounds as String] as? NSDictionary,
              let rect = CGRect(dictionaryRepresentation: bounds),
              rect.width > 2, rect.height > 2 else { continue }
        let layer = window[kCGWindowLayer as String] as? Int
        let owner = window[kCGWindowOwnerPID as String] as? pid_t
        if owner == pid && layer == 0 {
            let points = [CGPoint(x: rect.midX, y: rect.midY),
                          CGPoint(x: rect.minX + 30, y: rect.minY + 80),
                          CGPoint(x: rect.maxX - 30, y: rect.minY + 80),
                          CGPoint(x: rect.minX + 30, y: rect.maxY - 30),
                          CGPoint(x: rect.maxX - 30, y: rect.maxY - 30)]
            if points.contains(where: { point in !blockers.contains(where: { $0.contains(point) }) }) {
                return rect
            }
        }
        if (window[kCGWindowAlpha as String] as? Double ?? 1) > 0.95 {
            blockers.append(rect)
        }
    }
    return nil
}

guard let baselinePID = workspace.frontmostApplication?.processIdentifier else {
    report("FAIL missing frontmost process")
    exit(1)
}
let baselinePointer = NSEvent.mouseLocation
let baselineWindow = focusedWindow()
let baselineMoveAge = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: .mouseMoved)
let baselineTime = ProcessInfo.processInfo.systemUptime
var chrome: NSRunningApplication?
var failure: String?
var proof = ProofState()
var complete = false
let finishFile = evidence.appendingPathComponent("finish")
let stopFile = evidence.appendingPathComponent("stop")
let receiptFile = evidence.appendingPathComponent("page-receipt.json")
let deadline = baselineTime + limit
var closedAt: TimeInterval?
let chromeID = Bundle(url: chromeURL)?.bundleIdentifier
guard let chromeID else { report("FAIL cannot identify Chrome bundle"); exit(1) }
let existingPIDs = Set(NSRunningApplication.runningApplications(withBundleIdentifier: chromeID)
    .map(\.processIdentifier))
report("EXISTING_CHROME_PIDS \(existingPIDs.sorted())")

func ownsProfile(_ application: NSRunningApplication) -> Bool {
    guard !existingPIDs.contains(application.processIdentifier),
          application.bundleIdentifier == chromeID else { return false }
    let process = Process()
    let output = Pipe()
    process.executableURL = URL(fileURLWithPath: "/bin/ps")
    process.arguments = ["-ww", "-p", String(application.processIdentifier), "-o", "command="]
    process.standardOutput = output
    do { try process.run() } catch { return false }
    let command = String(decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
    process.waitUntilExit()
    let expected = "--user-data-dir=\(profile.path)"
    return process.terminationStatus == 0 && command.split(whereSeparator: \.isWhitespace).contains {
        $0 == expected
    }
}

let activation = workspace.notificationCenter.addObserver(
    forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
) { notification in
    if let application = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication,
       application.processIdentifier != baselinePID {
        failure = failure ?? "frontmost process activated: \(application.processIdentifier)"
    }
}
defer { workspace.notificationCenter.removeObserver(activation) }
report("BASELINE pid=\(baselinePID) pointer=\(baselinePointer) focusedWindow=\(baselineWindow != nil)")

let check = Timer(timeInterval: 0.008, repeats: true) { _ in
    let now = ProcessInfo.processInfo.systemUptime
    if workspace.frontmostApplication?.processIdentifier != baselinePID {
        failure = failure ?? "frontmost process changed"
    }
    if NSEvent.mouseLocation != baselinePointer {
        failure = failure ?? "physical pointer moved"
    }
    let age = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: .mouseMoved)
    if baselineMoveAge.isFinite && age.isFinite && age + 0.025 < baselineMoveAge + (now - baselineTime) {
        failure = failure ?? "physical pointer motion event"
    }
    if let old = baselineWindow {
        if !(focusedWindow().map { CFEqual(old, $0) } ?? false) {
            failure = failure ?? "focused window changed or could not be read"
        }
    }
    if let chrome, !proof.visible, !chrome.isTerminated,
       let rect = visibleWindow(of: chrome.processIdentifier) {
        proof.visible = true
        report("VISIBLE pid=\(chrome.processIdentifier) bounds=\(rect)")
    }
    if FileManager.default.fileExists(atPath: stopFile.path) {
        failure = failure ?? "requested stop"
    }
    if now >= deadline {
        failure = failure ?? "proof deadline"
    }
    if failure != nil, let chrome, !chrome.isTerminated {
        chrome.forceTerminate()
    }
    if proof.launch == .owned, let chrome, chrome.isTerminated {
        closedAt = closedAt ?? now
        if now - (closedAt ?? now) >= 0.25 {
            proof.shutdownObserved = true
            complete = true
        }
    }
    if proof.launch == .failed { complete = true }
    if now >= deadline + 5 { complete = true }
}
RunLoop.current.add(check, forMode: .common)
let config = NSWorkspace.OpenConfiguration()
config.activates = false
config.createsNewApplicationInstance = true
config.addsToRecentItems = false
config.promptsUserIfNeeded = false
config.arguments = ["--no-startup-window", "--no-first-run", "--no-default-browser-check",
                    "--remote-debugging-port=0", "--user-data-dir=\(profile.path)"]
workspace.openApplication(at: chromeURL, configuration: config) { application, error in
    DispatchQueue.main.async {
        if let application, ownsProfile(application) {
            chrome = application
            proof.launch = .owned
            report("OWNED pid=\(application.processIdentifier) profile=\(profile.path)")
        } else {
            failure = failure ?? "could not verify ownership of the new Chrome process: \(error?.localizedDescription ?? "unknown error")"
            proof.launch = .failed
        }
    }
}
while !complete {
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.01))
}
let receipt = FileManager.default.fileExists(atPath: finishFile.path)
    && FileManager.default.fileExists(atPath: receiptFile.path)
if failure == nil && !proof.complete(receipt: receipt) {
    failure = "browser closed without completed visible proof"
}
if let failure {
    report("FAIL \(failure)")
    exit(1)
}
report("PASS unchanged focus and system pointer through Chrome shutdown")
