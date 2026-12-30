//! Deep multi-lesson expansions for every track across https://rust-lang.org/learn/.
//! Emphasizes typing drills (`CodeType` and `FillBlank`) so learners build real
//! Rust muscle memory alongside conceptual mastery.

use crate::model::{Exercise, ExerciseKind, Lesson, Track};

fn append(tracks: &mut [Track], track_id: &str, mut extra: Vec<Lesson>) {
    if let Some(t) = tracks.iter_mut().find(|t| t.id == track_id) {
        t.lessons.append(&mut extra);
    }
}

pub fn apply(tracks: &mut [Track]) {
    append(tracks, "book-foundations", book_foundations_extra());
    append(tracks, "book-ownership", book_ownership_extra());
    append(tracks, "book-collections", book_collections_extra());
    append(tracks, "book-concurrency", book_concurrency_extra());
    append(tracks, "rust-by-example", rbe_extra());
    append(tracks, "rustlings", rustlings_extra());
    append(tracks, "std-library", std_extra());
    append(tracks, "edition-guide", edition_extra());
    append(tracks, "cargo-book", cargo_extra());
    append(tracks, "rustdoc-book", rustdoc_extra());
    append(tracks, "rustc-book", rustc_extra());
    append(tracks, "error-index", error_index_extra());
    append(tracks, "cli-book", cli_extra());
    append(tracks, "embedded-book", embedded_extra());
    append(tracks, "the-reference", reference_extra());
    append(tracks, "rustonomicon", nomicon_extra());
    append(tracks, "unstable-book", unstable_extra());
}

fn book_foundations_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "bf-4",
            track_id: "book-foundations",
            title: "Shadowing & Constants Drill",
            subtitle: "const types, underscores & scope",
            concept_note: "Constants are evaluated at compile time, named in `SCREAMING_SNAKE_CASE`, and always need a type. Large numbers can use `_` separators (`100_000`) for readability.",
            concept_code: Some("const MAX_USERS: u32 = 100_000;\nlet x = 5;\nlet x = x + 1; // shadows outer x"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "bf-4-1",
                    prompt: "Type a `const` named `HOUR_SECS` of type `u32` equal to `3600`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("// declare a compile-time constant"),
                        placeholder: "const NAME: type = value;",
                        accepted: &["const HOUR_SECS: u32 = 3600;", "const HOUR_SECS: u32 = 3600", "const HOUR_SECS: u32 = 3_600;"],
                    },
                    explanation: "Every `const` declaration requires an explicit type annotation (`: u32`) and a compile-time value.",
                    hint: "Constants need `const`, an UPPER_CASE name, `: u32`, and `= 3600;`.",
                },
                Exercise {
                    id: "bf-4-2",
                    prompt: "Type the statement that shadows `raw` (a `&str`) with its `.len()`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let raw = \"hello\";\n// shadow `raw` with its byte length"),
                        placeholder: "let raw = ...;",
                        accepted: &["let raw = raw.len();", "let raw = raw.len()", "let raw: usize = raw.len();"],
                    },
                    explanation: "Re-binding with `let` lets you reuse the name with a completely different type (`usize`).",
                    hint: "Re-declare `raw` with `let` and call `.len()`.",
                },
                Exercise {
                    id: "bf-4-3",
                    prompt: "Numeric literals can contain underscores like `1_000_000` purely for human readability.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("let million: u32 = 1_000_000;"),
                        answer: true,
                    },
                    explanation: "The compiler ignores underscores inside numeric literals completely.",
                    hint: "Same idea as commas in `1,000,000`.",
                },
            ],
        },
        Lesson {
            id: "bf-5",
            track_id: "book-foundations",
            title: "Integer Overflow & Casting",
            subtitle: "Signed/unsigned, wrapping & as",
            concept_note: "In debug builds Rust panics on integer overflow; in release builds it wraps in two's complement. When you *want* explicit overflow behavior, use `.wrapping_add()`, `.saturating_add()`, or `.checked_add()`!",
            concept_code: Some("let clamped: u8 = 250u8.saturating_add(10); // 255\nlet checked: Option<u8> = 250u8.checked_add(10); // None"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "bf-5-1",
                    prompt: "Which `u8` method clamps at `255` instead of overflowing?",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let v = 250u8.___(10); // evaluates to 255"),
                        placeholder: "method name",
                        accepted: &["saturating_add", "saturating_add()", ".saturating_add", ".saturating_add()"],
                    },
                    explanation: "`saturating_add` caps at `MAX` (or `MIN` for subtraction) — ideal for counters, RGB colors, and audio!",
                    hint: "`saturating_` + `add`.",
                },
                Exercise {
                    id: "bf-5-2",
                    prompt: "Type the expression that converts `65u8` into a `char` using `as`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let letter: char = ___;"),
                        placeholder: "value as target_type",
                        accepted: &["65u8 as char"],
                    },
                    explanation: "Rust requires explicit casts with `as` for numeric-to-numeric and `u8`-to-`char` conversions.",
                    hint: "Value, keyword `as`, target type.",
                },
                Exercise {
                    id: "bf-5-3",
                    prompt: "What does `250u8.checked_add(10)` return?",
                    kind: ExerciseKind::MultipleChoice {
                        code: None,
                        options: &["None", "Some(4)", "Some(255)", "Panics immediately"],
                        correct_index: 0,
                    },
                    explanation: "`checked_*` methods return `Option<T>`: `Some(result)` if safe, or `None` if it would overflow.",
                    hint: "250 + 10 exceeds `u8::MAX` (255).",
                },
            ],
        },
        Lesson {
            id: "bf-6",
            track_id: "book-foundations",
            title: "Loops, Labels & Guessing Game",
            subtitle: "break 'outer, Ordering & rand basics",
            concept_note: "Nested loops can use loop labels (`'outer: loop { ... }`) so `break 'outer;` exits the outer loop directly. In The Book's Guessing Game, you also compare values with `std::cmp::Ordering` (`Less`, `Greater`, `Equal`)!",
            concept_code: Some("match guess.cmp(&secret) {\n    Ordering::Less => println!(\"Too small!\"),\n    Ordering::Greater => println!(\"Too big!\"),\n    Ordering::Equal => break,\n}"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "bf-6-1",
                    prompt: "Type the statement to break out of a loop labeled `'outer`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("'outer: loop {\n    loop {\n        // exit outer loop\n    }\n}"),
                        placeholder: "break '...;",
                        accepted: &["break 'outer;", "break 'outer"],
                    },
                    explanation: "Loop labels start with a single quote `'` and let `break` or `continue` target an enclosing loop.",
                    hint: "Keyword `break` followed by the labeled target.",
                },
                Exercise {
                    id: "bf-6-2",
                    prompt: "Type the enum variant from `std::cmp::Ordering` returned when `a == b`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("match a.cmp(&b) {\n    Ordering::___ => println!(\"Match!\"),\n    _ => {}\n}"),
                        placeholder: "variant name",
                        accepted: &["Equal", "Ordering::Equal"],
                    },
                    explanation: "`cmp` returns `Ordering::Less`, `Ordering::Greater`, or `Ordering::Equal`.",
                    hint: "Capital `E`.",
                },
                Exercise {
                    id: "bf-6-3",
                    prompt: "Fill in the `while` header that counts down while `n > 0`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let mut n = 3;\n___ { n -= 1; }"),
                        placeholder: "while ...",
                        accepted: &["while n > 0"],
                    },
                    explanation: "Unlike C/JS, Rust `while` conditions do not use parentheses around `n > 0`.",
                    hint: "`while` + condition without parentheses.",
                },
            ],
        },
    ]
}

