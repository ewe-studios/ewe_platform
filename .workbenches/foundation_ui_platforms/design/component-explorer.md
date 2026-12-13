# Component explorer screens

These layouts show the proposed controls. Replace each diagram with a linked capture after verifying the corresponding host.
Keep a record of the expected states with each capture.

## Wide window

The left column selects a working example. The right column displays the actual component and its application state.

```text
Components                   Change a setting  /  Switch
Find a component             Product updates

Change a setting             Product updates         [ Off ]
  Switch                     Locked preference       [ On  ]  Locked

                             Accepted changes        0
                             Last action             None

                             Reset example
```

## Narrow window

The catalog opens a detail screen. Back restores the selected item and the catalog scroll position.

```text
‹ Components          Switch

Product updates       [ On ]
Locked preference     [ On ]  Locked

Accepted changes      1
Last action           Product updates on

Reset example
```

Use the shared theme and host text size. Keep the focus indicator visible.
Let labels wrap. Give the two controls distinct accessible names. Support light and dark appearance.
Describe the locked state with text and the native disabled property.
Do not announce the same state twice. Keep diagnostic text separate from the accessible control name.
Only show examples with working implementations. Keep unfinished items in the [catalog](../catalog.md).

## Language case on iOS

The navigation title fits the narrow screen. The file controls and language options use separate groups.
The case heading stays readable. The native button and the private file name remain distinct.

![French language case running in Apple Device Hub](language-ios-server.png)

This capture shows the generated iPhone server host after the translated command opens the file menu.
The photo count uses French. The file names remain `File` and `Archive`.
See the [language evidence](../stories/01-read-in-my-language/evidence.md) for the command, refresh and return steps.

## Language case on Android

The generated Android host uses the native Material controls. The longer case heading wraps within the screen.
The scroll view keeps the language choices reachable.

![French language case running on the Android emulator](language-android-server.png)

The file menu has opened once. The refreshed entry reads `Archive` and the selected photo remains 2.
