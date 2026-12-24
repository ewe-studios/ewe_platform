# Release

The implementation adds an optional Android device host to `foundation_ui_native`.
`HostMode::Helper` is the default host mode. Both `HostMode::Helper` and `HostMode::Embedded` are supported and clean up on `Drop`.
Gradle builds the standalone Kotlin fat Java archive (JAR) from `mobile/android/device-host` (`:device-host:standaloneJar`).
Runtime discovery checks explicit configuration, `JAVA_HOME`, `PATH`, and standard Java Development Kit (JDK) locations in order.
The current verification covers macOS (Apple Silicon) and Linux (`x86_64` Kiri container).
Windows verification is deferred. Physical Android device checks remain open.
See [verification progress](progress.md) and [build instructions](../../mobile/android/device-host/README.md).
