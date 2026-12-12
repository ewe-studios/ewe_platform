# Overlay copy progress

## Verified on macOS

[Issue 2140](https://github.com/ewe-studios/ewe_platform/issues/2140) tracks the whole-file read in the copy to the writable layer.

Three regression tests fail before the repair because an initial request exceeds the configured size.
They pass after the repair. They verify short reads, incomplete file cleanup and visibility during a copy.
The directory-backed test verifies both ends and the middle of a 143-mebibyte file.
The test process uses 5,111,808 bytes of resident memory after the repair.

## Remaining

Run the same repair tests on Linux and Windows.
Track storage backend buffering in [issue 2141](https://github.com/ewe-studios/ewe_platform/issues/2141).
