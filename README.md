# NABI View

A fast, local image viewer for Windows, macOS, Linux, iOS and Android. [Project site](https://lab.saro.me/app/nabi-view)

[MIT License](LICENSE) · [Third-party notices](THIRD_PARTY.md)

Use the locale catalog's `app-name` for the installed app and store listing. iPhone and iPad use `app-name-ios`.

## Build

Run `rustup show` from the repo root. Install Git, CMake, Perl, Python 3.9+ and NASM for x64 builds.

| Platform | Tools | Command |
| --- | --- | --- |
| Windows | MSVC C++ Build Tools, Windows SDK, Git for Windows | `.\build.bat native --full` |
| macOS | Xcode Command Line Tools | `sh build.sh native --full` |
| Linux | C/C++, pkg-config, XKB, Wayland, X11, XCB and Vulkan libraries | `sh build.sh native --full` |
| iOS | Xcode, iOS support, `aarch64-apple-ios-sim` or `x86_64-apple-ios` | `sh build/ios.sh --build-only` |
| Android | JDK 17, Gradle 8.11.1, SDK 36, Build Tools 35, NDK r28+, `aarch64-linux-android` | `sh build/android.sh --build-only` |

Install Rust targets with `rustup target add`. Set `ANDROID_HOME` and `ANDROID_NDK_HOME` before building Android. For a Universal Mac build, add `aarch64-apple-darwin` and `x86_64-apple-darwin` and run `sh build.sh macos-universal --full`.

Desktop packages are in `target/package/`, DMGs in `target/dist/`, iOS simulator apps in `target/mobile/`, and Android APKs in `target/android/gradle/app/outputs/apk/`. Linux execution requires a graphical session, GPU drivers and a portal backend for file dialogs.

```sh
cargo run --locked --release
cargo test --locked --release
```
