# FerrisQuest Architecture & Mobile Export Roadmap

FerrisQuest is structured as a two-crate Cargo workspace so the **learning engine** and **presentation layer** stay completely decoupled.

```text
ferris-quest/
├── Cargo.toml                 # Workspace root + release optimization profile (LTO + strip)
├── crates/
│   ├── ferris-core/           # Pure Rust, ZERO GUI dependencies!
│   │   └── src/
│   │       ├── model.rs       # Serializable domain models (Track, Lesson, Exercise, UserProfile)
│   │       ├── curriculum/    # All 17 tracks mirroring https://rust-lang.org/learn/
│   │       ├── engine.rs      # LessonSession state machine, XP, streak, hearts, shop, practice
│   │       ├── achievements.rs# Unlockable badge rules
│   │       ├── highlighter.rs # Zero-dep Rust syntax tokenizer
│   │       ├── persistence.rs # Cross-platform JSON save/load
│   │       └── compiler.rs    # Feature-gated local `rustc` runner (off on wasm/mobile)
│   └── ferris-app/            # Cross-platform egui/eframe GUI frontend
│       └── src/
│           ├── main.rs        # Native desktop entrypoint + procedural crab window icon
│           ├── app.rs         # Adaptive desktop sidebar / mobile bottom nav shell
│           ├── theme.rs       # Dark/Light palettes, chunky 3D widgets, vector Ferris art
│           ├── confetti.rs    # Particle physics celebration overlay
│           └── views/         # Learn path, Lesson player, Practice, Sandbox, Quests/Shop/Docs
└── .github/workflows/
    └── release.yml            # Multi-OS GitHub Releases pipeline (Windows, macOS, Linux)
```

## Export Paths

### 1. Desktop GitHub Releases (Ready Now)
Push a tag like `v0.1.0` to trigger `.github/workflows/release.yml`, producing standalone stripped executables for Windows, Linux, and macOS. Zero external runtime files required!

### 2. Web / GitHub Pages (WASM)
`ferris-core` already disables `local-compiler` on `target_arch = "wasm32"`. Adding an `eframe` web entrypoint (`eframe::WebRunner`) + `trunk build --release` lets FerrisQuest run right in the browser on GitHub Pages, with `UserProfile` persisted to `localStorage`.

### 3. Android & iOS (Mobile Apps)
Two clean options thanks to the `ferris-core` separation:
- **Option A — Pure Rust UI (`egui` + `android-activity` / iOS):** `ferris-app` already switches to a phone-friendly bottom navigation bar under `860px` width! Wire `eframe`'s `android-native-activity` feature for a single-codebase mobile build.
- **Option B — Native SwiftUI / Jetpack Compose via UniFFI:** Disable `local-compiler` (`--no-default-features`) and expose `ferris-core`'s `LessonSession`, `build_curriculum()`, and JSON `UserProfile` over UniFFI to build 100% native iOS and Android UIs with haptics, push notifications for daily streaks, and offline storage.
