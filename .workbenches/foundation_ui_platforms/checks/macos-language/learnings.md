# Story 01 observations on macOS

The [hosted test](progress.md) verifies keyboard focus inside the application.
The panel can keep focus on File even when another application owns the desktop.
The accessibility query returns the translated command name.
Only a screen reader can confirm the spoken command.
The hosted test does not start VoiceOver.
The [earlier normal window attempt](https://github.com/ewe-studios/ewe_platform/issues/2269) changes the foreground application.
Use a dedicated session for the remaining speech and normal window checks.
