// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "NEXMAAdapter",
    platforms: [
        .macOS(.v13),
        .iOS(.v16)
    ],
    products: [
        .library(name: "NEXMAAdapter", targets: ["NEXMAAdapter"]),
    ],
    targets: [
        .target(
            name: "NEXMAAdapter",
            path: "Sources/NEXMAAdapter"
        ),
        .target(
            name: "NEXMARunner",
            dependencies: ["NEXMAAdapter"],
            path: "Sources/NEXMARunner"
        ),
    ]
)
