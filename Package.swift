// swift-tools-version: 6.0
import Foundation
import PackageDescription

let tinyASRLibPath = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .appendingPathComponent("rust/cicada-asr/target/release/libcicada_asr.a")
    .path
let tinyASRAvailable = FileManager.default.fileExists(atPath: tinyASRLibPath)
let tinyASRDir = URL(fileURLWithPath: tinyASRLibPath).deletingLastPathComponent().path

var cicadaDeps: [Target.Dependency] = []
var cicadaSwiftSettings: [SwiftSetting] = []
var cicadaLinkerSettings: [LinkerSetting] = []
var extraTargets: [Target] = []

if tinyASRAvailable {
    extraTargets.append(.target(name: "CCicadaASR", path: "Sources/CCicadaASR", publicHeadersPath: "include"))
    cicadaDeps.append("CCicadaASR")
    cicadaSwiftSettings.append(.define("CICADA_TINYASR"))
    cicadaLinkerSettings.append(.unsafeFlags(["-L", tinyASRDir, "-lcicada_asr"]))
}

let package = Package(
    name: "Cicada",
    platforms: [.macOS("14.4")],
    targets: extraTargets + [
        .executableTarget(
            name: "Cicada",
            dependencies: cicadaDeps,
            path: "Sources/Cicada",
            swiftSettings: cicadaSwiftSettings,
            linkerSettings: cicadaLinkerSettings
        ),
        .executableTarget(name: "CicadaIcon", path: "Sources/CicadaIcon"),
        .testTarget(name: "CicadaTests", dependencies: ["Cicada"], path: "Tests/CicadaTests"),
    ],
    swiftLanguageModes: [.v5]
)
