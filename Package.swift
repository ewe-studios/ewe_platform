// swift-tools-version: 6.0
import Foundation
import PackageDescription

let localBinary = ".build-inputs/EweCoreFFI.xcframework"
let directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let core: Target = FileManager.default.fileExists(atPath: directory.appending(path: localBinary).path)
    ? .binaryTarget(name: "EweCoreFFI", path: localBinary)
    : .binaryTarget(name: "EweCoreFFI",
        url: "https://github.com/ewe-studios/ewe_platform/releases/download/native-ui-v0.1.2/EweCoreFFI.xcframework.zip",
        checksum: "b67a81a5f89f6f5d35bb2a8fd10856147ad34597cec042278e0e6fd9ccd5e132")

let package = Package(name: "EweUI", platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "EweUI", targets: ["EweUI"]),
        .library(name: "EweMacOSObservations", targets: ["EweMacOSObservations"]),
        .library(name: "EweIOSObservations", targets: ["EweIOSObservations"])
    ],
    dependencies: [.package(url: "https://github.com/google/flatbuffers.git", exact: "25.9.23")],
    targets: [
        core,
        .target(name: "EweGraphicsBridge", path: "mobile/ios/Sources/EweGraphicsBridge"),
        .target(name: "EweCore", dependencies: ["EweCoreFFI"], path: "mobile/ios/Sources/EweCore"),
        .target(name: "EweWire", dependencies: [.product(name: "FlatBuffers", package: "flatbuffers")], path: "mobile/ios/Sources/EweWire"),
        .target(name: "EweUI", dependencies: ["EweGraphicsBridge", "EweWire", .product(name: "FlatBuffers", package: "flatbuffers"),
            .target(name: "EweCore", condition: .when(platforms: [.iOS, .macOS]))], path: "mobile/ios/Sources/EweUI"),
        .target(name: "EweMacOSObservations", path: "desktop/macos/Sources/EweMacOSObservations"),
        .target(name: "EweIOSObservations", path: "mobile/ios/Sources/EweIOSObservations"),
        .testTarget(name: "EweUITests", dependencies: ["EweUI"], path: "mobile/ios/Tests/EweUITests", resources: [.copy("Fixtures")])
    ], swiftLanguageModes: [.v5])
