# iOS development notes

- Target platform is exclusively **iPhone** (iOS 18+). iPad is out of scope and not relevant (`TARGETED_DEVICE_FAMILY = 1`).
- Keep the app, Widget Extension and test deployment targets at iOS 18.0. Guard newer APIs with availability checks and provide working iOS 18 alternatives.
- Keep task rules, validation, queries, and file serialization in `mlocraft-core`. Swift owns navigation and presentation only.
- Call the C ABI from one serial owner (`WorkspaceStore`). Never use a handle concurrently. Free every returned C string with `mlocraft_string_free`.
- Make edits in a cloned `Workspace`, validate and save before publishing the new snapshot. Do not overwrite a damaged primary file or silently restore its `.bak`.
- Preserve fields not shown in the mobile editor. The Swift DTO is read-only; write changes through core commands.
- Build with the pinned Rust 1.99.0 toolchain and run the iPhone simulator test suite on both iOS 18 and iOS 26 (e.g. `iPhone 16 Pro`, iOS 18.3.1 and `iPhone 17`, iOS 26.0.1) after changing the bridge or Xcode project.
