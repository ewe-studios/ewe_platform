// Adapt command-line input and output to the macOS window observation library.
import Foundation
#if os(macOS)
import EweMacOSObservations
import EweObservationSupport

func fail(_ message: String) -> Never {
  FileHandle.standardError.write(Data((message + "\n").utf8))
  exit(EXIT_FAILURE)
}

let arguments = CommandLine.arguments
let popupPanel = arguments.count == 4 && arguments[3] == "--popup-panel"
guard arguments.count == 3 || popupPanel, let pid = Int32(arguments[1]) else {
  fail("Expected a desktop process identifier and a request file")
}

do {
  let request = try JSONDecoder().decode(
    DesktopObservationRequest.self,
    from: Data(contentsOf: URL(fileURLWithPath: arguments[2]))
  )
  let application = try ApplicationObservation(pid: pid, popupPanel: popupPanel)
  let observation = try await application.observe(request)
  FileHandle.standardOutput.write(try JSONEncoder().encode(observation))
} catch {
  fail("Cannot observe the desktop window: \(error)")
}
#endif
