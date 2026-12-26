// swift-tools-version:5.7
// TASK-005 spike plugin: background location on iOS (../../README.md).

import PackageDescription

let package = Package(
  name: "tauri-plugin-tracker",
  platforms: [
    .iOS(.v16)
  ],
  products: [
    .library(
      name: "tauri-plugin-tracker",
      type: .static,
      targets: ["tauri-plugin-tracker"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-tracker",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources")
  ]
)
