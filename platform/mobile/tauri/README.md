# Simple Office for Android and iOS

A Tauri 2 shell (`com.simple.office`) around the Simple engine
`src/office/pocket`: documents, sheets with formulas and slides. It imports and
exports Word, Excel, CSV and Markdown through the system file pickers, saves on
every edit, works offline and asks for no permission.

- `src/office/pocket` — the engine: formulas, file formats, storage, screens.
  `pocket_step(state, message)` returns the next state and the reply.
- `src-tauri/src/engine.rs` — the one thread that calls it, in process.
- `dist/` — shows what the engine renders and sends events back.
- `src-tauri/gen/android`, `src-tauri/gen/apple` — the native projects.

All code is compiled into the app. Nothing is downloaded or interpreted, as
both stores require.

## Build

Needs Rust with the mobile targets, `cargo install tauri-cli`, a checkout of
`ormastes/simple` and its compiler. Android: JDK 21, SDK platform 36, NDK 28.
iOS: Xcode 26 or later, `xcodegen`, CocoaPods.

```bash
export SIMPLE_ROOT=<ormastes/simple> SIMPLE_BIN=<simple compiler>
sh scripts/build-engine.shs host && (cd src-tauri && cargo test)   # engine + shell tests

# Android: signed bundle for Play
sh scripts/build-engine.shs aarch64-linux-android x86_64-linux-android
SIMPLE_ANDROID_KEYSTORE_PROPERTIES=<file outside the repo> \
  cargo tauri android build --aab --target aarch64 --target x86_64 --ci
sh scripts/check-android-bundle.shs src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab

# iOS: archive (signing needs an Apple Developer team in APPLE_DEVELOPMENT_TEAM)
sh scripts/build-engine.shs aarch64-apple-ios aarch64-apple-ios-sim
cargo tauri ios build --target aarch64 --export-method app-store-connect --ci
```

The keystore file has `storeFile`, `storePassword`, `keyAlias`, `keyPassword`.
Raise `version` in `src-tauri/tauri.conf.json` for every upload.

## GUI system tests

Both erase the app's data on the device they run on.

```bash
sh scripts/test-android-gui.shs --apk <app.apk> --serial <adb serial>
sh scripts/test-ios-gui.shs --device <simulator udid>
```

Store listing, privacy answers and policy: `packages/simple-office/store/`.
