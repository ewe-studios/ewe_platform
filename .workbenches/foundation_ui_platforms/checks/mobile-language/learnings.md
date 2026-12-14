# Mobile language findings

An accessibility label identifies the command. A speech event reports the selected engine and character count.
The event omits the words. Record the TalkBack speech display and the successful event together.

An English voice can receive the correct French words. Check the voice and the words separately.

Apple requires a physical device for the [VoiceOver test](https://developer.apple.com/documentation/accessibility/performing-accessibility-testing-for-your-app).
The simulator can check the accessible label, layout and actions. Leave VoiceOver speech open until a dedicated device runs the scenario.

The mobile renderer and the linked Rust library must agree on the frame vocabulary.
The released library requests vocabulary 13. The server sends translated labels and omits the direction.
Rebuild the linked native library and the renderer together to check vocabulary 14.
Check the accessible command position in Arabic and after a return to French.

## Android Local update order

Checking only the final French screen cannot prove that a file update arrived while a translation was pending.
Files first must show File with Archive. Language first must show Fichier with Notes.
The two intermediate accessibility trees and the producer log identify the order.
The ordinary app separately checks the actual language buttons and keyboard behavior.

## Separate touch mode from focus after an update

A held server reply exposes a temporary Android touch state.
Read the dedicated window input mode with the command focus property.
Check focus again after the translation arrives. Then press Enter once without another selection.
The intermediate list and final list identify a stale reply even when focus returns correctly.

Read the intermediate list and command from the same Android capture while a server reply waits.
Repeated captures can consume the network timeout. Retain the first failure and check the actual error before retrying.


## Native speech receipts

XCTest in iOS 27 can read the utterance from the simulator VoiceOver service.
The heading starts with Fichiers and the button starts with Fichier. Check the complete word and role.
An accessible name alone cannot show which voice or utterance the service uses.
The isolated Android test needs both the TalkBack speech display and the corresponding voice in the speech engine log.

An English-primary Android system can speak a French app label with an English voice.
The French-primary test verifies French synthesis when the screen reader has a French system preference.
The application locale and the screen reader voice are distinct settings.
