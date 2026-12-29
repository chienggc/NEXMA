// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MobileFlowAdapter",
    platforms: [
        .macOS(.v13),
        .iOS(.v16)
    ],
    products: [
        .library(name: "MobileFlowAdapter", targets: ["MobileFlowAdapter"]),
    ],
    targets: [
        .target(
            name: "MobileFlowAdapter",
            path: "Sources/MobileFlowAdapter"
        ),
        .target(
            name: "MobileFlowRunner",
            dependencies: ["MobileFlowAdapter"],
            path: "Sources/MobileFlowRunner"
        ),
    ]
)
