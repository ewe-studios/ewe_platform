# Settings and Forms desktop results

Dark Tower passes the desktop acceptance process on X11 and Wayland.
Both processes finish with status zero.
Local and Server each pass four Settings cases and three Forms cases on each display.
The form checks cover range, correction, trailing text, retained drafts, and repeat submission.

The isolated fixture starts from commit `3001a995657bc46773ef36888276b5269496d2c7`.
The source archive and explicit overlays pass the SHA-256 secure hash check.
The release check still needs Windows and live Settings and Forms cases on macOS and mobile.

| Input | SHA-256 digest |
| --- | --- |
| Committed source | `f3f2bd1e2b8d348752835373584c98eb1153288e8e674b1a14e027fdee51791e` |
| Desktop acceptance and test controls | `9b050ca12fcd06cf55b191452f571451c0ac98e08d12d1855b11cdc753256bbf` |
| Desktop frame and acceptance fixes | `ee76290b1043da6530e61b5a998e9ddaab26eb21e237063d27ce1cb65eef0170` |

[Check steps](check.md) · [Findings](learnings.md)
