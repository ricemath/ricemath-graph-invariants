// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathGraphInvariants",
    products: [
        .library(name: "RiceMathGraphInvariants", targets: ["RiceMathGraphInvariants"]),
        .executable(name: "RiceMathGraphInvariantsExample", targets: ["RiceMathGraphInvariantsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathGraphInvariants", path: "Sources/CRiceMathGraphInvariants"),
        .target(name: "RiceMathGraphInvariants", dependencies: ["CRiceMathGraphInvariants"]),
        .executableTarget(
            name: "RiceMathGraphInvariantsExample",
            dependencies: ["RiceMathGraphInvariants"]
        ),
        .testTarget(
            name: "RiceMathGraphInvariantsTests",
            dependencies: ["RiceMathGraphInvariants"],
            path: "tests/RiceMathGraphInvariantsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