fn book_ownership_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "bo-4",
            track_id: "book-ownership",
            title: "Stack, Heap & Clone vs Copy",
            subtitle: "Deep copies vs zero-cost stack bits",
            concept_note: "When you genuinely want a second independent owner of heap data like a `String` or `Vec<T>`, call `.clone()` explicitly — Rust makes expensive deep copies visible right in your code!",
            concept_code: Some("let s1 = String::from(\"hello\");\nlet s2 = s1.clone(); // explicit deep heap copy\nprintln!(\"{s1} and {s2}\");"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "bo-4-1",
                    prompt: "Type the method call on `s1` that creates a deep copy so both `s1` and `s2` remain valid.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let s1 = String::from(\"rust\");\nlet s2 = ___;"),
                        placeholder: "s1. ... ()",
                        accepted: &["s1.clone()", "s1.clone();", "String::clone(&s1)", "String::clone(&s1);"],
                    },
                    explanation: "`.clone()` duplicates heap memory explicitly, keeping both `s1` and `s2` independently owned.",
                    hint: "Five-letter method name.",
                },
                Exercise {
                    id: "bo-4-2",
                    prompt: "Can a struct containing a `String` field derive `Copy`?",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("#[derive(Copy, Clone)]\nstruct User { name: String }"),
                        answer: false,
                    },
                    explanation: "Types that own heap allocations (like `String` or `Vec<T>`) implement `Drop` and cannot be `Copy`.",
                    hint: "Two owners of one heap buffer would double-free!",
                },
                Exercise {
                    id: "bo-4-3",
                    prompt: "Type the trait name required *alongside* `Copy` whenever you write `#[derive(...)]`.",
                    kind: ExerciseKind::FillBlank {
                        template: "#[derive(Copy, ___)]\nstruct Coord { x: i32, y: i32 }",
                        answers: &["Clone"],
                        bank: &["Clone", "Debug", "Drop", "Default", "Eq"],
                    },
                    explanation: "`Clone` is a supertrait of `Copy`, so anything implementing `Copy` must also implement `Clone`.",
                    hint: "Explicit duplication trait.",
                },
            ],
        },
        Lesson {
            id: "bo-5",
            track_id: "book-ownership",
            title: "Array & String Slices",
            subtitle: "&s[..n], &[T] and non-lexical lifetimes",
            concept_note: "Slices borrow a contiguous window into a `String` (`&str`) or `Vec<T>`/`[T; N]` (`&[T]`) without copying a single byte!",
            concept_code: Some("let s = String::from(\"hello world\");\nlet hello = &s[..5];\nlet world = &s[6..];"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "bo-5-1",
                    prompt: "Type a slice expression borrowing the first 4 bytes of `word`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let word = \"ferris\";\nlet prefix = ___;"),
                        placeholder: "&word[..end]",
                        accepted: &["&word[..4]", "&word[0..4]", "&word[..=3]", "&word[0..=3]", "&word[..4];", "&word[0..4];"],
                    },
                    explanation: "`&word[..4]` borrows bytes at indices 0, 1, 2, 3 (`\"ferr\"`).",
                    hint: "Ampersand + `word` + range up to 4.",
                },
                Exercise {
                    id: "bo-5-2",
                    prompt: "Type the idiomatic slice parameter type for a function that reads any list of `i32`s (`Vec<i32>` or `[i32; N]`).",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn sum(nums: ___) -> i32 { nums.iter().sum() }"),
                        placeholder: "slice type",
                        accepted: &["&[i32]"],
                    },
                    explanation: "`&[i32]` accepts both `&vec` and `&array` via deref coercion — no allocations needed.",
                    hint: "Borrowed slice syntax.",
                },
                Exercise {
                    id: "bo-5-3",
                    prompt: "Slicing a UTF-8 `String` in the middle of a multi-byte emoji like `\"🦀\"` panics at runtime.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("let crab = \"🦀\";\nlet _bad = &crab[0..1];"),
                        answer: true,
                    },
                    explanation: "Rust enforces valid UTF-8 boundaries for every `&str`. Slicing inside a 4-byte character panics safely instead of corrupting text.",
                    hint: "A `🦀` emoji is 4 bytes wide.",
                },
            ],
        },
        Lesson {
            id: "bo-6",
            track_id: "book-ownership",
            title: "Modules, pub & use Paths",
            subtitle: "super, crate::, pub(crate) & re-exports",
            concept_note: "Organize growing projects with `mod`, control visibility with `pub` or `pub(crate)`, and shorten repeated paths with `use`!",
            concept_code: Some("use crate::net::http;\npub(crate) fn helper() {}\npub use self::models::User;"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "bo-6-1",
                    prompt: "Type the keyword that refers to the *parent* module inside a relative path.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("mod child {\n    fn go() { ___::parent_fn(); }\n}"),
                        placeholder: "keyword",
                        accepted: &["super"],
                    },
                    explanation: "`super` walks up one level in the module tree, like `..` in filesystem paths.",
                    hint: "Five letters; opposite of `sub`.",
                },
                Exercise {
                    id: "bo-6-2",
                    prompt: "Type the visibility modifier that exposes an item anywhere inside your *own* crate, while hiding it from external users.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("___ fn internal_helper() {}"),
                        placeholder: "pub(...)",
                        accepted: &["pub(crate)"],
                    },
                    explanation: "`pub(crate)` is awesome for sharing internal helpers across modules without locking them into your public API.",
                    hint: "`pub` restricted to `crate`.",
                },
                Exercise {
                    id: "bo-6-3",
                    prompt: "Type a `use` statement that brings `HashMap` into scope from `std::collections`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("// import HashMap"),
                        placeholder: "use std::collections::...;",
                        accepted: &["use std::collections::HashMap;", "use std::collections::HashMap"],
                    },
                    explanation: "Bringing types into scope with `use` keeps signatures crisp and readable.",
                    hint: "Path separated by `::`.",
                },
            ],
        },
    ]
}

