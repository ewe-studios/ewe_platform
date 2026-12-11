# Foundation Mobile

Enable the `inspection` feature to read a window report from the Android or iOS observer.
Call `inspection::Device::read_window` with the report, the requested element names, and an optional capture.
The reader returns Foundation Inspect window facts.

Android bounds use screen pixels. Its capture covers the full display.
iOS bounds use screen points. Its capture covers the selected XCTest window.
The report keeps the selected window identity for both devices.
