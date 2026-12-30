use crate::model::{Exercise, ExerciseKind, Guidebook, Lesson, Pillar, Track};

pub fn tracks() -> Vec<Track> {
    vec![
        std_library(),
        edition_guide(),
        cargo_book(),
        rustdoc_book(),
        rustc_book(),
        error_index(),
    ]
}

fn std_library() -> Track {
    Track {
        id: "std-library",
        pillar: Pillar::CoreDocs,
        title: "The Standard Library (std)",
        short_title: "std Library",
        icon: "🧰",
        source_name: "std — Rust Standard Library API",
        source_url: "https://doc.rust-lang.org/std/index.html",
        description: "Master Rust's rich standard library: Option/Result combinators, collections, fs/io, Path/PathBuf, time, and sync primitives.",
        guidebook: Guidebook {
            summary: "The standard library (`std`) is layered cleanly: `core` (no OS, no heap), `alloc` (heap collections like `Vec`/`String`), and `std` (files, networking, threads, time).",
            key_points: &[
                "`Option` & `Result` combinators: `.map()`, `.and_then()`, `.unwrap_or()`, `.unwrap_or_else()`, `.ok_or()`.",
                "`Path` is to `PathBuf` what `str` is to `String` (borrowed vs owned).",
                "`BTreeMap` keeps keys sorted; `HashMap` gives O(1) average lookup with randomized SipHash.",
                "Use `std::time::Instant` for monotonic benchmarking/elapsed durations, `SystemTime` for wall-clock time.",
                "The prelude auto-imports essentials like `Option`, `Result`, `Vec`, `String`, `Clone`, `Iterator`.",
            ],
            example_code: "let parsed: i32 = Some(\"21\")\n    .and_then(|s| s.parse::<i32>().ok())\n    .map(|n| n * 2)\n    .unwrap_or(0); // 42",
            rustup_tip: "Run `rustup doc --std` for instant offline search of every std type and method!",
        },
        lessons: vec![
            Lesson {
                id: "std-1",
                track_id: "std-library",
                title: "Option & Result Combinators",
                subtitle: "map, and_then, unwrap_or_else & ok_or",
                concept_note: "Instead of nesting `match` blocks three levels deep, chain combinators on `Option` and `Result` to express transformations cleanly and panic-free!",
                concept_code: Some("fn double_first(v: &[i32]) -> Option<i32> {\n    v.first().map(|&n| n * 2)\n}"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "std-1-1",
                        prompt: "Which combinator transforms `Option<T>` using a closure that itself returns `Option<U>` (avoiding `Option<Option<U>>`)?",
                        kind: ExerciseKind::FillBlank {
                            template: "let n: Option<i32> = input.___(|s| s.parse().ok());",
                            answers: &["and_then"],
                            bank: &["and_then", "map", "flatten", "unwrap_or", "filter"],
                        },
                        explanation: "`.and_then()` (monadic bind / flatMap) flattens a nested `Option<Option<U>>` directly into `Option<U>`.",
                        hint: "Two words joined with underscore: `and_...`.",
                    },
                    Exercise {
                        id: "std-1-2",
                        prompt: "When is `.unwrap_or_else(|| expensive())` better than `.unwrap_or(expensive())`?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "When computing the fallback is expensive, because the closure runs lazily only on `None`/`Err`",
                                "When the fallback value is a literal integer like `0`",
                                "When you want the program to panic on `None`",
                                "They generate identical runtime execution order",
                            ],
                            correct_index: 0,
                        },
                        explanation: "`.unwrap_or(expr)` always evaluates `expr` eagerly even if the value is `Some`, whereas `.unwrap_or_else` only calls its closure when needed.",
                        hint: "Eager argument evaluation vs lazy closure.",
                    },
                    Exercise {
                        id: "std-1-3",
                        prompt: "Which method converts an `Option<T>` into a `Result<T, E>` using the provided error value?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("let user = find_user(id).___(\"not found\")?;"),
                            options: &["ok_or", "to_result", "expect", "err_or"],
                            correct_index: 0,
                        },
                        explanation: "`opt.ok_or(err)` turns `Some(v)` into `Ok(v)` and `None` into `Err(err)`. Use `ok_or_else` if constructing `err` allocates.",
                        hint: "`Ok` or ...?",
                    },
                ],
            },
            Lesson {
                id: "std-2",
                track_id: "std-library",
                title: "Paths, Collections & Time",
                subtitle: "Path/PathBuf, BTreeMap & Instant",
                concept_note: "Rust's `std` gives you OS-safe paths, sorted & hashed maps, and monotonic clocks. Knowing the exact borrowed/owned pairs (`&Path`/`PathBuf`, `&OsStr`/`OsString`) makes system APIs effortless.",
                concept_code: Some("use std::time::Instant;\nlet start = Instant::now();\n// do work...\nprintln!(\"{:?}\", start.elapsed());"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "std-2-1",
                        prompt: "Which map type in `std::collections` keeps its keys in sorted order?",
                        kind: ExerciseKind::FillBlank {
                            template: "use std::collections::___;\nlet mut ordered = ___::new();",
                            answers: &["BTreeMap"],
                            bank: &["BTreeMap", "HashMap", "VecMap", "SortedMap", "TreeHash"],
                        },
                        explanation: "`BTreeMap` stores entries in a B-tree ordered by `Ord`, supporting fast range queries and deterministic iteration order.",
                        hint: "Ordered collection type from `std::collections`.",
                    },
                    Exercise {
                        id: "std-2-2",
                        prompt: "Why should you use `std::time::Instant` instead of `SystemTime` to measure how long a function took?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "`Instant` is monotonic and won't jump backward during NTP clock adjustments",
                                "`Instant` has nanosecond precision while `SystemTime` only counts whole seconds",
                                "`SystemTime` requires `unsafe`",
                                "`Instant` works only on Windows",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Wall-clock `SystemTime` can step backwards (NTP sync, manual changes), whereas `Instant` is guaranteed monotonic for measuring elapsed durations.",
                        hint: "Think about NTP clock sync or manual clock changes.",
                    },
                    Exercise {
                        id: "std-2-3",
                        prompt: "`PathBuf` is the owned, mutable counterpart to the borrowed `&Path` slice.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "Exact same relationship as `String` / `&str` and `Vec<T>` / `&[T]`!",
                        hint: "Analogous to `String` vs `&str`.",
                    },
                ],
            },
        ],
    }
}

