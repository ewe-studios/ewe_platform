# Checkbox observer learnings

The Rust observer result keeps a nullable checkbox state beside each element.
Old observer results without that field still decode.
Unknown state names fail decoding.

AT-SPI reports checked and indeterminate flags separately.
The observer checks indeterminate first because mixed controls may also report checked.
Windows reports the state through the Toggle pattern.
macOS reports it through the Accessibility value.

A successful accessibility press can return before the application updates the Checkbox.
Both Linux displays returned the initial mixed value on the immediate read. [Issue #2342](https://github.com/ewe-studios/ewe_platform/issues/2342)
The fixture waits for the expected state in the same window. It uses read-only requests after the first press.
The Linux process observer reports unsupported input explicitly. It cannot enter text. [Issue #2341](https://github.com/ewe-studios/ewe_platform/issues/2341)
