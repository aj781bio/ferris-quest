# 🦀 FerrisQuest — Interactive Rust Mastery

A bite-sized, gamified desktop application **written in Rust**, serving as an unofficial interactive companion to **[rust-lang.org/learn/](https://rust-lang.org/learn/)**.

> *Disclaimer: FerrisQuest is an independent community educational project and is not officially affiliated with, sponsored by, or endorsed by the Rust Foundation or the Rust Project.*

Built as a standalone executable for GitHub Releases, with a cleanly decoupled core engine (`ferris-core`) designed for future export to **WebAssembly (GitHub Pages)**, **Android**, and **iOS**.

---

## ✨ Features

- **74 Lessons & 210 Interactive Exercises** across **20 tracks** and **5 tiers**:
  - **Tier 0.5 — Start From 0.5 (Python → Rust):** 3 bridge tracks (9 lessons) mapping GCSE / A-Level Python (`print`, `#`, indentation, `True`/`False`, `str`, `elif`, `and`/`or`/`not`, `range()`, `def`, `list`, `None`, `try/except`) straight into Rust
  - **Tier 1 — Get Started (Rust Orange):** *The Book* (Foundations, Ownership & Types, Errors/Generics/Traits/Lifetimes, Iterators/Smart Pointers/Concurrency/Async), *Rust by Example*, and *Rustlings Workout*
  - **Tier 2 — Core Documentation (Cobalt Blue):** *Standard Library (`std`)*, *Edition Guide (2015–2024)*, *Cargo Book*, *rustdoc Book*, *rustc Book*, and *Compiler Error Index*
  - **Tier 3 — Application Domains (Amber):** *Command Line Book* and *Embedded Book*
  - **Tier 4 — Master Rust (Sapphire Blue):** *The Reference*, *The Rustonomicon*, and *The Unstable Book*
- **Typing-First Interactive Challenges (102 typing tasks!):**
  1. **Type the Code (`CodeType`)** — 68 direct typing challenges with smart spacing/semicolon normalization
  2. **Type in Blank (`FillBlank`)** — 34 code-template prompts with collapsible word-hint chips
  3. Multiple Choice (`1`–`4` shortcuts & `Enter`)
  4. Spot the Bug (click the exact buggy line in a syntax-highlighted snippet)
  5. Compiler Error Diagnosis (authentic `rustc` error codes)
  6. True / False & occasional Order-the-Tokens drills
- **Stress-Free, Open Exploration:**
  - **No lives/hearts & no lesson locks** — all 74 lessons across all 5 tiers are open from day one
  - Animated **on-first-boot Preface intro** inspired by *The Rust Programming Language* (replayable from Progress → Settings)
  - XP, progressive Rank ladder (*Crab Hatchling* → *Rustacean Grandmaster*), combo bonuses, 1–3 mastery stars per lesson, daily XP goal & streak tracker
  - **15 unlockable Achievements** & confetti celebrations
  - **Practice Hub** (Spaced-repetition Mistake Review, Compiler Error Blitz, Quick Random Mix)
- **Live Interactive `rustc` Sandbox (34 Handcrafted + 10 Endless Procedural Archetypes):** Filter by 10 categories (*Basics*, *Syntax & Flow*, *Ownership*, *Structs & Enums*, *Collections & Iterators*, *Errors & Parsing*, *Traits & Generics*, *Concurrency*, *CLI & Formatting*, *Master / Unsafe*) or live keyword search, generate fresh compilable Rust puzzles on demand, and compile/run real Rust code with your local `rustc` toolchain.
- **Adaptive Layout & Theme:** Dark & Light themes, zero external asset files (procedural vector Ferris mascot & window icon!), and a responsive mobile-style bottom navigation bar when resized below `860px`.
- **Automatic Local Persistence:** Progress saves automatically as JSON (`%APPDATA%\FerrisQuest\save.json` on Windows, `~/.local/share/ferris-quest/save.json` on Linux, `~/Library/Application Support/FerrisQuest/save.json` on macOS).

---

## 🚀 Building & Running

```bash
# Run unit tests (validates every exercise, game mechanic, and sandbox solution)
cargo test

# Run in debug mode
cargo run

# Build optimized standalone executable for GitHub Releases
cargo build --release
# Output: target/release/ferris-quest.exe (Windows) or target/release/ferris-quest (Linux/macOS)
```

---

## 📱 Architecture & Future Mobile Export

See [ARCHITECTURE.md](ARCHITECTURE.md) for how `ferris-core` is cleanly separated from `ferris-app` so this exact curriculum and gamification engine can be exported to **WASM (GitHub Pages)**, **Android**, and **iOS**.

## License & Attributions

Copyright (c) 2026 **Aidan Johnson** (`https://github.com/aj781bio`). Dual-licensed under **MIT** ([LICENSE-MIT](LICENSE-MIT)) or **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled font notices, crate dependencies, Ferris CC0 credit (Karen Rustad Tölva), and upstream Rust documentation attributions.