fn edition_guide() -> Track {
    Track {
        id: "edition-guide",
        pillar: Pillar::CoreDocs,
        title: "Edition Guide",
        short_title: "Editions",
        icon: "📅",
        source_name: "The Rust Edition Guide",
        source_url: "https://doc.rust-lang.org/edition-guide/index.html",
        description: "Understand Rust 2015, 2018, 2021, and 2024 editions — how Rust evolves boldly while keeping crates seamlessly interoperable.",
        guidebook: Guidebook {
            summary: "Editions let Rust make opt-in breaking syntax/default improvements every 3 years without splitting the ecosystem! A Rust 2024 crate can happily depend on a Rust 2015 crate.",
            key_points: &[
                "2018: `async`/`await`, no more `extern crate`, Non-Lexical Lifetimes (NLL).",
                "2021: disjoint closure field captures, `IntoIterator` for arrays `[T; N]`, prelude adds `TryFrom`/`TryInto`/`FromIterator`.",
                "2024: RPIT lifetime capture rules (`use<..>`), `unsafe extern`, `unsafe_op_in_unsafe_fn` warn-by-default, `gen` reserved keyword, `std::env::set_var` is `unsafe`.",
                "Migrate automatically with `cargo fix --edition` and update `edition = \"2024\"` in `Cargo.toml`.",
                "All editions compile together into the same binary via the same `rustc`.",
            ],
            example_code: "# Cargo.toml\n[package]\nname = \"my_app\"\nversion = \"0.1.0\"\nedition = \"2024\"",
            rustup_tip: "Run `cargo fix --edition` before bumping the `edition` field in `Cargo.toml`.",
        },
        lessons: vec![
            Lesson {
                id: "ed-1",
                track_id: "edition-guide",
                title: "2015 → 2018 → 2021 → 2024",
                subtitle: "What changed & ecosystem harmony",
                concept_note: "Unlike Python 2→3, Rust editions NEVER split the ecosystem. Every crate specifies its own `edition` in `Cargo.toml`, and `rustc` compiles mixed-edition dependency trees seamlessly together!",
                concept_code: Some("// Rust 2021+: iterates by VALUE, not by &T reference!\nfor x in [1, 2, 3] {\n    let n: i32 = x;\n}"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "ed-1-1",
                        prompt: "Can a crate using `edition = \"2024\"` depend on a library written in `edition = \"2018\"`?",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "Cross-edition interoperability is the core design goal of Rust editions—all editions compile together smoothly.",
                        hint: "The compiler supports every edition simultaneously.",
                    },
                    Exercise {
                        id: "ed-1-2",
                        prompt: "Which Rust edition introduced `IntoIterator` for arrays by value and disjoint closure field captures?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["Rust 2021", "Rust 2015", "Rust 2018", "Rust 2024"],
                            correct_index: 0,
                        },
                        explanation: "Rust 2021 fixed array `.into_iter()` and let closures capture individual struct fields like `self.x` without borrowing all of `self`.",
                        hint: "Between 2018 and 2024.",
                    },
                    Exercise {
                        id: "ed-1-3",
                        prompt: "Fill in the Cargo subcommand that automatically migrates your code to a new edition.",
                        kind: ExerciseKind::FillBlank {
                            template: "cargo ___ --edition",
                            answers: &["fix"],
                            bank: &["fix", "upgrade", "migrate", "bump", "update"],
                        },
                        explanation: "`cargo fix --edition` applies edition-compatibility lint fixes automatically so upgrading is usually painless.",
                        hint: "Three letters: `f_x`.",
                    },
                ],
            },
            Lesson {
                id: "ed-2",
                track_id: "edition-guide",
                title: "Highlights of Rust 2024",
                subtitle: "unsafe_op_in_unsafe_fn, env::set_var & gen",
                concept_note: "Rust 2024 sharpened safety boundaries and future ergonomics: `unsafe` blocks are now required inside `unsafe fn` bodies, `extern` blocks must be written `unsafe extern`, and `std::env::set_var` became `unsafe` because mutating process env vars concurrently can trigger UB in C libraries!",
                concept_code: Some("// Rust 2024:\nunsafe extern \"C\" {\n    fn abs(input: i32) -> i32;\n}"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "ed-2-1",
                        prompt: "In Rust 2024, why was `std::env::set_var` marked `unsafe`?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Mutating process environment variables concurrently from multiple threads can cause data races / UB",
                                "Environment variables are encrypted on Linux",
                                "`set_var` allocates infinite memory",
                                "Only `nightly` allows environment variables",
                            ],
                            correct_index: 0,
                        },
                        explanation: "POSIX `getenv`/`setenv` are not thread-safe in general, so Rust 2024 requires callers to prove single-threaded safety in an `unsafe` block.",
                        hint: "Think about multi-threaded C libraries calling `getenv`.",
                    },
                    Exercise {
                        id: "ed-2-2",
                        prompt: "In Rust 2024, `unsafe fn` bodies automatically treat every line as an `unsafe` block without warning.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: false,
                        },
                        explanation: "Rust 2024 enables `unsafe_op_in_unsafe_fn` by default so each individual unsafe operation inside an `unsafe fn` is wrapped in an explicit `unsafe { ... }` block!",
                        hint: "Explicit unsafe blocks make auditing much easier.",
                    },
                    Exercise {
                        id: "ed-2-3",
                        prompt: "Which keyword became reserved in Rust 2024 to prepare for generator blocks?",
                        kind: ExerciseKind::FillBlank {
                            template: "let r#___ = \"cannot use bare identifier in 2024!\";",
                            answers: &["gen"],
                            bank: &["gen", "yield", "coro", "iter", "async"],
                        },
                        explanation: "`gen` is reserved in Rust 2024 (use raw identifier `r#gen` if you have a variable named `gen`).",
                        hint: "Three letters, short for generator.",
                    },
                ],
            },
        ],
    }
}

