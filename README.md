# YouTube Sim

An idle YouTube channel simulator for Android, written in Rust.

- `rust/core` game logic: growth simulation, uploads, lives, skills, seasons, races, sealed save files
- `rust/app` the Slint user interface, save slots, settings and the in-app updater
- `rust/android` a minimal Gradle wrapper that packages the Rust library into an APK (plus one small Java installer helper)

Versions count up on every build (2.4.0, 2.4.1, ...). Edit `rust/version.txt` for a bigger step. The original web version lives on the `main` branch and its history is in `CHANGELOG.md`.

Build: push to `rust-rewrite`. CI runs the core tests, builds the native library with `cargo-ndk` and signs the APK.