fn book_collections_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "bc-4",
            track_id: "book-collections",
            title: "UTF-8 Strings & Characters",
            subtitle: "push_str, format!, .chars() & .bytes()",
            concept_note: "Rust `String`s are guaranteed valid UTF-8, which is why you can't index them directly with `s[0]`. Iterate explicitly with `.chars()` for Unicode characters or `.bytes()` for raw bytes!",
            concept_code: Some("let mut s = String::from(\"hi\");\ns.push_str(\" there\");\nlet combined = format!(\"{s}!\");"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "bc-4-1",
                    prompt: "Type the method on `String` that iterates over Unicode scalar characters (`char`).",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("for ch in \"नमस्ते\".___ { println!(\"{ch}\"); }"),
                        placeholder: "method call",
                        accepted: &["chars", "chars()", ".chars", ".chars()"],
                    },
                    explanation: "`.chars()` decodes UTF-8 into `char` items; `.bytes()` iterates raw `u8` bytes.",
                    hint: "Plural of `char` plus `()`.",
                },
                Exercise {
                    id: "bc-4-2",
                    prompt: "Type the macro that builds an owned `String` without printing to the screen.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let msg: String = ___(\"{a}-{b}\");"),
                        placeholder: "macro!",
                        accepted: &["format!"],
                    },
                    explanation: "`format!` works identically to `println!` but returns a `String` instead of writing to stdout.",
                    hint: "Ends with `!`.",
                },
                Exercise {
                    id: "bc-4-3",
                    prompt: "Does Rust allow indexing a `String` directly with `s[0]`?",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("let s = String::from(\"hello\");\nlet c = s[0];"),
                        answer: false,
                    },
                    explanation: "Because UTF-8 characters can be 1–4 bytes long, `s[0]` would be ambiguous and potentially O(n), so Rust disallows it.",
                    hint: "Think about multi-byte characters.",
                },
            ],
        },
        Lesson {
            id: "bc-5",
            track_id: "book-collections",
            title: "Traits, Bounds & where Clauses",
            subtitle: "impl Trait, default methods & clean bounds",
            concept_note: "Traits define shared behavior across types. When generic signatures get long, move bounds into a `where` clause so the function signature stays easy to scan!",
            concept_code: Some("fn print_pair<T, U>(a: &T, b: &U)\nwhere\n    T: std::fmt::Display,\n    U: std::fmt::Debug,\n{\n    println!(\"{a} / {b:?}\");\n}"),
            xp_reward: 40,
            gem_reward: 18,
            exercises: vec![
                Exercise {
                    id: "bc-5-1",
                    prompt: "Type the keyword used after a function signature to list complex trait bounds cleanly on new lines.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn run<T>(item: T)\n___\n    T: Clone + Send,"),
                        placeholder: "keyword",
                        accepted: &["where"],
                    },
                    explanation: "`where` clauses improve readability dramatically when a function has multiple generic parameters and bounds.",
                    hint: "Five letters, starts with `w`.",
                },
                Exercise {
                    id: "bc-5-2",
                    prompt: "Type the trait-bound syntax for a parameter accepting anything implementing `Display` without naming a generic `<T>`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn show(x: &___) { println!(\"{x}\"); }"),
                        placeholder: "impl <Trait>",
                        accepted: &["impl Display", "impl std::fmt::Display", "impl fmt::Display", "impl core::fmt::Display"],
                    },
                    explanation: "`impl Trait` in argument position is concise syntax sugar for a generic type parameter.",
                    hint: "Keyword `impl` + trait name.",
                },
                Exercise {
                    id: "bc-5-3",
                    prompt: "Traits can provide default method implementations that conforming types may use or override.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("trait Greet {\n    fn hi(&self) { println!(\"hello\"); }\n}"),
                        answer: true,
                    },
                    explanation: "Default methods keep trait impls concise (just like `Iterator` only requiring `next()` to unlock 70+ adapter methods!).",
                    hint: "Think of `Iterator`.",
                },
            ],
        },
        Lesson {
            id: "bc-6",
            track_id: "book-collections",
            title: "Struct Lifetimes & 'static",
            subtitle: "Borrowed struct fields & string literals",
            concept_note: "Whenever a struct holds a reference field, it needs a lifetime parameter so the struct cannot outlive the borrowed data. String literals like `\"hello\"` live for the entire program (`'static`).",
            concept_code: Some("struct Excerpt<'a> {\n    part: &'a str,\n}\nlet s: &'static str = \"forever!\";"),
            xp_reward: 40,
            gem_reward: 18,
            exercises: vec![
                Exercise {
                    id: "bc-6-1",
                    prompt: "Type the built-in lifetime for references valid for the entire duration of the program.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("const TITLE: &___ str = \"FerrisQuest\";"),
                        placeholder: "'...",
                        accepted: &["'static"],
                    },
                    explanation: "`'static` data (such as string literals baked into the binary) never becomes dangling.",
                    hint: "Single quote + `static`.",
                },
                Exercise {
                    id: "bc-6-2",
                    prompt: "Type the lifetime parameter list on `struct Slice<'a>` holding `data: &'a str`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("struct Slice___ { data: &'a str }"),
                        placeholder: "<lifetime>",
                        accepted: &["<'a>"],
                    },
                    explanation: "Declaring `<'a>` on the struct promises that an instance of `Slice` cannot outlive the `&str` it borrows.",
                    hint: "Angle brackets around `'a`.",
                },
                Exercise {
                    id: "bc-6-3",
                    prompt: "Under Rust's lifetime elision rules, `fn first(s: &str) -> &str` compiles without explicit `'a`.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("fn first(s: &str) -> &str { &s[..1] }"),
                        answer: true,
                    },
                    explanation: "With a single input reference, the compiler automatically assigns its lifetime to the output reference.",
                    hint: "One input borrow → unambiguous output borrow.",
                },
            ],
        },
    ]
}

