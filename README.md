FerrisQuest — An interactive Rust learning environment. 

https://github.com/aj781bio/ferris-quest/releases/latest

Learn Rust through bite-sized, typing-first interactive lessons — built in Rust, designed as an unofficial companion to rust-lang.org/learn.
What's Inside (Full Edition)

    74 Lessons & 210 Exercises across 20 tracks and 5 tiers:
        Tier 0.5 — Start From 0.5 (Python → Rust): Bridge straight from High school python into Rust.
        Tier 1 — Get Started: The Book, Rust by Example, and Rustlings
        Tier 2 — Core Docs: std, Edition Guide (2015–2024), Cargo, rustdoc, rustc, and the Compiler Error Index
        Tier 3 — Domains: CLI Book and Embedded Book
        Tier 4 — Master Rust: The Reference, The Rustonomicon, and The Unstable Book
    102 Typed-answer challenges (68 CodeType + 34 FillBlank drills) alongside Multiple Choice, Spot-the-Bug, Compiler Error Diagnosis, True/False, and Token Ordering.
    Live rustc Coding Sandbox: 34 puzzles across 10 searchable categories plus 10 endless procedural puzzle generators.
    Every lesson is open from day one, with XP, ranks, streaks, 15 achievements, Light & Dark themes etc, there are no gates for any content.
    100% Offline & Private. 

Requirements & Windows Notice

    Platform: Windows 10/11 (64-bit). Self-contained binary — no extra runtimes needed.
    All 74 lessons work completely offline. Live compiling inside the Sandbox tab requires a local Rust install (rustc via rustup.rs), but that should become reasonably clear once you've done the first few levels. 
    Because this is an unsigned homemade executable, Windows SmartScreen may show a warning on first launch.

https://buymeacoffee.com/aidanj only if you're feeling very kind and can easily afford it. 

Copyright © 2026 Aidan Johnson. Independent educational project — not officially affiliated with, sponsored by, or endorsed by the Rust Foundation or the Rust Project. "Rust" and "Cargo" are trademarks of the Rust Foundation. Mascot inspired by Ferris the Crab (Karen Rustad Tölva, CC0 1.0).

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

## License & Attributions

Copyright (c) 2026 **Aidan Johnson** (`https://github.com/aj781bio`). Dual-licensed under **MIT** ([LICENSE-MIT](LICENSE-MIT)) or **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled font notices, crate dependencies, Ferris CC0 credit (Karen Rustad Tölva), and upstream Rust documentation attributions.