fn cargo_book() -> Track {
    Track {
        id: "cargo-book",
        pillar: Pillar::CoreDocs,
        title: "Cargo Book",
        short_title: "Cargo",
        icon: "📦",
        source_name: "The Cargo Book",
        source_url: "https://doc.rust-lang.org/cargo/index.html",
        description: "Master Rust's build system and package manager: Cargo.toml, workspaces, features, profiles, Cargo.lock, and build scripts.",
        guidebook: Guidebook {
            summary: "Cargo handles builds, dependencies, tests, docs, workspaces, benchmarks, and publishing to crates.io in one unified tool.",
            key_points: &[
                "`Cargo.toml` declares metadata/ranges; `Cargo.lock` pins exact resolved versions for reproducible builds.",
                "Commit `Cargo.lock` for binary apps (and nowadays libraries too for reproducible CI).",
                "Feature flags (`[features]`) enable optional dependencies and conditional compilation (`#[cfg(feature = \"...\")]`).",
                "Workspaces share one `Cargo.lock` and one `target/` folder across multiple crates (just like FerrisQuest itself!).",
                "`[profile.release]` tunes `opt-level`, `lto`, `strip`, and `codegen-units`.",
            ],
            example_code: "[workspace]\nresolver = \"3\"\nmembers = [\"crates/ferris-core\", \"crates/ferris-app\"]\n\n[profile.release]\nlto = \"thin\"\nstrip = true",
            rustup_tip: "This very app is a Cargo workspace with `ferris-core` and `ferris-app`!",
        },
        lessons: vec![
            Lesson {
                id: "cg-1",
                track_id: "cargo-book",
                title: "Manifests, Lockfiles & Workspaces",
                subtitle: "Cargo.toml, Cargo.lock & target/",
                concept_note: "When a project grows beyond one crate, group related crates into a Cargo **workspace**. All members share a single `target/` directory (huge compile speedup!) and one `Cargo.lock`.",
                concept_code: Some("[dependencies]\nserde = { version = \"1.0\", features = [\"derive\"] }"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "cg-1-1",
                        prompt: "Which file records the exact resolved dependency versions for reproducible builds?",
                        kind: ExerciseKind::FillBlank {
                            template: "// Keep this file tracked in git:\n___",
                            answers: &["Cargo.lock"],
                            bank: &["Cargo.lock", "Cargo.toml", "rust-toolchain", "build.rs"],
                        },
                        explanation: "`Cargo.lock` pins every direct and transitive crate version so every build uses the exact same dependency graph.",
                        hint: "Ends with `.lock`.",
                    },
                    Exercise {
                        id: "cg-1-2",
                        prompt: "What major benefit do Cargo workspaces provide?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Multiple crates share one `Cargo.lock` and one `target/` build cache",
                                "They eliminate the need for `pub` visibility",
                                "They automatically deploy executables to mobile app stores",
                                "They disable semver checking",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Workspaces keep dependencies consistent across crates and avoid recompiling shared deps separately.",
                        hint: "Think about `ferris-core` + `ferris-app`.",
                    },
                    Exercise {
                        id: "cg-1-3",
                        prompt: "In Cargo semver syntax, `\"1.2.3\"` allows compatible updates like `1.9.0` but NOT `2.0.0`.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "Bare versions in Cargo behave as caret requirements (`^1.2.3`), permitting non-breaking minor/patch upgrades `< 2.0.0`.",
                        hint: "Semantic Versioning: MAJOR.MINOR.PATCH.",
                    },
                ],
            },
            Lesson {
                id: "cg-2",
                track_id: "cargo-book",
                title: "Features & Build Profiles",
                subtitle: "Conditional features, LTO & release tuning",
                concept_note: "Features should always be **additive** (enabling a feature must never break callers who didn't ask for it). Use `[profile.release]` to optimize binary size and speed for GitHub Releases!",
                concept_code: Some("[features]\ndefault = [\"local-compiler\"]\nlocal-compiler = []\n\n[profile.release]\nopt-level = 3\nstrip = true"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "cg-2-1",
                        prompt: "Which attribute checks whether a Cargo feature is enabled in Rust code?",
                        kind: ExerciseKind::FillBlank {
                            template: "#[___(feature = \"local-compiler\")]\npub mod compiler;",
                            answers: &["cfg"],
                            bank: &["cfg", "feature", "target", "if", "when"],
                        },
                        explanation: "`#[cfg(feature = \"...\")]` conditionally compiles modules, functions, or imports only when that feature is active.",
                        hint: "Short for configuration.",
                    },
                    Exercise {
                        id: "cg-2-2",
                        prompt: "Why should Cargo features always be *additive*?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Cargo unifies features across the whole dependency graph—if two crates enable different features, both stay enabled",
                                "Cargo only permits one feature per crate",
                                "Non-additive features cannot be written in TOML",
                                "Features are stripped during release builds",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Because Cargo computes the union of enabled features, a mutually exclusive feature would break diamond dependencies!",
                        hint: "Think about feature unification.",
                    },
                    Exercise {
                        id: "cg-2-3",
                        prompt: "Which `[profile.release]` setting removes debug symbols to make GitHub Release binaries much smaller?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["strip = true", "debug = true", "incremental = true", "overflow-checks = true"],
                            correct_index: 0,
                        },
                        explanation: "`strip = true` drops symbol tables and debug info from the final executable, often cutting size in half or more.",
                        hint: "Removes symbols from the binary.",
                    },
                ],
            },
        ],
    }
}