fn book_concurrency_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "bp-4",
            track_id: "book-concurrency",
            title: "Box, Rc & RefCell Deep Dive",
            subtitle: "Heap recursion & interior mutability",
            concept_note: "Recursive types like a linked list have infinite size unless wrapped in `Box<T>`. When a single-threaded graph needs shared ownership *and* mutation, pair `Rc<T>` with `RefCell<T>`!",
            concept_code: Some("enum List {\n    Cons(i32, Box<List>),\n    Nil,\n}"),
            xp_reward: 40,
            gem_reward: 18,
            exercises: vec![
                Exercise {
                    id: "bp-4-1",
                    prompt: "Type the smart pointer that puts a recursive enum variant on the heap with single ownership.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("enum Node { Leaf(i32), Branch(___<Node>, ___<Node>) }"),
                        placeholder: "pointer type",
                        accepted: &["Box"],
                    },
                    explanation: "`Box<Node>` has a fixed pointer size so `rustc` can compute `Node`'s layout.",
                    hint: "Three letters, capital `B`.",
                },
                Exercise {
                    id: "bp-4-2",
                    prompt: "What happens if you hold two overlapping `borrow_mut()` guards from a `RefCell<T>` at runtime?",
                    kind: ExerciseKind::MultipleChoice {
                        code: None,
                        options: &[
                            "It panics at runtime (borrow rules checked dynamically)",
                            "It silently allows a data race",
                            "It refuses to compile",
                            "It upgrades automatically to a `Mutex`",
                        ],
                        correct_index: 0,
                    },
                    explanation: "`RefCell<T>` moves Rust's borrowing check from compile time to runtime — violating it panics safely rather than causing UB.",
                    hint: "Compile-time vs runtime borrow checking.",
                },
            ],
        },
        Lesson {
            id: "bp-5",
            track_id: "book-concurrency",
            title: "Channels & Message Passing",
            subtitle: "mpsc::channel, Sender & Receiver",
            concept_note: "Instead of sharing memory, pass ownership through a channel! `mpsc` stands for **Multiple Producer, Single Consumer** — clone `tx` to send from many threads to one receiver.",
            concept_code: Some("let (tx, rx) = std::sync::mpsc::channel();\nstd::thread::spawn(move || { tx.send(42).unwrap(); });\nlet val = rx.recv().unwrap();"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "bp-5-1",
                    prompt: "Type the standard library module path for multi-producer single-consumer channels.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("use std::sync::___;"),
                        placeholder: "four letters",
                        accepted: &["mpsc"],
                    },
                    explanation: "`std::sync::mpsc::channel()` returns a `(Sender<T>, Receiver<T>)` pair.",
                    hint: "Multiple Producer, Single Consumer.",
                },
                Exercise {
                    id: "bp-5-2",
                    prompt: "Type the method on `rx` that blocks until a message arrives (returning `Result`).",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let msg = rx.___().unwrap();"),
                        placeholder: "method name",
                        accepted: &["recv", "recv()", ".recv", ".recv()"],
                    },
                    explanation: "`rx.recv()` waits for the next message; `rx.try_recv()` checks immediately without blocking.",
                    hint: "Four-letter abbreviation of receive.",
                },
            ],
        },
    ]
}

fn rbe_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "rbe-4",
            track_id: "rust-by-example",
            title: "Custom Types: Unit, Tuple & Enum",
            subtitle: "Newtypes, C-like enums & discriminants",
            concept_note: "Tuple structs like `struct Meters(f64);` give strong type safety at zero runtime cost (the **newtype** pattern). Unit structs `struct Marker;` take 0 bytes!",
            concept_code: Some("struct Meters(f64);\nstruct Seconds(f64);\nenum Status { Ok = 200, NotFound = 404 }"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "rbe-4-1",
                    prompt: "Type a single-field tuple struct named `UserId` wrapping `u64`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("// newtype wrapper for u64"),
                        placeholder: "tuple struct declaration",
                        accepted: &["struct UserId(u64);", "struct UserId(u64)", "pub struct UserId(u64);", "pub struct UserId(pub u64);", "struct UserId(pub u64);"],
                    },
                    explanation: "Wrapping primitive IDs in distinct tuple structs prevents accidentally swapping a `UserId` with an `OrderId`!",
                    hint: "Use `struct Name(InnerType);`.",
                },
                Exercise {
                    id: "rbe-4-2",
                    prompt: "A unit struct (`struct Marker;`) has zero fields and takes 0 bytes in memory.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("struct Marker;"),
                        answer: true,
                    },
                    explanation: "Unit structs are great for type-state markers and generic tags with zero runtime overhead.",
                    hint: "ZST = Zero-Sized Type.",
                },
            ],
        },
        Lesson {
            id: "rbe-5",
            track_id: "rust-by-example",
            title: "Attributes & Dead Code Lints",
            subtitle: "#[allow], #[cfg] & conditional compilation",
            concept_note: "Attributes (`#[...]`) attach metadata to items or crates (`#![...]`). Use `#[cfg(target_os = \"linux\")]` to compile platform-specific code cleanly.",
            concept_code: Some("#[cfg(target_os = \"windows\")]\nfn sep() -> char { '\\\\' }\n#[allow(dead_code)]\nfn future_feature() {}"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "rbe-5-1",
                    prompt: "Type the attribute that silences unused-function warnings for a single item.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("___\nfn helper_for_later() {}"),
                        placeholder: "#[allow(...)]",
                        accepted: &["#[allow(dead_code)]"],
                    },
                    explanation: "`#[allow(dead_code)]` suppresses the warning on just that item without hiding warnings elsewhere.",
                    hint: "`allow` + `dead_code`.",
                },
                Exercise {
                    id: "rbe-5-2",
                    prompt: "Outer attributes use `#[...]` while inner (crate/module-wide) attributes use `#![...]`.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: None,
                        answer: true,
                    },
                    explanation: "Notice the `!` — `#![no_std]` applies to the whole crate, whereas `#[test]` applies only to the next function.",
                    hint: "Same `!` convention as `//!` doc comments.",
                },
            ],
        },
    ]
}

