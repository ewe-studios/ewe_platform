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
