# Local and server rendering for Hello

The owner approves implementation of the local and remote demonstrations and the second desktop protocol driver.

## Goal

Try different greetings on web, desktop, iOS, and Android with the same installed clients.
Keep the local action available as a comparison.
Use the approved [Hello presentation](design/desktop-plan.md) for both paths.

## Demo

1. Open the local demo on a host. Its local action displays `hello`.
2. Open the server demo on that host. Its initial frame shows the greeting from one shared server.
3. Change the greeting on the server while the client stays open.
4. Activate “Refresh greeting” in the client. Its registered server action reads the current greeting and returns a new frame.
5. Read the new greeting in the same window or screen.

The proposed refresh control gives the tester a deliberate way to invoke the server action.
The server reads editable content at request time. A text or supported layout change requires no client build or installation.
The clients render Foundation primitives they support. A new primitive can require a renderer update.

## Verification

Run the local and remote examples on web, desktop, iOS, and Android.
For the remote example, start a separate server process at a fixture-owned endpoint.
Give its initial greeting a value available only to that server.
After each host opens, change the content and invoke its server action through a visible control.
Observe the new text through each real host driver. Keep the client process and the server running throughout.
Check the server receipt for the action so the test also proves that the request reached its destination.
Run the local example with the demo server stopped and verify the local greeting.

## Approved implementation scope

Reuse Foundation action registration, frame handling, and the mobile remote host pattern used by Todo.
Select the local or remote entry at launch so the existing local greeting stays available.
Connect desktop updates to the open window. The current desktop frame entry opens a window from one frame.
Keep the protocol details inside each host driver. Express the shared observations in the scenario language.

## Desktop protocol drivers

Use one driver for the local desktop session and a second driver for the server session.
Both drive a real GPUI window and observe its accessible greeting.
The shared scenario calls its domain steps. Each driver supplies the matching steps through the same interface.

The server fixture owns the server process, its endpoint, and its editable greeting.
The remote driver starts the desktop client with that endpoint.
The client declares the server action and supplies the transport to `NativeCore::remote`.
The existing action router sends the interaction to the server.
The desktop renderer consumes the returned Foundation frame through its usual rendering path.
The driver observes the window after the first reply and after a second reply updates the same window.