fn rustlings_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "rl-3",
            track_id: "rustlings",
            title: "Fix-It: Functions & Returns",
            subtitle: "Typing real Rustlings-style repairs",
            concept_note: "Classic Rustlings drill: spot missing parameter types, missing return arrows, or stray semicolons and type the exact fix!",
            concept_code: Some("fn add_one(num: i32) -> i32 {\n    num + 1\n}"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "rl-3-1",
                    prompt: "Type the corrected body line so `is_even(n: i32) -> bool` compiles and returns a boolean.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn is_even(n: i32) -> bool {\n    n % 2 == 0;\n}"),
                        placeholder: "remove the bug!",
                        accepted: &["n % 2 == 0", "return n % 2 == 0", "return n % 2 == 0;"],
                    },
                    explanation: "Removing the trailing semicolon turns the statement into a return expression of type `bool`.",
                    hint: "Watch the semicolon at the end.",
                },
                Exercise {
                    id: "rl-3-2",
                    prompt: "Type the missing return type signature for `fn sale_price(price: i32) ___` returning an `i32`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn sale_price(price: i32) ___ {\n    price - 3\n}"),
                        placeholder: "arrow + type",
                        accepted: &["-> i32"],
                    },
                    explanation: "Unlike local `let` bindings, function signatures must always declare parameter and return types.",
                    hint: "Arrow + `i32`.",
                },
            ],
        },
        Lesson {
            id: "rl-4",
            track_id: "rustlings",
            title: "Fix-It: Options & Results",
            subtitle: "Matching Some/None and propagating Err",
            concept_note: "When a function returns `Option<T>` or `Result<T, E>`, unwrap safely with `match`, `if let`, `unwrap_or`, or `?` — never leave unhandled variants!",
            concept_code: Some("let value = maybe_count.unwrap_or(0);"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "rl-4-1",
                    prompt: "Type the method that unwraps `Option<i32>` or falls back to `0` if it is `None`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let count = maybe_count.___(0);"),
                        placeholder: "method name",
                        accepted: &["unwrap_or", "unwrap_or()", ".unwrap_or", ".unwrap_or()"],
                    },
                    explanation: "`unwrap_or(default)` is a clean, panic-free way to supply a fallback value.",
                    hint: "`unwrap_` + `or`.",
                },
                Exercise {
                    id: "rl-4-2",
                    prompt: "Type the expression returning `Err(\"empty\")` early if a `Result` helper fails.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("fn check(ok: bool) -> Result<(), &'static str> {\n    if !ok { return ___; }\n    Ok(())\n}"),
                        placeholder: "variant(\"...\")",
                        accepted: &["Err(\"empty\")", "Err(\"empty\");"],
                    },
                    explanation: "`Result` failures are wrapped in `Err(...)`, while success values use `Ok(...)`.",
                    hint: "Variant `Err` with `\"empty\"`.",
                },
            ],
        },
    ]
}

fn std_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "std-3",
            track_id: "std-library",
            title: "Files & std::fs Helpers",
            subtitle: "read_to_string, write & Path::join",
            concept_note: "For everyday small files, `std::fs::read_to_string` and `std::fs::write` handle opening, reading/writing, and closing automatically in a single call!",
            concept_code: Some("use std::fs;\nlet text = fs::read_to_string(\"notes.txt\")?;\nfs::write(\"copy.txt\", text)?;"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "std-3-1",
                    prompt: "Type the `std::fs` function that reads an entire UTF-8 file directly into a `String`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let content = std::fs::___(\"config.toml\")?;"),
                        placeholder: "function name",
                        accepted: &["read_to_string", "read_to_string()"],
                    },
                    explanation: "`read_to_string` returns `io::Result<String>` and closes the file descriptor automatically via `Drop`.",
                    hint: "`read_to_` + `string`.",
                },
                Exercise {
                    id: "std-3-2",
                    prompt: "Type the method on `Path` that joins a filename safely across Windows (`\\`) and Unix (`/`).",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let full = base_dir.___(\"save.json\");"),
                        placeholder: "method name",
                        accepted: &["join", "join()", ".join", ".join()"],
                    },
                    explanation: "`Path::join` handles OS-specific path separators automatically — never concatenate paths with `format!(\"{a}/{b}\")`!",
                    hint: "Four letters.",
                },
            ],
        },
        Lesson {
            id: "std-4",
            track_id: "std-library",
            title: "RwLock & OnceLock",
            subtitle: "Many readers & thread-safe lazy init",
            concept_note: "When data is read far more often than written, `RwLock<T>` allows unlimited concurrent readers OR one exclusive writer. `OnceLock<T>` initializes a global value safely exactly once!",
            concept_code: Some("use std::sync::OnceLock;\nstatic CONFIG: OnceLock<String> = OnceLock::new();"),
            xp_reward: 40,
            gem_reward: 18,
            exercises: vec![
                Exercise {
                    id: "std-4-1",
                    prompt: "Type the `std::sync` lock that allows multiple simultaneous readers OR one exclusive writer.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("let cache = std::sync::___::new(vec![1, 2]);"),
                        placeholder: "type name",
                        accepted: &["RwLock"],
                    },
                    explanation: "`RwLock` mirrors Rust's borrowing rule (`&T` many OR `&mut T` one) across threads at runtime.",
                    hint: "Read-Write Lock.",
                },
                Exercise {
                    id: "std-4-2",
                    prompt: "Type the `std::sync` type for thread-safe one-time lazy initialization of a `static`.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("static TOKEN: ___<String> = ___::new();"),
                        placeholder: "type name",
                        accepted: &["OnceLock", "std::sync::OnceLock"],
                    },
                    explanation: "`OnceLock` replaces many old `lazy_static!` crate uses right in the standard library.",
                    hint: "Once + Lock.",
                },
            ],
        },
    ]
}

