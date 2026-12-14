# Checkbox observer progress

The observer selects the checkbox role and returns unchecked, checked, or indeterminate.
The shared observer contract passes 3 tests on macOS. The final native fixture compiles on macOS.
Live checkbox observation on macOS and Windows remains open.

The Linux X11 and Wayland fixture first passed with overlay `e288db8a503bb464066433906d9cf2508ff8a7b07d144aaba13380d07aa156e7`.
A repeat on both displays with overlay `3e39522e6ccee0aaf4860017412360463d4f81e8a4acb38917627c1c47b19b8c` returned mixed immediately after Press.
The revised fixture sends one press and polls without input for each expected state. [Issue #2342](https://github.com/ewe-studios/ewe_platform/issues/2342)
The final source overlay `bd018c39a096b43e8a6cf1dd6bced0d9cab35ac17afd70b2b555be2aea91d3f2` passes the live fixture on X11 and Wayland.
Each run observes mixed, checked, and unchecked in the same window.

The Linux process observer rejects typed text. [Issue #2341](https://github.com/ewe-studios/ewe_platform/issues/2341)
See the [check](check.md) and [learnings](learnings.md).
