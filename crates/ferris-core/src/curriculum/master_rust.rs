use crate::model::{Exercise, ExerciseKind, Guidebook, Lesson, Pillar, Track};

pub fn tracks() -> Vec<Track> {
    vec![the_reference(), rustonomicon(), unstable_book()]
}

fn the_reference() -> Track {
    Track {
        id: "the-reference",
        pillar: Pillar::MasterRust,
        title: "The Reference",
        short_title: "Reference",
        icon: "📜",
        source_name: "The Rust Reference",
        source_url: "https://doc.rust-lang.org/reference/index.html",
        description: "Dive deep into language semantics: drop order, orphan/coherence rules, variance, DSTs, type layout (`repr`), and temporary lifetimes.",
        guidebook: Guidebook {
            summary: "The Reference documents Rust's exact rules beyond The Book: how memory is laid out, when values drop, what traits can be implemented where, and how subtyping/variance work.",
            key_points: &[
                "Variables drop in **reverse declaration order** (LIFO) at the end of their scope; struct fields drop in **declaration order**!",
                "Coherence / Orphan Rule: you may only implement a trait for a type if *either* the trait *or* the type is local to your crate.",
                "`#[repr(C)]` gives C-compatible field order; `#[repr(transparent)]` guarantees identical ABI to its single non-ZST field.",
                "Dynamically Sized Types (DSTs) like `str`, `[T]`, and `dyn Trait` must live behind fat pointers (`&`, `Box`, `Arc`).",
                "Zero-Sized Types (ZSTs) like `()` and `struct Marker;` occupy 0 bytes!",
            ],
            example_code: "#[repr(transparent)]\npub struct UserId(pub u64); // identical ABI to u64!\n\n// ZST occupies zero bytes:\nassert_eq!(std::mem::size_of::<()>(), 0);",
            rustup_tip: "Run `rustup doc --reference` whenever you need exact grammar or drop-order semantics.",
        },
        lessons: vec![
            Lesson {
                id: "ref-1",
                track_id: "the-reference",
                title: "Drop Order, ZSTs & Layout",
                subtitle: "LIFO locals, struct fields & repr",
                concept_note: "Rust destructors are completely deterministic! Local variables drop in reverse order of declaration (just like a stack), whereas fields inside a struct or tuple drop top-to-bottom in declaration order.",
                concept_code: Some("let first = Guard(1);\nlet second = Guard(2);\n// Drops: 2, then 1!"),
                xp_reward: 45,
                gem_reward: 20,
                exercises: vec![
                    Exercise {
                        id: "ref-1-1",
                        prompt: "In what order are local variables dropped when leaving a scope?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("let a = Loud(\"A\");\nlet b = Loud(\"B\");"),
                            options: &[
                                "Reverse declaration order (`B`, then `A`)",
                                "Declaration order (`A`, then `B`)",
                                "Alphabetical order",
                                "Arbitrary order decided by LLVM",
                            ],
                            correct_index: 0,
                        },
                        explanation: "LIFO ordering guarantees later variables that borrow earlier ones are dropped first.",
                        hint: "Think of a stack frame unwinding.",
                    },
                    Exercise {
                        id: "ref-1-2",
                        prompt: "Which representation attribute guarantees a single-field newtype has the exact same memory layout and ABI as its inner field?",
                        kind: ExerciseKind::FillBlank {
                            template: "#[repr(___)]\npub struct Handle(u64);",
                            answers: &["transparent"],
                            bank: &["transparent", "C", "packed", "Rust", "inline"],
                        },
                        explanation: "`#[repr(transparent)]` is essential for safe FFI newtypes and zero-cost ABI wrappers.",
                        hint: "See-through layout wrapper.",
                    },
                    Exercise {
                        id: "ref-1-3",
                        prompt: "How many bytes does a Zero-Sized Type like `struct Marker;` occupy in memory?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("struct Marker;\nlet sz = std::mem::size_of::<Marker>();"),
                            options: &["0 bytes", "1 byte (like C++)", "8 bytes (pointer size)", "4 bytes"],
                            correct_index: 0,
                        },
                        explanation: "Unlike C++ (minimum 1 byte), Rust genuinely supports 0-byte types! `HashMap<K, ()>` is literally how `HashSet<K>` is implemented with zero wasted value storage.",
                        hint: "ZST literally stands for Zero-Sized Type.",
                    },
                ],
            },
            Lesson {
                id: "ref-2",
                track_id: "the-reference",
                title: "Coherence, Orphan Rule & DSTs",
                subtitle: "Trait impls & fat pointers",
                concept_note: "Why can't you `impl Display for Vec<i32>` in your own crate? Because of the **orphan rule**: it prevents two crates from defining conflicting trait implementations for the same foreign type!",
                concept_code: Some("// Newtype pattern bypasses the orphan rule cleanly:\nstruct MyVec(Vec<i32>);\nimpl std::fmt::Display for MyVec { /* ... */ }"),
                xp_reward: 45,
                gem_reward: 20,
                exercises: vec![
                    Exercise {
                        id: "ref-2-1",
                        prompt: "Why does `impl std::fmt::Display for Vec<i32>` fail to compile in your binary crate?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "The orphan rule: neither `Display` nor `Vec<i32>` is defined in your crate",
                                "`Vec<i32>` is marked `final`",
                                "`Display` can only be implemented for primitive types",
                                "Trait impls are only allowed in `lib.rs`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Coherence guarantees every trait+type pair has at most one implementation across the entire ecosystem. Wrap `Vec<i32>` in a local newtype struct to implement `Display`.",
                        hint: "Neither the trait nor the type is local.",
                    },
                    Exercise {
                        id: "ref-2-2",
                        prompt: "What two words (usize values) make up a `&dyn Trait` fat pointer on 64-bit platforms?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "A pointer to the data and a pointer to the trait's vtable",
                                "A pointer to the data and a reference count",
                                "A pointer to the data and a hash digest",
                                "Two copies of the data pointer",
                            ],
                            correct_index: 0,
                        },
                        explanation: "A trait object reference `&dyn Trait` carries 16 bytes on 64-bit targets: data pointer + vtable pointer for dynamic dispatch.",
                        hint: "Think about how dynamic dispatch finds methods at runtime.",
                    },
                    Exercise {
                        id: "ref-2-3",
                        prompt: "Can a bare `str` (without `&` or `Box`) be used directly as a local variable type on the stack in stable Rust?",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("let s: str = \"hi\";"),
                            answer: false,
                        },
                        explanation: "`str` is a Dynamically Sized Type (DST) whose size isn't known at compile time, so it must live behind an indirection like `&str`, `Box<str>`, or `Arc<str>`.",
                        hint: "All stack locals must be `Sized`.",
                    },
                ],
            },
        ],
    }
}