fn rustdoc_book() -> Track {
    Track {
        id: "rustdoc-book",
        pillar: Pillar::CoreDocs,
        title: "rustdoc Book",
        short_title: "rustdoc",
        icon: "📝",
        source_name: "The rustdoc Book",
        source_url: "https://doc.rust-lang.org/rustdoc/index.html",
        description: "Generate gorgeous API docs with Markdown comments, intra-doc links, and executable doctests that NEVER go stale!",
        guidebook: Guidebook {
            summary: "`rustdoc` turns `///` and `//!` comments into searchable HTML docs AND compiles & executes code blocks inside them as real tests during `cargo test`!",
            key_points: &[
                "`///` documents the *following* item (outer doc comment).",
                "`//!` documents the *enclosing* module or crate root (inner doc comment).",
                "Standard headings: `# Examples`, `# Errors`, `# Panics`, `# Safety`.",
                "Intra-doc links like `[Option]` or ``[`Vec::push`]`` are verified by rustdoc!",
                "Prefix boilerplate lines in doctests with `# ` (hash + space) to run them while hiding them from rendered docs.",
            ],
            example_code: "/// Adds two integers together.\n///\n/// # Examples\n/// ```\n/// assert_eq!(my_crate::add(2, 3), 5);\n/// ```\npub fn add(a: i32, b: i32) -> i32 { a + b }",
            rustup_tip: "Run `cargo doc --open --no-deps` to preview your own crate's HTML docs!",
        },
        lessons: vec![
            Lesson {
                id: "rd-1",
                track_id: "rustdoc-book",
                title: "Doc Comments & Doctests",
                subtitle: "///, //!, intra-doc links & hidden lines",
                concept_note: "Rust docs aren't just comments—every triple-backtick code block inside `///` is compiled and tested automatically when you run `cargo test`! That way your examples stay trustworthy forever.",
                concept_code: Some("//! Crate-level docs live at the top of `lib.rs`.\n/// Outer docs attach to `greet`.\npub fn greet() {}"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "rd-1-1",
                        prompt: "Which doc comment style documents the enclosing crate root or module?",
                        kind: ExerciseKind::FillBlank {
                            template: "___ My awesome library crate.",
                            answers: &["//!"],
                            bank: &["//!", "///", "//", "/**"],
                        },
                        explanation: "Inner doc comments (`//!`) attach to the containing module or crate, while outer doc comments (`///`) attach to the next item.",
                        hint: "Two slashes and a bang.",
                    },
                    Exercise {
                        id: "rd-1-2",
                        prompt: "Which Cargo command builds and opens HTML documentation for only your crate (skipping dependencies)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "cargo doc --no-deps --open",
                                "cargo fmt --html",
                                "cargo test --docs-only",
                                "rustc --browse",
                            ],
                            correct_index: 0,
                        },
                        explanation: "`--no-deps` keeps doc generation fast and focused on your own crate, and `--open` launches it in your browser.",
                        hint: "Look for `--no-deps` and `--open`.",
                    },
                    Exercise {
                        id: "rd-1-3",
                        prompt: "In a library crate, code blocks inside `///` doc comments are automatically compiled and run as tests by `cargo test`.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "Doctests in library crates prevent documentation drift! (Use ` ```no_run ` if an example should compile without executing, e.g. network calls.)",
                        hint: "Known as doctests.",
                    },
                ],
            },
        ],
    }
}

fn rustc_book() -> Track {
    Track {
        id: "rustc-book",
        pillar: Pillar::CoreDocs,
        title: "rustc Book",
        short_title: "rustc",
        icon: "⚙",
        source_name: "The rustc Book",
        source_url: "https://doc.rust-lang.org/rustc/index.html",
        description: "Peek under Cargo's hood: compiler flags, lint levels, optimization flags, crate types, target triples, and conditional compilation.",
        guidebook: Guidebook {
            summary: "Cargo orchestrates `rustc` under the hood. Knowing `rustc`'s flags, lint levels (`allow`/`warn`/`deny`/`forbid`), and target triples lets you debug, optimize, and cross-compile like a pro.",
            key_points: &[
                "Direct compile: `rustc main.rs -O` (equivalent to `-C opt-level=3`).",
                "Lint levels: `allow`, `warn`, `deny` (error, overridable), `forbid` (error, cannot be overridden!).",
                "`--crate-type` outputs `bin`, `lib`, `cdylib` (for C/mobile FFI!), `staticlib`, or `proc-macro`.",
                "Target triples follow `<arch>-<vendor>-<sys>` (plus optional `-<abi>`/`-<env>`), e.g. `x86_64-pc-windows-msvc` or `aarch64-linux-android`.",
                "Use `--emit=llvm-ir` or `--emit=asm` to inspect generated machine code.",
            ],
            example_code: "#![deny(missing_docs)]\n#![forbid(unsafe_code)]\n\n#[cfg(target_os = \"windows\")]\nfn platform() -> &'static str { \"Windows\" }",
            rustup_tip: "This app's Sandbox runs real `rustc` directly on your challenges!",
        },
        lessons: vec![
            Lesson {
                id: "rc-1",
                track_id: "rustc-book",
                title: "Flags, Lints & Target Triples",
                subtitle: "deny vs forbid, cdylib & cross-compiling",
                concept_note: "Using `--crate-type=cdylib` or `staticlib` compiles a Rust crate into a C-compatible library that C, Swift, Kotlin, or Python can link directly!",
                concept_code: Some("rustc --edition 2024 -O --crate-type=bin main.rs"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "rc-1-1",
                        prompt: "Which lint attribute prevents even child modules from overriding it with `#[allow(...)]`?",
                        kind: ExerciseKind::FillBlank {
                            template: "#![___(unsafe_code)]",
                            answers: &["forbid"],
                            bank: &["forbid", "deny", "warn", "ban", "block"],
                        },
                        explanation: "`#![forbid(unsafe_code)]` is stronger than `deny`—nothing inside the crate can re-allow it.",
                        hint: "Stronger than `deny`.",
                    },
                    Exercise {
                        id: "rc-1-2",
                        prompt: "Which `--crate-type` builds a dynamic library suitable for C, Android, or Python FFI bindings?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["cdylib", "rlib", "bin", "proc-macro"],
                            correct_index: 0,
                        },
                        explanation: "`cdylib` produces a standard platform shared library (`.dll`, `.so`, `.dylib`) with C ABI compatibility.",
                        hint: "C dynamic library.",
                    },
                    Exercise {
                        id: "rc-1-3",
                        prompt: "In the target triple `x86_64-pc-windows-msvc`, what does `msvc` specify?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "The ABI / toolchain environment (Microsoft Visual C++)",
                                "The Rust edition number",
                                "The optimization level",
                                "The package version",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Target triples encode CPU architecture (`x86_64`), vendor (`pc`), OS (`windows`), and ABI/environment (`msvc`).",
                        hint: "Architecture-Vendor-OS-ABI.",
                    },
                ],
            },
        ],
    }
}