fn edition_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "ed-3",
        track_id: "edition-guide",
        title: "Edition Migration Typing Drill",
        subtitle: "Cargo.toml edition & modern prelude",
        concept_note: "Bumping to Rust 2024 takes just two steps: run `cargo fix --edition`, then set `edition = \"2024\"` in `Cargo.toml`.",
        concept_code: Some("[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\""),
        xp_reward: 35,
        gem_reward: 15,
        exercises: vec![
            Exercise {
                id: "ed-3-1",
                prompt: "Type the `Cargo.toml` line that selects the Rust 2024 edition.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("[package]\nname = \"my_crate\""),
                    placeholder: "edition = \"...\"",
                    accepted: &["edition = \"2024\""],
                },
                explanation: "Every crate independently chooses its edition inside `[package]`.",
                hint: "Key is `edition`, value is a quoted year string.",
            },
            Exercise {
                id: "ed-3-2",
                prompt: "In Rust 2024, `extern \"C\"` blocks must explicitly be prefixed with `unsafe`.",
                kind: ExerciseKind::TrueFalse {
                    statement_code: Some("unsafe extern \"C\" { fn puts(s: *const core::ffi::c_char) -> i32; }"),
                    answer: true,
                },
                explanation: "Declaring foreign ABI signatures incorrectly can trigger UB, so Rust 2024 requires `unsafe extern`.",
                hint: "Sharpens FFI auditing.",
            },
        ],
    }]
}

fn cargo_extra() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "cg-3",
            track_id: "cargo-book",
            title: "Build Scripts (build.rs)",
            subtitle: "Codegen, C linking & cargo::rerun-if-changed",
            concept_note: "A `build.rs` file at the crate root compiles and runs *before* your crate itself — great for generating code, embedding git versions, or linking native libraries.",
            concept_code: Some("fn main() {\n    println!(\"cargo::rerun-if-changed=build.rs\");\n}"),
            xp_reward: 35,
            gem_reward: 15,
            exercises: vec![
                Exercise {
                    id: "cg-3-1",
                    prompt: "Type the filename Cargo automatically detects and executes as a build script.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("my_crate/\n├── Cargo.toml\n├── ___\n└── src/"),
                        placeholder: "filename",
                        accepted: &["build.rs"],
                    },
                    explanation: "Placing `build.rs` next to `Cargo.toml` runs it automatically before compiling `src/`.",
                    hint: "`build` + `.rs`.",
                },
                Exercise {
                    id: "cg-3-2",
                    prompt: "Build scripts communicate directives back to Cargo by printing lines starting with `cargo::` to stdout.",
                    kind: ExerciseKind::TrueFalse {
                        statement_code: Some("println!(\"cargo::rerun-if-changed=schema.sql\");"),
                        answer: true,
                    },
                    explanation: "Cargo reads those directives from `build.rs`'s stdout (the `cargo::` syntax was stabilized replacing the older `cargo:` prefix).",
                    hint: "Cargo reads these from build.rs stdout (replacing the legacy `cargo:` prefix).",
                },
            ],
        },
        Lesson {
            id: "cg-4",
            track_id: "cargo-book",
            title: "Clippy, Fmt & Local Deps",
            subtitle: "cargo clippy, cargo fmt & path deps",
            concept_note: "Cargo integrates with the whole quality toolbox: `cargo fmt` formats code uniformly, `cargo clippy` catches subtle bugs and un-idiomatic patterns, and `path = \"...\"` links local workspace crates!",
            concept_code: Some("ferris-core = { path = \"../ferris-core\" }"),
            xp_reward: 30,
            gem_reward: 12,
            exercises: vec![
                Exercise {
                    id: "cg-4-1",
                    prompt: "Type the Cargo command that runs Rust's official linter for idiomatic advice.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("$ ___"),
                        placeholder: "cargo ...",
                        accepted: &["cargo clippy", "clippy"],
                    },
                    explanation: "`cargo clippy` suggests hundreds of real-world simplifications and bug catches beyond `rustc`.",
                    hint: "`cargo ` + famous paperclip mascot name.",
                },
                Exercise {
                    id: "cg-4-2",
                    prompt: "Type the Cargo command that auto-formats every `.rs` file in your project according to standard Rust style.",
                    kind: ExerciseKind::CodeType {
                        context_code: Some("$ ___"),
                        placeholder: "cargo ...",
                        accepted: &["cargo fmt", "fmt"],
                    },
                    explanation: "`cargo fmt` ends style debates forever so teams stay focused on logic.",
                    hint: "Short for format.",
                },
            ],
        },
    ]
}

fn rustdoc_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "rd-2",
        track_id: "rustdoc-book",
        title: "Doctest Attributes & Links",
        subtitle: "no_run, ignore, compile_fail & intra-doc links",
        concept_note: "Control how `rustdoc` tests each code block with fence annotations: `no_run` compiles without running, `ignore` skips entirely, and `compile_fail` verifies broken code actually fails to compile!",
        concept_code: Some("/// ```compile_fail\n/// let x = 5; x = 6;\n/// ```"),
        xp_reward: 35,
        gem_reward: 15,
        exercises: vec![
            Exercise {
                id: "rd-2-1",
                prompt: "Type the doctest fence tag that compiles an example without executing it (handy for network or GUI demos).",
                kind: ExerciseKind::CodeType {
                    context_code: Some("/// ```___\n/// launch_window();\n/// ```"),
                    placeholder: "tag",
                    accepted: &["no_run"],
                },
                explanation: "`no_run` guarantees your docs stay syntactically valid and type-checked even when running them needs hardware or internet.",
                hint: "`no_` + `run`.",
            },
            Exercise {
                id: "rd-2-2",
                prompt: "Type the doctest tag used to verify an intentional bad-code example fails to compile.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("/// ```___\n/// let x = 1; x = 2;\n/// ```"),
                    placeholder: "tag",
                    accepted: &["compile_fail"],
                },
                explanation: "`compile_fail` proves your safety guarantees and borrow-checker examples stay accurate across Rust upgrades.",
                hint: "`compile_` + `fail`.",
            },
        ],
    }]
}

