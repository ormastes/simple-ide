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

# From the root of this repository. Android: signed and checked bundle for Play
SIMPLE_ANDROID_KEYSTORE_PROPERTIES=<file outside the repo> \
  simple spm app pack --target=android --renderer=tauri --release --manifest=packages/simple-office/mobile.sdn
# iOS: signed archive
APPLE_DEVELOPMENT_TEAM=<team id> \
  simple spm app pack --target=ios --renderer=tauri --release --manifest=packages/simple-office/mobile.sdn
```

`spm` runs `scripts/package.shs`, which can also be used alone (`--unsigned`
builds without a key). A release without a key is refused. A signed bundle or
APK is kept only after `scripts/check-android-bundle.shs <file>` passes, which
also rejects home folders of the build computer in the binaries.

The keystore file has `storeFile`, `storePassword`, `keyAlias`, `keyPassword`.
Raise `version` in `src-tauri/tauri.conf.json` and `mobile.sdn` for every upload.

## Updates

On Android the app asks Google Play, after its first screen, whether a newer
build exists. The answer is stored and may be shown from the next start on,
once per build, with "Remind me later" (30 days) and "Skip this version". Play
downloads the update and the app restarts only when the person agrees.

- `src/office/pocket/store_update.spl` — decides, using SPM's update policy.
- `gen/android/.../UpdatePlugin.kt` — asks Play and starts its flow. An app not
  installed by Play gets no answer and stays silent.
- iOS shows nothing: the App Store updates apps itself and offers no way to ask
  it, so there is no evidence to show a notice from.

## GUI system tests

Both erase the app's data on the device they run on.

```bash
sh scripts/test-android-gui.shs --apk <app.apk> --serial <adb serial>
sh scripts/test-android-gui.shs --updates --apk <debug.apk> --serial <adb serial>   # with Google's fake Play
sh scripts/test-ios-gui.shs --device <simulator udid>
```

Store listing, privacy answers and policy: `packages/simple-office/store/`.