fn rustonomicon() -> Track {
    Track {
        id: "rustonomicon",
        pillar: Pillar::MasterRust,
        title: "The Rustonomicon",
        short_title: "Unsafe / 'nomicon",
        icon: "🔥",
        source_name: "The Rustonomicon (Dark Arts of Unsafe Rust)",
        source_url: "https://doc.rust-lang.org/nomicon/index.html",
        description: "Wield `unsafe` responsibly: raw pointers, Undefined Behavior, `MaybeUninit`, `PhantomData`, FFI, `Send`/`Sync`, and memory ordering.",
        guidebook: Guidebook {
            summary: "`unsafe` does NOT turn off the borrow checker! It unlocks exactly 5 superpowers while shifting the burden of upholding Rust's soundness invariants onto you.",
            key_points: &[
                "Classic unsafe ops: dereference raw pointers, call `unsafe fn`, access `static mut`, implement `unsafe trait`, access union fields (plus Rust 2024 `unsafe extern` & `#[unsafe(...)]` attributes).",
                "Never create a `&mut T` or `&T` to uninitialized memory—use `MaybeUninit<T>` instead!",
                "Document every unsafe block with a `// SAFETY:` comment explaining why invariants hold.",
                "`Send` (transfer across threads) & `Sync` (`&T` is `Send`) are auto-traits; raw pointers are neither `Send` nor `Sync`.",
                "Use **Miri** (`cargo +nightly miri test`) to detect Undefined Behavior dynamically!",
            ],
            example_code: "use std::mem::MaybeUninit;\n\nlet mut x: MaybeUninit<i32> = MaybeUninit::uninit();\nx.write(42);\n// SAFETY: we just initialized `x` above.\nlet x: i32 = unsafe { x.assume_init() };",
            rustup_tip: "The 'nomicon rule: minimize `unsafe` inside tiny safe wrappers with clear `// SAFETY:` proofs.",
        },
        lessons: vec![
            Lesson {
                id: "nom-1",
                track_id: "rustonomicon",
                title: "The 5 Unsafe Superpowers",
                subtitle: "What unsafe unlocks (and what it doesn't!)",
                concept_note: "Myth-buster: `unsafe { ... }` does **NOT** disable the borrow checker or lifetime checks! It enables the 5 classic unsafe capabilities (plus Rust 2024 `unsafe extern` and `#[unsafe(...)]` attributes) while asking you to prove no Undefined Behavior can occur.",
                concept_code: Some("let x = 5;\nlet r: *const i32 = &x; // creating raw ptr is SAFE!\n// SAFETY: `x` is alive and aligned right here.\nlet val = unsafe { *r };"),
                xp_reward: 45,
                gem_reward: 20,
                exercises: vec![
                    Exercise {
                        id: "nom-1-1",
                        prompt: "Does writing `unsafe { ... }` disable the borrow checker inside the block?",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: false,
                        },
                        explanation: "Borrow checking, lifetimes, and type checking ALL remain active inside `unsafe` blocks! It only enables the 5 specific unsafe capabilities.",
                        hint: "Common Rust myth #1!",
                    },
                    Exercise {
                        id: "nom-1-2",
                        prompt: "Which of these is actually SAFE (does NOT require an `unsafe` block)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Creating a raw pointer (`let p: *const i32 = &x;`)",
                                "Dereferencing a raw pointer (`*p`)",
                                "Calling an `extern \"C\"` function (not marked `safe`)",
                                "Reading a `static mut` variable",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Merely creating a raw pointer cannot cause Undefined Behavior—only *dereferencing* it requires `unsafe`.",
                        hint: "Can holding an address cause UB on its own?",
                    },
                    Exercise {
                        id: "nom-1-3",
                        prompt: "Which type in `core::mem` safely holds possibly-uninitialized bytes without causing instant UB?",
                        kind: ExerciseKind::FillBlank {
                            template: "use core::mem::___;\nlet mut slot = ___::<u64>::uninit();",
                            answers: &["MaybeUninit"],
                            bank: &["MaybeUninit", "Option", "Uninit", "RawBytes", "Zeroed"],
                        },
                        explanation: "Creating a `bool` or reference with uninitialized memory is instant UB; `MaybeUninit<T>` tells the compiler the bytes may not be valid `T` yet.",
                        hint: "Two words: Maybe + Uninit.",
                    },
                ],
            },
            Lesson {
                id: "nom-2",
                track_id: "rustonomicon",
                title: "FFI, PhantomData & Atomics",
                subtitle: "Ordering, variance & extern \"C\"",
                concept_note: "When interfacing with C (`extern \"C\"`), wrapping raw pointers, or writing lock-free atomics, Rust's `Ordering` (`Relaxed`, `Acquire`, `Release`, `SeqCst`) and `PhantomData<T>` let you express low-level contracts precisely.",
                concept_code: Some("use std::sync::atomic::{AtomicBool, Ordering};\nlet ready = AtomicBool::new(false);\nready.store(true, Ordering::Release);"),
                xp_reward: 50,
                gem_reward: 25,
                exercises: vec![
                    Exercise {
                        id: "nom-2-1",
                        prompt: "Which atomic `Ordering` pair is standard for publishing data from one thread so another thread sees the writes?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "`Release` on store, `Acquire` on load",
                                "`Relaxed` on both store and load",
                                "`Acquire` on store, `Release` on load",
                                "Atomics don't require ordering in Rust",
                            ],
                            correct_index: 0,
                        },
                        explanation: "A `Release` store synchronizes-with an `Acquire` load of the same value, guaranteeing all prior writes become visible to the loading thread.",
                        hint: "Producer releases; consumer acquires.",
                    },
                    Exercise {
                        id: "nom-2-2",
                        prompt: "What is the runtime memory size of `PhantomData<String>` inside a struct?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["0 bytes (it is a ZST)", "24 bytes (size of `String`)", "8 bytes (a pointer)", "1 byte"],
                            correct_index: 0,
                        },
                        explanation: "`PhantomData<T>` teaches the compiler about variance, lifetimes, and drop-check ownership with literally zero runtime size!",
                        hint: "It's purely a compile-time marker.",
                    },
                    Exercise {
                        id: "nom-2-3",
                        prompt: "Fill in the nightly tool that interprets Rust MIR to detect Undefined Behavior, dangling pointers, and aliasing violations.",
                        kind: ExerciseKind::FillBlank {
                            template: "cargo +nightly ___ test",
                            answers: &["miri"],
                            bank: &["miri", "clippy", "rustfmt", "asan", "lldb"],
                        },
                        explanation: "Miri is Rust's official UB detector and interpreter for testing `unsafe` code against Stacked/Tree Borrows.",
                        hint: "Four letters, named after MIR Interpreter.",
                    },
                ],
            },
        ],
    }
}

