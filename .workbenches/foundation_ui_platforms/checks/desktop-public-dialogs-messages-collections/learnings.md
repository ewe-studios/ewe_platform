# Public desktop control findings

The portable Dialog already emits a named modal. The decoder can now mount its CancelButton action.
The desktop host renders a modal as a group and has no policy to restore focus to its opener.
The named draft stays outside the replaceable dialog slot in the acceptance fixture.
The attachment retry model already rejects replies from a removed attachment.
The public attachment controls use that model to determine which actions are available.

The baseline compile confirms that three families have no public application components.
The attachment component uses the existing retry model.
The dialog fixture sends a desktop input event to update the named draft before opening the modal.
The host uses the active modal to restrict focus and input. The fixture checks the focus policy without a window.
The main dialog remains an overlay. Its scope identifies the original opener when a named update replaces the dialog.
The tests check frames and action routing. They cannot confirm what the operating system announces.

[Desktop modal focus issue #2351](https://github.com/ewe-studios/ewe_platform/issues/2351)

The calendar validates century leap dates before storing a selection.
The date picker separates its typed draft and its confirmed date range.
The color picker keeps the preview separate from its committed color.
The verification field renders a masked value and uses the desktop password input role.
The questionnaire keeps an external error until the user changes the affected answer.

The existing native utility map uses static property names.
The separate owned map adds manifest-defined names without changing the existing public type.
The theme regression first rejects the incompatible map type. All six theme tests pass after the split.

The continuous integration (CI) desktop phase previously registered only the window suites.
It now registers the headless native targets with the desktop feature in the same package plan.
A package-only Windows dispatch also selects the window suites.
The package plan keeps one macOS shard and one Windows shard.
The three new targets increase each shard weight from seven to ten.

[Missing headless registration issue #2360](https://github.com/ewe-studios/ewe_platform/issues/2360)
