# Apple simulator observations for Story 01

The [test results](progress.md) separate speech after navigation from speech during an update.
A single tap while VoiceOver runs moves its focus to the French language button.
The command still reads File at this point.
A held language reply lets the test focus File before the translated frame arrives.
The existing command then reports the new accessibility label.
The first speech check returns the old English utterance in both modes.
Check later utterances and adjacent controls before attributing the result to a focus change.

A failed XCTest assertion can terminate the test before Swift runs its cleanup block.
The dedicated restoration test disables VoiceOver and verifies its state.
The held-reply tests record assertion failures and continue through cleanup.
The foreground guard stops the run if the foreground application changes.

## Separate label, focus and speech

The second run polls the same speech for five seconds. It still returns “File Button”.
Moving forward returns “File”. Moving back returns “Fichier Bouton”.
The command keeps its position and the new label reaches VoiceOver after navigation.
The service reports the speech of the current element. This query does not count completed announcements.

The SwiftUI focus state changes with the selected element.
It reads true on the command and false on the private file.
A layout change notification targets the correct translated command.
Both immediate and deferred notifications leave the same English speech in the service.
The renderer does not keep this ineffective change.

The starter test uses a teardown block to restore VoiceOver after a service error.
A failed Server move still ends with VoiceOver off. The Rust service stops and the English preview returns.

## Observe the actual announcement

The standard SwiftUI control compares five updates.
A label change alone leaves the previous speech in the test service.
Layout, screen and same-element focus notifications also leave that speech unchanged.
Only a deferred announcement produces a successful completion for the new label.
The [Apple accessibility guidance](https://developer.apple.com/videos/play/wwdc2026/8005/?time=897) describes an announcement that keeps focus in place.

SwiftUI can report the old accessibility label during the update callback.
The Local trace shows the same element before and after the callback.
After the main actor yields, the element has the translated label and SwiftUI reports the correct focus.
Check both the element identity and the current label again before posting the announcement.
This prevents a late callback from reading a label after the reader moves away.

The live announcement says “Fichier”. Navigation to the command says “Fichier Bouton”.
VoiceOver supplies the role on navigation. The application supplies only the new name.

The Rust overlap service accepts one native client.
A second launch against the same service cannot load its initial view.
A fresh loopback service for each Server case keeps the two tests independent.
The observer runs only in debug builds when the test requests it.