fn unstable_book() -> Track {
    Track {
        id: "unstable-book",
        pillar: Pillar::MasterRust,
        title: "The Unstable Book",
        short_title: "Unstable / Nightly",
        icon: "✨",
        source_name: "The Unstable Book (Nightly Rust)",
        source_url: "https://doc.rust-lang.org/nightly/unstable-book/index.html",
        description: "Explore nightly Rust responsibly: `#![feature(...)]` gates, release channels, stabilization lifecycle, and bleeding-edge APIs.",
        guidebook: Guidebook {
            summary: "Rust ships new releases every 6 weeks across three channels: **Nightly** (daily builds with unstable `#![feature(...)]` gates), **Beta** (release candidate), and **Stable** (rock-solid production).",
            key_points: &[
                "Install nightly via `rustup toolchain install nightly` and invoke with `cargo +nightly test`.",
                "Unstable features require opting in at the crate root: `#![feature(feature_name)]`.",
                "Feature gates are split into *language features* and *library features*, each linked to a GitHub tracking issue.",
                "Once a feature stabilizes via RFC + FCP, it moves into Stable and the `#![feature(...)]` gate becomes unnecessary.",
                "Never rely on `RUSTC_BOOTSTRAP=1` in published crates—it breaks stability guarantees!",
            ],
            example_code: "// Requires nightly toolchain:\n#![feature(try_blocks)]\n\nfn parse_pair(a: &str, b: &str) -> Result<(i32, i32), std::num::ParseIntError> {\n    try { (a.parse()?, b.parse()?) }\n}",
            rustup_tip: "You can test nightly on one command without switching default: `cargo +nightly check`.",
        },
        lessons: vec![
            Lesson {
                id: "ub-1",
                track_id: "unstable-book",
                title: "Channels & Feature Gates",
                subtitle: "Nightly, Beta, Stable & #![feature(...)]",
                concept_note: "Rust's 6-week train model lets you experiment with tomorrow's features on `nightly` today without sacrificing `stable` reliability for production apps!",
                concept_code: Some("// Crate root opt-in on nightly:\n#![feature(allocator_api)]\n#![feature(never_type)]"),
                xp_reward: 40,
                gem_reward: 18,
                exercises: vec![
                    Exercise {
                        id: "ub-1-1",
                        prompt: "How do you run `cargo test` using the nightly toolchain without changing your system default?",
                        kind: ExerciseKind::FillBlank {
                            template: "cargo ___ test",
                            answers: &["+nightly"],
                            bank: &["+nightly", "--nightly", "-N", "nightly", "--unstable"],
                        },
                        explanation: "`rustup` proxies recognize `+toolchain` as the first argument to override the active compiler channel for a single command.",
                        hint: "Starts with a plus sign `+`.",
                    },
                    Exercise {
                        id: "ub-1-2",
                        prompt: "Which crate-level attribute enables an unstable language or library feature on nightly Rust?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "#![feature(name)]",
                                "#[experimental(name)]",
                                "#![nightly(name)]",
                                "#![unstable(name)]",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Every unstable feature in The Unstable Book documents its exact `#![feature(...)]` gate name and tracking issue number.",
                        hint: "Notice the inner attribute `#![...]`.",
                    },
                    Exercise {
                        id: "ub-1-3",
                        prompt: "How often does Rust publish a new stable release train?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["Every 6 weeks", "Once per year", "Every 6 months", "Daily"],
                            correct_index: 0,
                        },
                        explanation: "Rust's predictable 6-week release train ships new stable releases from Beta while Nightly receives daily changes.",
                        hint: "About a month and a half.",
                    },
                ],
            },
            Lesson {
                id: "ub-2",
                track_id: "unstable-book",
                title: "Stabilization & Bleeding-Edge Features",
                subtitle: "Tracking issues & famous nightly gates",
                concept_note: "Features in The Unstable Book aren't guaranteed to stay unchanged—they can be redesigned or even removed before stabilization. Following a feature's **tracking issue** keeps you in the loop.",
                concept_code: Some("// Example famous nightly feature gate:\n#![feature(generic_const_exprs)]"),
                xp_reward: 40,
                gem_reward: 18,
                exercises: vec![
                    Exercise {
                        id: "ub-2-1",
                        prompt: "Can an unstable `#![feature(...)]` API change or be removed without a major SemVer bump on nightly?",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "Stability guarantees only apply to Stable Rust; nightly features intentionally iterate until consensus is reached for stabilization.",
                        hint: "That's why they are gated behind `#![feature(...)]`!",
                    },
                    Exercise {
                        id: "ub-2-2",
                        prompt: "Order Rust's three release channels from newest/experimental to most stable.",
                        kind: ExerciseKind::TokenOrder {
                            instruction: "Order newest → most stable:",
                            tokens: &["Stable", "Nightly", "Beta"],
                            correct_order: &[1, 2, 0],
                            join_with: " → ",
                        },
                        explanation: "Changes land in Nightly, get promoted to Beta for 6 weeks of testing, and finally ship as Stable!",
                        hint: "Daily → candidate → production.",
                    },
                    Exercise {
                        id: "ub-2-3",
                        prompt: "Why should published crates on crates.io generally avoid requiring `RUSTC_BOOTSTRAP=1`?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "It abuses an internal compiler escape hatch to use unstable features on stable, risking sudden breakage",
                                "It makes binaries run 10x slower",
                                "It disables `#[test]` functions",
                                "It converts Rust into Python",
                            ],
                            correct_index: 0,
                        },
                        explanation: "`RUSTC_BOOTSTRAP=1` exists for bootstrapping the Rust compiler itself. Relying on it breaks Rust's promise that upgrading stable won't break your build.",
                        hint: "Think about forward compatibility.",
                    },
                ],
            },
        ],
    }
}