fn rustc_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "rc-2",
        track_id: "rustc-book",
        title: "Codegen, Emit & Cross Targets",
        subtitle: "-C opt-level, --emit & rustup target add",
        concept_note: "Need to inspect assembly or LLVM IR? Pass `--emit=asm` or `--emit=llvm-ir` to `rustc`. Building for mobile or Raspberry Pi? Install its target triple via `rustup target add`!",
        concept_code: Some("rustc -C opt-level=3 --emit=llvm-ir main.rs\nrustup target add aarch64-linux-android"),
        xp_reward: 40,
        gem_reward: 18,
        exercises: vec![
            Exercise {
                id: "rc-2-1",
                prompt: "Type the `rustc` flag that sets maximum speed optimization level 3.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("rustc ___ main.rs"),
                    placeholder: "codegen flag",
                    accepted: &["-C opt-level=3", "-Copt-level=3", "-O", "--codegen opt-level=3", "--codegen=opt-level=3"],
                },
                explanation: "`-C opt-level=3` enables aggressive optimizations (and `-C opt-level=z` optimizes for tiny binary size!).",
                hint: "Use `-C` with `opt-level`, or the short `-O` alias.",
            },
            Exercise {
                id: "rc-2-2",
                prompt: "Type the `rustup` command to download compilation support for a new target triple.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("$ rustup ___ aarch64-linux-android"),
                    placeholder: "two-word subcommand",
                    accepted: &["target add"],
                },
                explanation: "`rustup target add <triple>` downloads the pre-built `core`/`std` for Android, iOS, WASM, or embedded chips.",
                hint: "First word names a compile destination; second word installs it.",
            },
        ],
    }]
}

fn error_index_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "ei-3",
        track_id: "error-index",
        title: "Error Clinic: E0499 & E0597",
        subtitle: "Double mut borrow & dangling lifetimes",
        concept_note: "Two more daily classics: **E0499** happens when two `&mut` borrows overlap; **E0597** happens when a borrowed value gets dropped while its reference is still used!",
        concept_code: Some("// E0499: two `&mut` borrows active at once!\nlet r1 = &mut s;\nlet r2 = &mut s; // ERROR if r1 is used later!"),
        xp_reward: 40,
        gem_reward: 18,
        exercises: vec![
            Exercise {
                id: "ei-3-1",
                prompt: "Type the error code for 'cannot borrow `x` as mutable more than once at a time'.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("error[___]: cannot borrow `s` as mutable more than once"),
                    placeholder: "E0...",
                    accepted: &["E0499", "e0499"],
                },
                explanation: "Finish using `r1` before creating `r2`, or split borrows into distinct fields/slices (`split_at_mut`).",
                hint: "One less than 500.",
            },
            Exercise {
                id: "ei-3-2",
                prompt: "Type the error code for 'borrowed value does not live long enough'.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("error[___]: `x` does not live long enough"),
                    placeholder: "E0...",
                    accepted: &["E0597", "e0597"],
                },
                explanation: "`E0597` triggers when a reference tries to outlive the inner scope owning the value.",
                hint: "Starts with `E059`.",
            },
            Exercise {
                id: "ei-3-3",
                prompt: "Diagnose E0597 in this short block:",
                kind: ExerciseKind::ErrorDiagnosis {
                    error_code: "E0597",
                    diagnostic: "error[E0597]: `x` does not live long enough\n  --> src/main.rs:4:13\n   |\n3  |     let x = 5;\n4  |     r = &x;\n   |         ^^ borrowed value does not live long enough\n5  | }\n   | - `x` dropped here while still borrowed",
                    options: &[
                        "Declare `x` in the outer scope so it lives at least as long as `r`",
                        "Change `let x = 5;` to `let mut x = 5;`",
                        "Cast `&x` to `f64`",
                        "Add `#[derive(Debug)]`",
                    ],
                    correct_index: 0,
                },
                explanation: "A reference `r` can never survive past the drop point of the value it points to.",
                hint: "Where does `x` get dropped?",
            },
        ],
    }]
}

fn cli_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "cli-3",
        track_id: "cli-book",
        title: "Streaming stdin & Env Vars",
        subtitle: "BufRead::lines & std::env::var",
        concept_note: "Unix-friendly CLIs read configuration from flags/env vars (`std::env::var`) and stream arbitrarily large inputs line-by-line from `stdin` without blowing up RAM!",
        concept_code: Some("use std::io::{self, BufRead};\nfor line in io::stdin().lock().lines() {\n    println!(\"{}\", line?);\n}"),
        xp_reward: 35,
        gem_reward: 15,
        exercises: vec![
            Exercise {
                id: "cli-3-1",
                prompt: "Type the `std::env` function that reads an environment variable as `Result<String, VarError>`.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("let api = std::env::___(\"API_KEY\");"),
                    placeholder: "function name",
                    accepted: &["var", "var()", "std::env::var"],
                },
                explanation: "`std::env::var(\"KEY\")` returns `Ok(val)` if set and valid UTF-8, or `Err` otherwise.",
                hint: "Three letters.",
            },
            Exercise {
                id: "cli-3-2",
                prompt: "Type the `BufRead` method that streams input line by line.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("for line in io::stdin().lock().___() { /* ... */ }"),
                    placeholder: "method name",
                    accepted: &["lines", "lines()", ".lines", ".lines()"],
                },
                explanation: "`.lines()` yields each line as `io::Result<String>` without loading the entire file into memory.",
                hint: "Five letters, plural of `line`.",
            },
        ],
    }]
}

