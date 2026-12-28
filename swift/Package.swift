// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSteam",
    products: [
        .library(name: "RiceMathSteam", targets: ["RiceMathSteam"]),
        .executable(name: "RiceMathSteamExample", targets: ["RiceMathSteamExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSteam", path: "Sources/CRiceMathSteam"),
        .target(name: "RiceMathSteam", dependencies: ["CRiceMathSteam"]),
        .executableTarget(name: "RiceMathSteamExample", dependencies: ["RiceMathSteam"]),
        .testTarget(
            name: "RiceMathSteamTests",
            dependencies: ["RiceMathSteam"],
            path: "tests/RiceMathSteamTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
