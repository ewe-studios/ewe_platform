# Android Server language and file updates

On 14 December 2026, the ordinary generated Android Server app receives real language replies and separate file updates.
The app runs on the dedicated EweStoryMobile emulator at 480 by 1000 pixels.
The test does not add controls to the app. Each order uses a separate loopback server and one client.

A server fixture controls when the original language reply reaches the app.
The file producer runs the real file refresh action. It sends the result through the live frame channel.
A mounted update changes only the named properties of controls already on screen.

## Verify the two orders

1. Run the ignored `native_server_overlap::serve_native_overlap_fixture` test with `EWE_NATIVE_OVERLAP_PLATFORM=android`.
2. Connect the Android Server app to its assigned port through the emulator host address `10.0.2.2`.
3. Open `/language/concurrent-list`. Check File, Notes and picture 2 of 5.
4. Press Tab twice. Check that the File command has keyboard focus.
5. For language first, select Français. Check Fichier and Notes before the producer sends Archive.
6. For files first, hold the rendered reply after selecting Français. Send Archive before releasing that reply.
7. Check the file name, list, selection, counter and focus after both updates.
8. Press Enter once. Check that the menu count equals one.
9. Select العربية, then Français. Check that Archive stays visible and the command changes sides.
10. Stop the isolated host before starting another run.

## Results

The first test server reset every request, including control requests from the Mac.
The test needed a Valtron executor for accepted connections. All three control checks passed after the server used the test executor.

| Sequence | Before the last update | Previous server | Updated server |
| --- | --- | --- | --- |
| Language first | Fichier and Notes | Fichier and Archive | Fichier and Archive |
| Files first | File and Archive | Fichier and Notes | Fichier and Archive |

The previous language reply replaced a newer list with its earlier contents.
Both orders now preserve Archive. The separate private name remains File.
The translated counter and selection still identify picture 2 of 5.
Arabic moves the command left edge from pixel 36 to 375. French restores it to 36.
One Enter press opens the menu once after either order.

The first focus assertion during the held touch failed.
The Android window reports `mInTouchMode=true` after the language tap while the server holds its reply.
The command temporarily has no keyboard focus in that state.
After the reply, Android reports `mInTouchMode=false`. The translated command regains keyboard focus without another tap.
These checks establish focus recovery after the reply. They do not establish continuous keyboard focus during touch input.

## Evidence

The worktree stores evidence in `.artefacts/foundation-ui-platforms/story-mobile/server-mounted/`.
The app package remains the same for every run. See `package.sha256`.
The `no-pool/` directory records the server setup failure.
The `pool/` directory records the stale response and the initial focus assertion.
The `candidate/` directory records both corrected sequences, server logs, screenshots and accessibility trees.
The tested server executable has digest `e98b514bdb8475466146aa827c3598d5e3f17be71b56e6802d3a192ff3b9e933`.
The language implementation stayed unchanged during these checks. The shared fixture moved to a separate test module after this build.

## Shared fixture confirmation

The final shared server executable has digest `fa4b21c2e55c700484bb5e7650b4d007cf29b4eed20d9a25dab1c676bec849de`.
The ordinary Android package is unchanged.
The `final/` directory contains two passing French orders.
The `arabic-retry/` directory contains two passing Arabic orders.
In each Arabic run, select العربية directly from English. Press Enter once after both updates. Select Français to restore the layout.

The first direct Arabic run in `arabic/` timed out during extra screen captures with the language reply held.
Android reported `SocketTimeoutException`. The next run reads the intermediate state from the first capture that shows Archive.
The time limits stay unchanged. All four completed sequences keep Archive, the private name File and picture 2 of 5.
Each final command has keyboard focus and opens the menu once. Each server stops. The dedicated emulator exits.