fn embedded_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "emb-3",
        track_id: "embedded-book",
        title: "Critical Sections & heapless",
        subtitle: "Interrupt safety & fixed-capacity Vec",
        concept_note: "On microcontrollers with no heap allocator, use `heapless::Vec<T, N>` (stack-allocated, fixed max capacity!). Protect state shared between `main` and an interrupt handler (ISR) with a critical section or mutex.",
        concept_code: Some("let mut buf: heapless::Vec<u8, 16> = heapless::Vec::new();\nbuf.push(0x42).unwrap();"),
        xp_reward: 40,
        gem_reward: 18,
        exercises: vec![
            Exercise {
                id: "emb-3-1",
                prompt: "Type the `rustup` target triple commonly used for ARM Cortex-M4F microcontrollers with hardware float.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("rustup target add ___"),
                    placeholder: "<arch>-none-<abi>",
                    accepted: &["thumbv7em-none-eabihf"],
                },
                explanation: "`thumbv7em-none-eabihf` targets Cortex-M4F/M7 chips with no OS (`none`) and hard-float ABI (`eabihf`).",
                hint: "ARM Cortex-M4F/M7 hard-float bare-metal target (starts with thumbv7em-).",
            },
            Exercise {
                id: "emb-3-2",
                prompt: "Why do bare-metal `#![no_std]` apps often prefer `heapless::Vec<T, N>` over `std::vec::Vec<T>`?",
                kind: ExerciseKind::MultipleChoice {
                    code: None,
                    options: &[
                        "It stores elements inline with a fixed compile-time capacity and never needs a dynamic heap allocator",
                        "It automatically allocates in the cloud",
                        "It enables garbage collection on microcontrollers",
                        "It skips bounds checks by default",
                    ],
                    correct_index: 0,
                },
                explanation: "Avoiding dynamic heap fragmentation keeps real-time embedded firmware deterministic and rock-solid.",
                hint: "No `malloc` required.",
            },
        ],
    }]
}

fn reference_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "ref-3",
        track_id: "the-reference",
        title: "Struct Drop Order & Variance",
        subtitle: "Declaration order vs LIFO locals",
        concept_note: "Subtle Reference rule: **local variables** drop in **reverse** declaration order, whereas **struct fields** and **tuple elements** drop in **forward** (top-to-bottom) declaration order!",
        concept_code: Some("struct Pair { first: Guard, second: Guard }\n// Drops `first`, then `second`!"),
        xp_reward: 45,
        gem_reward: 20,
        exercises: vec![
            Exercise {
                id: "ref-3-1",
                prompt: "In what order are fields of a struct dropped?",
                kind: ExerciseKind::MultipleChoice {
                    code: Some("struct S { a: Loud, b: Loud }"),
                    options: &[
                        "Declaration order (`a`, then `b`)",
                        "Reverse order (`b`, then `a`)",
                        "Smallest field first",
                        "Random order",
                    ],
                    correct_index: 0,
                },
                explanation: "Locals drop LIFO (reverse order); struct/tuple fields drop FIFO (declaration order).",
                hint: "Opposite of local variables!",
            },
            Exercise {
                id: "ref-3-2",
                prompt: "Type the representation attribute that enforces C struct field ordering and ABI alignment.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("___\nstruct CPoint { x: f32, y: f32 }"),
                    placeholder: "#[repr(...)]",
                    accepted: &["#[repr(C)]"],
                },
                explanation: "`#[repr(C)]` prevents Rust from reordering fields so C, Swift, Kotlin, and Python FFI match byte-for-byte.",
                hint: "One capital letter inside `repr(...)`.",
            },
        ],
    }]
}

fn nomicon_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "nom-3",
        track_id: "rustonomicon",
        title: "SAFETY Comments & NonNull",
        subtitle: "Documenting invariants & null-pointer opt",
        concept_note: "Every `unsafe` block deserves a `// SAFETY:` proof explaining why its preconditions hold! When wrapping non-null raw pointers, prefer `core::ptr::NonNull<T>` so `Option<NonNull<T>>` stays the exact same size as one pointer (niche optimization!).",
        concept_code: Some("assert_eq!(\n    size_of::<Option<core::ptr::NonNull<u8>>>(),\n    size_of::<*mut u8>(),\n);"),
        xp_reward: 45,
        gem_reward: 20,
        exercises: vec![
            Exercise {
                id: "nom-3-1",
                prompt: "Type the standard comment prefix used across Rust codebases to justify an `unsafe` block.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("___ pointer is aligned and valid for this scope.\nunsafe { *ptr }"),
                    placeholder: "// ...:",
                    accepted: &["// SAFETY:", "// SAFETY"],
                },
                explanation: "Clippy even has an `undocumented_unsafe_blocks` lint enforcing `// SAFETY:` comments.",
                hint: "Line comment prefix + uppercase word ending with a colon.",
            },
            Exercise {
                id: "nom-3-2",
                prompt: "Type the pointer wrapper type in `core::ptr` that guarantees non-null and unlocks niche optimization in `Option`.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("use core::ptr::___;"),
                    placeholder: "type name",
                    accepted: &["NonNull"],
                },
                explanation: "`Option<NonNull<T>>` encodes `None` as the 0 address, occupying zero extra bytes!",
                hint: "Two words in CamelCase: Not + Null.",
            },
        ],
    }]
}

fn unstable_extra() -> Vec<Lesson> {
    vec![Lesson {
        id: "ub-3",
        track_id: "unstable-book",
        title: "Nightly Tooling & Feature Audit",
        subtitle: "Tracking issues & safe experimentation",
        concept_note: "Before enabling any `#![feature(...)]`, check its tracking issue in The Unstable Book to see remaining blockers, known bugs, and stabilization timeline.",
        concept_code: Some("// Always isolate nightly flags behind Cargo features\n// so stable users still build cleanly!"),
        xp_reward: 40,
        gem_reward: 18,
        exercises: vec![
            Exercise {
                id: "ub-3-1",
                prompt: "Type the `rustup` command to install the nightly compiler channel.",
                kind: ExerciseKind::CodeType {
                    context_code: Some("$ rustup ___ nightly"),
                    placeholder: "subcommand (e.g. ... install)",
                    accepted: &["toolchain install", "install"],
                },
                explanation: "`rustup toolchain install nightly` adds nightly side-by-side with stable without changing your default.",
                hint: "Subcommand for managing compiler channels + `install` (or just `install`).",
            },
            Exercise {
                id: "ub-3-2",
                prompt: "Enabling a `#![feature(...)]` gate in `lib.rs` compiles on Stable Rust too.",
                kind: ExerciseKind::TrueFalse {
                    statement_code: Some("#![feature(try_blocks)]"),
                    answer: false,
                },
                explanation: "Stable Rust rejects `#![feature(...)]` with `E0554` to protect ecosystem compatibility.",
                hint: "Only nightly accepts feature gates.",
            },
        ],
    }]
}
