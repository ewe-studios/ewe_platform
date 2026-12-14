# Android Local language and file updates

On 14 December 2026, three runs pass on the dedicated EweStoryMobile emulator.
The display is 480 by 1000 pixels. The test uses the Android Compose renderer and the on-device Rust application.
A mounted update changes properties on a control already on screen.

## Ordinary app

The generated Local app uses the current Explorer, view runtime and native library from the checkout.
The first launch encountered an Android system warning that the system interface did not respond.
The operator selected Wait on the dedicated emulator. The catalog appeared. A fresh app launch completed the check.

1. Open **Change language while working**.
2. Press Tab twice. Check keyboard focus on the File command.
3. Select Français. Check that the command reads Fichier and keeps keyboard focus.
4. Press Enter once. Check that the menu count is one.
5. Select العربية. Check the translated label, picture selection and counter.
6. Select Français again. Check the command position, focus and menu count.

The command starts at horizontal pixel 36. Arabic moves its left edge to 375 and its right edge to 444.
French restores the left edge to 36. The private name stays File. The selected picture stays 2 of 5.

## Independent file update

A separate private test app uses the same source revisions and the existing attachment callback on `LocalEweScreen`.
The test opens **Keep my place when the language changes** and focuses the File command with Tab.
A private input handler holds a French reply from the real `change_language` action.
Another input runs `refresh_language_files` and sends its operations through `NativeCore.push_ops`.
The standard Compose frame listener receives the file update. The test releases the held reply through the attached node store.
The ordinary app has no test keys. The test never constructs a replacement view or sets translated labels itself.

| Delivery order | Intermediate command and list item | Final command and list item |
| --- | --- | --- |
| Files first | File and Archive | Fichier and Archive |
| Language first | Fichier and Notes | Fichier and Archive |

Both runs keep keyboard focus, the private name File, the selected picture and the translated counter.
Enter opens the menu once. Arabic mirrors the layout. French restores the command position.
Archive stays visible through both language changes.
These checks use an emulator. They do not verify physical keyboards or speech.

## Evidence

The worktree stores evidence in `.artefacts/foundation-ui-platforms/story-mobile/mounted/`.
The files `ordinary.log`, `files-first.log` and `language-first.log` include the assertions.
The matching screenshots and accessibility trees show each intermediate state. The file `order.log` records the two delivery orders.
The files `apk.sha256` and `source.sha256` identify the application packages and source files.
The source hashes match before and after both builds.
The ordinary package was restored after the tests. The emulator then stopped.
