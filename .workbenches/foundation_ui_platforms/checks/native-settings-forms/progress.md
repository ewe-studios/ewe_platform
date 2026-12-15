# Settings and Forms desktop results

Dark Tower passes the desktop acceptance process on X11 and Wayland.
Both processes finish with status zero.
Local and Server each pass four Settings cases and three Forms cases on each display.
The form checks cover range, correction, trailing text, retained drafts, and repeat submission.

The isolated fixture starts from commit `3001a995657bc46773ef36888276b5269496d2c7`.
The source archive and explicit overlays pass the SHA-256 secure hash check.

| Input | SHA-256 digest |
| --- | --- |
| Committed source | `f3f2bd1e2b8d348752835373584c98eb1153288e8e674b1a14e027fdee51791e` |
| Desktop acceptance and test controls | `9b050ca12fcd06cf55b191452f571451c0ac98e08d12d1855b11cdc753256bbf` |
| Desktop frame and acceptance fixes | `ee76290b1043da6530e61b5a998e9ddaab26eb21e237063d27ce1cb65eef0170` |

## Hosted Windows

The package check uses commit `9c0f962e345994bb712858ed5b3d05a2474d6262` on Windows Server 2025.
Local and Server each pass four Settings and three Forms cases.
All 22 Rust integration tests also pass.
The overall job fails later on two Server language overlap checks.
The French and Arabic files-first checks time out while waiting for the held language reply.

[Hosted Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/49313380619/job/151740163935)

Live Settings and Forms on macOS and mobile remain open.

[Check steps](check.md) · [Findings](learnings.md)