fn error_index() -> Track {
    Track {
        id: "error-index",
        pillar: Pillar::CoreDocs,
        title: "Compiler Error Index",
        short_title: "Error Codes",
        icon: "🩺",
        source_name: "Rust Compiler Error Index",
        source_url: "https://doc.rust-lang.org/error-index.html",
        description: "Turn scary `rustc` error codes into superpowers! Diagnose E0382, E0499, E0502, E0597, E0515, E0277, and E0282 on sight.",
        guidebook: Guidebook {
            summary: "Every numbered compiler error has a built-in textbook explanation! Run `rustc --explain E0382` right in your terminal anytime.",
            key_points: &[
                "`E0382`: borrow of moved value — borrow, clone, or restructure ownership.",
                "`E0499` / `E0502`: two `&mut` borrows or mixing `&` and `&mut` at the same time — shorten borrow scopes.",
                "`E0597`: borrowed value does not live long enough — value is dropped while reference is still in use.",
                "`E0515`: cannot return reference to local variable — return owned `T` instead of `&T`.",
                "`E0277`: trait bound not satisfied — implement/derive the trait or adjust bounds.",
                "`E0282`: type annotations needed — add a type or turbofish `::<T>`.",
            ],
            example_code: "$ rustc --explain E0502\n# Prints full examples & fixes offline!",
            rustup_tip: "Memorize `rustc --explain <CODE>` — it works 100% offline!",
        },
        lessons: vec![
            Lesson {
                id: "ei-1",
                track_id: "error-index",
                title: "Borrow & Lifetime Errors",
                subtitle: "E0502, E0499, E0597 & E0515",
                concept_note: "Once you recognize the top 4 borrow-checker error codes, fighting the borrow checker turns into a 5-second reflex!",
                concept_code: Some("// E0515: local `s` drops when function exits!\nfn bad() -> &str {\n    let s = String::from(\"hi\");\n    &s // ERROR! Return `String` instead.\n}"),
                xp_reward: 40,
                gem_reward: 18,
                exercises: vec![
                    Exercise {
                        id: "ei-1-1",
                        prompt: "Diagnose E0502: immutable and mutable borrow conflict.",
                        kind: ExerciseKind::ErrorDiagnosis {
                            error_code: "E0502",
                            diagnostic: "error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable\n  --> src/main.rs:3:5\n   |\n2  | let first = &v[0];\n   |              - immutable borrow occurs here\n3  | v.push(4);\n   | ^^^^^^^^^ mutable borrow occurs here\n4  | println!(\"{first}\");\n   |            ------- immutable borrow later used here",
                            options: &[
                                "Copy/use `first` *before* calling `v.push(4)` so the immutable borrow ends first",
                                "Wrap `v` in `Box::new`",
                                "Rename `first` to `_first`",
                                "Use `v.insert(0, 4)` instead of `push`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "If `v.push(4)` reallocates the vector's buffer, `first` would dangle! Finishing with `first` before mutating prevents a real use-after-free bug.",
                        hint: "Look at Non-Lexical Lifetimes: when is `first` last used?",
                    },
                    Exercise {
                        id: "ei-1-2",
                        prompt: "Diagnose E0515: returning a reference to a local variable.",
                        kind: ExerciseKind::ErrorDiagnosis {
                            error_code: "E0515",
                            diagnostic: "error[E0515]: cannot return reference to local variable `s`\n  --> src/main.rs:3:5\n   |\n3  |     &s\n   |     ^^ returns a reference to data owned by the current function",
                            options: &[
                                "Return the owned `String` instead of `&str`",
                                "Add a lifetime parameter `'a` to `fn make<'a>() -> &'a str`",
                                "Make `s` mutable with `let mut s`",
                                "Wrap the return line in `unsafe`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "`s` is dropped at the closing brace of the function, so returning `&s` would create a dangling pointer. Return owned `String` instead!",
                        hint: "Transfer ownership out of the function.",
                    },
                    Exercise {
                        id: "ei-1-3",
                        prompt: "Which command prints the built-in offline explanation for error code `E0382`?",
                        kind: ExerciseKind::FillBlank {
                            template: "rustc ___ E0382",
                            answers: &["--explain"],
                            bank: &["--explain", "--help", "--error", "--doc", "--info"],
                        },
                        explanation: "`rustc --explain <code>` displays a full interactive textbook page for any compiler error code directly in your terminal.",
                        hint: "Double-dash flag meaning describe/explain.",
                    },
                ],
            },
            Lesson {
                id: "ei-2",
                track_id: "error-index",
                title: "Trait & Inference Errors",
                subtitle: "E0277, E0282, E0433 & E0425",
                concept_note: "Not all errors are borrows! `E0277` tells you a trait isn't implemented (often solved with `#[derive(...)]`), and `E0282` asks for a type annotation when inference has multiple valid choices.",
                concept_code: Some("// E0282 fix using turbofish:\nlet nums = \"1,2,3\".split(',').map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>();"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "ei-2-1",
                        prompt: "Diagnose E0277 when printing a custom struct with `{:?}`.",
                        kind: ExerciseKind::ErrorDiagnosis {
                            error_code: "E0277",
                            diagnostic: "error[E0277]: `Player` doesn't implement `Debug`\n  --> src/main.rs:5:21\n   |\n5  |     println!(\"{player:?}\");\n   |               ^^^^^^^^^^ `Player` cannot be formatted using `{:?}`",
                            options: &[
                                "Add `#[derive(Debug)]` above `struct Player`",
                                "Change `{player:?}` to `{player}`",
                                "Make `player` mutable",
                                "Import `std::fmt::Error`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "`#[derive(Debug)]` implements `std::fmt::Debug` automatically if every field implements `Debug`.",
                        hint: "Notice the missing trait name in the error.",
                    },
                    Exercise {
                        id: "ei-2-2",
                        prompt: "Which error code means \"type annotations needed\" (e.g. calling `.collect()` without specifying a target collection)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("let v = (0..5).collect();"),
                            options: &["E0282", "E0382", "E0515", "E0004"],
                            correct_index: 0,
                        },
                        explanation: "`E0282` occurs when Rust knows a method is generic over its output type and needs a hint like `let v: Vec<_> = ...` or `.collect::<Vec<_>>()`.",
                        hint: "Ends in `282`.",
                    },
                    Exercise {
                        id: "ei-2-3",
                        prompt: "Which error code fires when referencing an undeclared type/module path (like forgetting `use std::collections::HashMap;`)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("let m = HashMap::new(); // forgot `use std::collections::HashMap;`"),
                            options: &["E0433", "E0382", "E0597", "E0277"],
                            correct_index: 0,
                        },
                        explanation: "`E0433` means a type or module path failed to resolve (often a missing `use` import). By contrast, `E0425` is a missing value or function name.",
                        hint: "In the 04xx name-resolution range.",
                    },
                ],
            },
        ],
    }
}
