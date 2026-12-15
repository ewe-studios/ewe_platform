# Android command language

[Story 01](../../../stories/01-read-in-my-language/STORY.md) requires the screen reader to name the focused File command Fichier.
The file name stays File.

## Terms

- A language span identifies the language of a range of text.
- Compose is the Android rendering library.
- TalkBack is the Android screen reader.
- The speech engine converts text to speech.

## Text and voice

Compose uses a text style to draw the command. The earlier style supplies no language span to the Android accessibility service.
The earlier button also repeats the command in a plain description.
The device test reads the Android accessibility text before and after the change.
The first two test runs find Fichier without the French span.

The renderer now attaches the selected language to the complete command text.
A simple button uses that text when the description repeats its name.
A distinct description still takes precedence. A command with no language keeps its previous description.
The device test checks the French span, one action, and the English span after the next change.

A correct language span does not establish which voice a screen reader uses.
Check the focused control, the TalkBack speech display and the speech engine event separately.
A seven-character event alone cannot identify Fichier.
A user can choose a [spoken language in TalkBack](https://support.google.com/accessibility/android/answer/6283655?hl=en).
The product must respect those settings.

## Updates

A tap can change Android input mode. Check keyboard focus after the reply and before the next key.
A sequence of two taps cannot prove the order of overlapping replies.
Use the [Local producer](../android-local-mounted.md) and [Server fixture](../android-server-mounted.md) for those checks.

## Case isolation

The first driver stops at the first failed observation.
Separate tests let the remaining cases run after one fails.
The Valtron runtime holds a process-wide lock for the lifetime of each test pool.
The test thread stops the application after success or a failed assertion.
It then releases the loopback server.
The executor can report an already-ready signal during device input.
[Issue 613](https://github.com/ewe-studios/ewe_platform/issues/613) records this warning.

## Emulator readiness

The Android boot flag can appear while startup services still block input.
During one replay, Android reports a frozen system interface before Explorer starts.
Wait for the launcher to keep focus across three consecutive accessibility reports.
Check the Android event log for new system warnings before and after the test.
The next complete replay passes with the original time limits.
