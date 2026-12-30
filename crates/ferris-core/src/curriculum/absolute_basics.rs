//! Tier 0.5 — "Start From 0.5: Coming From Python (GCSE / A-Level)"
//! Assumes you already know variables, if/elif/else, loops, lists, dicts, and def
//! in Python, and translates those mental models directly into Rust's stricter world.

use crate::model::{Exercise, ExerciseKind, Guidebook, Lesson, Pillar, Track};

pub fn tracks() -> Vec<Track> {
    vec![python_to_rust_syntax(), python_types_and_mutability(), python_flow_and_collections()]
}

fn python_to_rust_syntax() -> Track {
    Track {
        id: "zero-intro",
        pillar: Pillar::AbsoluteBasics,
        title: "Python → Rust: Compiling & Syntax",
        short_title: "Py → Rust Syntax",
        icon: "0.5a",
        source_name: "Start From 0.5 — GCSE/A-Level Python Bridge",
        source_url: "https://doc.rust-lang.org/book/ch01-00-getting-started.html",
        description: "Move from Python's interpreter and indentation to Rust's `rustc` compiler, `{}` blocks, semicolons, `fn main()`, and `println!`.",
        guidebook: Guidebook {
            summary: "Python runs line-by-line through an interpreter and discovers type bugs when a line executes. Rust compiles your entire program ahead of time (`rustc`), catching type and safety bugs before anyone ever runs it.",
            key_points: &[
                "Python runs scripts directly (`python app.py`); Rust builds a standalone native executable (`cargo run` / `cargo build --release`).",
                "Indentation is only for humans in Rust — blocks use curly braces `{ ... }`.",
                "Statements end with a semicolon `;` (unlike Python newlines).",
                "`print(f\"hi {name}\")` in Python maps to `println!(\"hi {name}\");` in Rust.",
                "`# comment` in Python becomes `// comment` in Rust.",
            ],
            example_code: "// Python:  def main(): print(f\"Score: {score}\")\nfn main() {\n    let score = 42;\n    println!(\"Score: {score}\");\n}",
            rustup_tip: "Don't fight compiler errors — in Python those same mistakes would crash at runtime in front of your user!",
        },
        lessons: vec![
            Lesson {
                id: "z-1",
                track_id: "zero-intro",
                title: "Interpreter vs Compiler",
                subtitle: "Why Python runs immediately & Rust checks first",
                concept_note: "In Python, a typo inside an unvisited `if` branch won't fail until that branch actually runs (Python checks syntax up front, not names/types). Rust compiles the whole program first with `rustc`, guaranteeing every branch type-checks before producing a native executable!",
                concept_code: Some("# Python: unvisited branches aren't type-checked until run\n// Rust:   every branch is checked ahead of time by rustc\nfn main() {\n    println!(\"Compiled & safe!\");\n}"),
                xp_reward: 20,
                gem_reward: 8,
                exercises: vec![
                    Exercise {
                        id: "z-1-1",
                        prompt: "In Python comments start with `#`. Type the two characters that start a single-line comment in Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("___ Rust ignores the rest of this line"),
                            placeholder: "two characters",
                            accepted: &["//"],
                        },
                        explanation: "Rust uses C-style `//` for single-line comments (and `/* ... */` for block comments).",
                        hint: "Two forward slashes.",
                    },
                    Exercise {
                        id: "z-1-2",
                        prompt: "Why does Rust catch a typo inside an unexecuted `if` branch while Python might not?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Rust compiles and type-checks the entire program ahead of time before running it",
                                "Rust ignores `if` conditions and executes both branches",
                                "Python doesn't support `if` statements",
                                "Rust automatically rewrites invalid lines into comments",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Ahead-of-time static checking catches dead-branch typos, wrong argument types, and missing cases before runtime.",
                        hint: "Think interpreter vs ahead-of-time compiler.",
                    },
                    Exercise {
                        id: "z-1-3",
                        prompt: "Type the entry-point function name that replaces top-level script execution in Rust.",
                        kind: ExerciseKind::FillBlank {
                            template: "fn ___() {\n    println!(\"Entry point!\");\n}",
                            answers: &["main"],
                            bank: &["main", "__init__", "run", "start", "def"],
                        },
                        explanation: "Unlike Python where top-level lines execute top-to-bottom, every Rust binary enters at `fn main()`.",
                        hint: "Four letters.",
                    },
                    Exercise {
                        id: "z-1-4",
                        prompt: "In Rust, indentation alone defines which lines belong inside an `if` or `fn` block.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("if ok { println!(\"inside\"); }"),
                            answer: false,
                        },
                        explanation: "Rust uses curly braces `{ ... }` to delimit blocks — indentation is just good formatting (handled by `cargo fmt`).",
                        hint: "Look at the braces `{ ... }`.",
                    },
                ],
            },
            Lesson {
                id: "z-2",
                track_id: "zero-intro",
                title: "print() → println! & Semicolons",
                subtitle: "Macros, format interpolation & statement endings",
                concept_note: "Python's `print(f\"Score: {x}\")` translates almost word-for-word to `println!(\"Score: {x}\");` — just remember three things: the `!` (macro), double quotes only (`\"...\"`, never `'...'` for strings), and a trailing semicolon `;`!",
                concept_code: Some("# Python: print(f\"Hello, {name}!\")\n// Rust:\nprintln!(\"Hello, {name}!\");"),
                xp_reward: 25,
                gem_reward: 10,
                exercises: vec![
                    Exercise {
                        id: "z-2-1",
                        prompt: "Translate Python's `print(\"Hi Rust\")` into a Rust statement.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("# Python: print(\"Hi Rust\")"),
                            placeholder: "println!(...);",
                            accepted: &["println!(\"Hi Rust\");", "println!(\"Hi Rust\")"],
                        },
                        explanation: "Don't forget the `!` after `println`, double quotes around strings, and the `;`.",
                        hint: "Use the print macro (ending in `!`), double quotes, and a semicolon.",
                    },
                    Exercise {
                        id: "z-2-2",
                        prompt: "In Rust, can you write a multi-character string literal using single quotes like `'hello'`?",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("let s = 'hello';"),
                            answer: false,
                        },
                        explanation: "Single quotes `'a'` are strictly for a single 4-byte Unicode `char`. Strings always use double quotes `\"hello\"`.",
                        hint: "Python allows `'hi'` and `\"hi\"`; Rust does not!",
                    },
                    Exercise {
                        id: "z-2-3",
                        prompt: "Type the punctuation mark that ends normal statements in Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let total = a + b___"),
                            placeholder: "single character",
                            accepted: &[";"],
                        },
                        explanation: "Omitting a semicolon on the final line of a block *returns* that value — we'll use that superpower in `Py → Rust Logic` (`def → fn & Tail Expressions`)!",
                        hint: "Semicolon.",
                    },
                    Exercise {
                        id: "z-2-4",
                        prompt: "Spot the Python habit that breaks compilation in this Rust snippet.",
                        kind: ExerciseKind::SpotTheLine {
                            lines: &[
                                "fn main() {",
                                "    let name = \"Ada\";",
                                "    println!('Hello {name}');",
                                "}",
                            ],
                            correct_line: 2,
                            compiler_note: "error: character literal may only contain one codepoint",
                        },
                        explanation: "Use double quotes `\"Hello {name}\"` for strings in Rust.",
                        hint: "Check the quotes around `Hello {name}`.",
                    },
                ],
            },
            Lesson {
                id: "z-3",
                track_id: "zero-intro",
                title: "cargo run vs python script.py",
                subtitle: "Projects, Cargo.toml & fast checks",
                concept_note: "Instead of running a single `.py` file plus `pip` + `venv`, Rust bundles project creation, dependencies, building, testing, and running inside **`cargo`**.",
                concept_code: Some("cargo new my_app     # create project folder\ncargo check          # fast type-check (no exe)\ncargo run            # compile + run"),
                xp_reward: 25,
                gem_reward: 10,
                exercises: vec![
                    Exercise {
                        id: "z-3-1",
                        prompt: "Type the Cargo command that compiles and immediately runs your project.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("$ ___"),
                            placeholder: "cargo <subcommand>",
                            accepted: &["cargo run", "run"],
                        },
                        explanation: "`cargo run` is your everyday replacement for `python main.py`.",
                        hint: "`cargo ` + 3-letter verb.",
                    },
                    Exercise {
                        id: "z-3-2",
                        prompt: "Type the file extension of Rust source files.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("src/main.___"),
                            placeholder: "file extension",
                            accepted: &["rs", ".rs"],
                        },
                        explanation: "Python uses `.py`; Rust uses `.rs`.",
                        hint: "Two letters.",
                    },
                    Exercise {
                        id: "z-3-3",
                        prompt: "Which command is closest to Python's `mypy`/`pyright` + syntax check (verifies errors fast without generating a binary)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &["cargo check", "cargo new", "cargo publish", "cargo clean"],
                            correct_index: 0,
                        },
                        explanation: "`cargo check` skips expensive codegen/linking so you get near-instant type and borrow checking while editing.",
                        hint: "Just checks your code.",
                    },
                ],
            },
        ],
    }
}

fn python_types_and_mutability() -> Track {
    Track {
        id: "zero-values",
        pillar: Pillar::AbsoluteBasics,
        title: "Variables, Types & Mutability",
        short_title: "Py → Rust Types",
        icon: "0.5b",
        source_name: "Start From 0.5 — Unlearning Dynamic Typing",
        source_url: "https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html",
        description: "Why `x = 5; x = \"hi\"` doesn't work the same way in Rust: `let` vs `let mut`, static types, `bool` casing, and explicit casting.",
        guidebook: Guidebook {
            summary: "Python variables are dynamic labels you can freely reassign to any type (`x = 5; x = \"hi\"`). In Rust, bindings are **immutable by default** (`let`), opt into mutation with **`mut`**, and have **one fixed static type**.",
            key_points: &[
                "`x = 10` in Python becomes `let mut x = 10;` (if reassigned) or `let x = 10;` (if fixed).",
                "Python `True` / `False` are lowercase `true` / `false` in Rust.",
                "Python `int` has unlimited precision; Rust picks explicit sizes (`i32`, `i64`, `u8`, `usize`, `f64`).",
                "Rust never silently mixes `i32` and `f64` — cast explicitly with `as` (e.g. `n as f64`).",
                "Use `let x = x.len();` (shadowing) when transforming a value into a new type.",
            ],
            example_code: "let count: i32 = 5;\nlet ratio: f64 = count as f64 / 2.0; // explicit cast!\nlet active: bool = true; // lowercase!",
            rustup_tip: "Rust's type inference means you usually don't have to annotate local `let` types — the compiler figures them out.",
        },
        lessons: vec![
            Lesson {
                id: "z-4",
                track_id: "zero-values",
                title: "let vs let mut (and Shadowing)",
                subtitle: "Why Python reassignment fails without mut",
                concept_note: "In Python, every variable is mutable. In Rust, `let x = 1; x = 2;` is a compile error unless you write **`let mut x = 1;`**. That small extra keyword tells everyone reading the code which values actually change!",
                concept_code: Some("# Python:\n#   score = 0\n#   score += 10\n// Rust:\nlet mut score = 0;\nscore += 10;"),
                xp_reward: 25,
                gem_reward: 10,
                exercises: vec![
                    Exercise {
                        id: "z-4-1",
                        prompt: "Translate Python's `coins = 0` (which will be incremented later) into Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("# Python: coins = 0; coins += 5"),
                            placeholder: "let ... = 0;",
                            accepted: &[
                                "let mut coins = 0;",
                                "let mut coins = 0",
                                "let mut coins: i32 = 0;",
                                "let mut coins: u32 = 0;",
                                "let mut coins: usize = 0;",
                            ],
                        },
                        explanation: "Use `let mut` whenever you intend to reassign or modify the binding later.",
                        hint: "Start with `let` and the mutability keyword before `coins`.",
                    },
                    Exercise {
                        id: "z-4-2",
                        prompt: "In Rust, Python's `True` and `False` are capitalized the same way.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("let ready = True;"),
                            answer: false,
                        },
                        explanation: "Rust booleans are lowercase: `true` and `false`.",
                        hint: "Compare Python `True` vs Rust `true`.",
                    },
                    Exercise {
                        id: "z-4-3",
                        prompt: "Translate Python's `x = \"   \"; x = len(x)` using Rust shadowing.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let x = \"   \";\n// shadow x with its length"),
                            placeholder: "let x = ...;",
                            accepted: &[
                                "let x = x.len();",
                                "let x = x.len()",
                                "let x: usize = x.len();",
                            ],
                        },
                        explanation: "Writing `let x = ...;` creates a new binding with the same name, letting the type change from `&str` to `usize`.",
                        hint: "Shadowing re-declares `x` using `let` and calls `.len()`.",
                    },
                ],
            },
            Lesson {
                id: "z-5",
                track_id: "zero-values",
                title: "Strict Numbers & Explicit Casting",
                subtitle: "i32, f64, usize & no implicit int+float",
                concept_note: "In Python, `5 + 2.5` gives `7.5` and `5 / 2` gives `2.5`. In Rust, mixing `i32` and `f64` is a **compile error**, integer division `5 / 2` gives `2`, and remember Python's `//` floor division is a **comment** in Rust!",
                concept_code: Some("let whole: i32 = 5;\nlet frac: f64 = 2.5;\nlet total = whole as f64 + frac; // 7.5"),
                xp_reward: 25,
                gem_reward: 10,
                exercises: vec![
                    Exercise {
                        id: "z-5-1",
                        prompt: "Type the keyword used to convert `whole` (`i32`) into `f64` in `whole ___ f64`.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let total = whole ___ f64 + 2.5;"),
                            placeholder: "two-letter keyword",
                            accepted: &["as"],
                        },
                        explanation: "Rust refuses implicit numeric conversions; `as` performs an explicit cast.",
                        hint: "Two letters.",
                    },
                    Exercise {
                        id: "z-5-2",
                        prompt: "Which integer type does Rust use for slice/list lengths and indexing (returned by `.len()`)?",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let count: ___ = \"hello\".len();"),
                            placeholder: "unsigned pointer-size type",
                            accepted: &["usize"],
                        },
                        explanation: "`usize` matches your CPU's pointer width (64-bit on x86_64) and is always unsigned.",
                        hint: "`u` + `size`.",
                    },
                    Exercise {
                        id: "z-5-3",
                        prompt: "In Python `int` can grow arbitrarily huge; in Rust fixed types like `u8` (0..=255) have a strict bit width.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("let byte: u8 = 255;"),
                            answer: true,
                        },
                        explanation: "Fixed-width numbers match CPU registers directly — huge performance win over Python's boxed bigints.",
                        hint: "8 bits holds 2^8 = 256 values (0..=255).",
                    },
                ],
            },
            Lesson {
                id: "z-6",
                track_id: "zero-values",
                title: "Two Strings: &str vs String",
                subtitle: "Python str vs borrowed slice & owned heap String",
                concept_note: "Python has one `str` type (immutable, garbage-collected). Rust splits text into two: **`&str`** (a borrowed read-only view, like literals `\"hi\"`) and **`String`** (an owned, growable UTF-8 buffer on the heap)!",
                concept_code: Some("let lit: &str = \"hello\";                 // fixed slice\nlet mut buf = String::from(\"hello\");     // owned, growable\nbuf.push_str(\" world\");"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "z-6-1",
                        prompt: "Type the expression that turns the literal `\"rust\"` into an owned `String` using `String::from`.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let s: String = ___;"),
                            placeholder: "owned string expression",
                            accepted: &["String::from(\"rust\")", "\"rust\".to_string()", "\"rust\".to_owned()"],
                        },
                        explanation: "`String::from(\"rust\")` (or `\"rust\".to_string()`) allocates a growable heap `String` you own and can mutate.",
                        hint: "Use `String`'s constructor associated function, or `.to_string()`.",
                    },
                    Exercise {
                        id: "z-6-2",
                        prompt: "Type the type annotation for a borrowed string slice (`&str`).",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("fn greet(name: ___) { println!(\"Hi {name}\"); }"),
                            placeholder: "borrowed string slice type",
                            accepted: &["&str"],
                        },
                        explanation: "Functions that only read text should prefer `&str` because it accepts both literals and `&String`.",
                        hint: "Ampersand + `str`.",
                    },
                    Exercise {
                        id: "z-6-3",
                        prompt: "Type the Rust macro equivalent to Python's `f\"{a}-{b}\"` (returns a `String` without printing).",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let tag = ___(\"{a}-{b}\");"),
                            placeholder: "macro name ending in !",
                            accepted: &["format!"],
                        },
                        explanation: "`format!` gives you Python f-string interpolation returning an owned `String`.",
                        hint: "Named like formatting text, ending in `!`.",
                    },
                ],
            },
        ],
    }
}

fn python_flow_and_collections() -> Track {
    Track {
        id: "zero-logic",
        pillar: Pillar::AbsoluteBasics,
        title: "Flow, Lists, None & Exceptions",
        short_title: "Py → Rust Logic",
        icon: "0.5c",
        source_name: "Start From 0.5 — Python Idioms in Rust",
        source_url: "https://doc.rust-lang.org/book/ch03-05-control-flow.html",
        description: "Map `elif`, `and`/`or`/`not`, `range()`, `def`, `list`, `dict`, `None`, and `try/except` directly onto idiomatic Rust.",
        guidebook: Guidebook {
            summary: "Once you see the side-by-side translation table from Python to Rust, writing real Rust functions feels natural immediately!",
            key_points: &[
                "`elif` → `else if`; `and` / `or` / `not` → `&&` / `||` / `!`.",
                "`for i in range(0, 5):` → `for i in 0..5 { ... }` (and `0..=5` includes 5).",
                "`def add(a, b): return a + b` → `fn add(a: i32, b: i32) -> i32 { a + b }` (no semicolon!).",
                "`list` → `Vec<T>`; `dict` → `HashMap<K, V>`.",
                "`None` → `Option<T>` (`Some(v)` / `None`); `try/except` → `Result<T, E>` (`Ok(v)` / `Err(e)`).",
            ],
            example_code: "# Python: def pick(nums): return nums[0] if nums else None\nfn pick(nums: &[i32]) -> Option<i32> {\n    nums.first().copied()\n}",
            rustup_tip: "In Rust, errors are values you handle via the type system — no surprise unhandled exceptions!",
        },
        lessons: vec![
            Lesson {
                id: "z-7",
                track_id: "zero-logic",
                title: "if / else if & range() Loops",
                subtitle: "elif, and/or/not & inclusive ranges",
                concept_note: "Python's English boolean keywords become symbolic operators (`&&`, `||`, `!`), `elif` becomes `else if`, and `range(1, 5)` becomes `1..5` (or `1..=5` to include 5!).",
                concept_code: Some("# Python: if a and not b: ...\n// Rust:\nif a && !b {\n    for i in 1..=5 { println!(\"{i}\"); }\n}"),
                xp_reward: 25,
                gem_reward: 10,
                exercises: vec![
                    Exercise {
                        id: "z-7-1",
                        prompt: "Translate Python's `and` operator into Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("if has_key ___ is_open { enter(); }"),
                            placeholder: "logical AND operator",
                            accepted: &["&&"],
                        },
                        explanation: "Python `and` / `or` / `not` map to `&&` / `||` / `!`.",
                        hint: "Double ampersand.",
                    },
                    Exercise {
                        id: "z-7-2",
                        prompt: "Translate Python's `elif` keyword into Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("if x > 0 {\n    pos();\n} ___ x < 0 {\n    neg();\n}"),
                            placeholder: "two keywords",
                            accepted: &["else if"],
                        },
                        explanation: "Rust spells it as two separate keywords: `else if`.",
                        hint: "`else` + space + `if`.",
                    },
                    Exercise {
                        id: "z-7-3",
                        prompt: "Translate Python's `range(1, 6)` (producing 1, 2, 3, 4, 5) into a Rust range.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("for n in ___ { println!(\"{n}\"); }"),
                            placeholder: "start..end or start..=end",
                            accepted: &["1..6", "1..=5"],
                        },
                        explanation: "Both `1..6` (half-open, like Python `range(1, 6)`) and `1..=5` (inclusive) produce `1, 2, 3, 4, 5`.",
                        hint: "Use `..` or `..=`.",
                    },
                ],
            },
            Lesson {
                id: "z-8",
                track_id: "zero-logic",
                title: "def → fn & Tail Expressions",
                subtitle: "Typed parameters, -> return & implicit return",
                concept_note: "Python's `def square(x): return x * x` becomes `fn square(x: i32) -> i32 { x * x }`. Notice there is **no `return` keyword and no semicolon** on `x * x` — the last expression in a Rust block is automatically returned!",
                concept_code: Some("fn square(x: i32) -> i32 {\n    x * x // tail expression!\n}"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "z-8-1",
                        prompt: "Type the arrow symbol used before a function's return type in Rust.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("fn double(n: i32) ___ i32 { n * 2 }"),
                            placeholder: "two-character arrow",
                            accepted: &["->"],
                        },
                        explanation: "Same arrow syntax Python uses for optional return type hints (`def f(x: int) -> int:`), except mandatory in Rust!",
                        hint: "Hyphen + `>`.",
                    },
                    Exercise {
                        id: "z-8-2",
                        prompt: "What happens if you add a semicolon to `x * x;` inside `fn square(x: i32) -> i32`?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("fn square(x: i32) -> i32 { x * x; }"),
                            options: &[
                                "Compile error (`E0308`): it turns the expression into a statement returning `()` instead of `i32`",
                                "It runs faster in release mode",
                                "It returns `x * x` identically",
                                "It converts the output to `f64`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Adding `;` discards the value and yields unit `()`. Remove `;` (or write `return x * x;`).",
                        hint: "Tail expressions have NO semicolon.",
                    },
                    Exercise {
                        id: "z-8-3",
                        prompt: "Type the complete Rust signature for Python's `def add(a: int, b: int) -> int:` (using `i32`).",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("# Python:\n#   def add(a: int, b: int) -> int:\n#       return a + b"),
                            placeholder: "fn name(params) -> ret",
                            accepted: &["fn add(a: i32, b: i32) -> i32"],
                        },
                        explanation: "Using `fn`, typed params, and `-> i32` gives the compiler everything it needs to check every call site.",
                        hint: "Start with `fn add(...)` using `i32` types and `->`.",
                    },
                ],
            },
            Lesson {
                id: "z-9",
                track_id: "zero-logic",
                title: "list/dict, None & try/except",
                subtitle: "Vec, HashMap, Option & Result",
                concept_note: "In Python, any variable might secretly be `None` (`AttributeError!`) and any function might throw an exception. Rust makes both **explicit in the type**: `Option<T>` for optional values, and `Result<T, E>` for operations that can fail!",
                concept_code: Some("let mut items = vec![1, 2, 3]; // Python list\nitems.push(4);                 // .append(4)\nlet first: Option<&i32> = items.first();"),
                xp_reward: 30,
                gem_reward: 12,
                exercises: vec![
                    Exercise {
                        id: "z-9-1",
                        prompt: "Type the Rust macro that creates a growable list (`Vec`) containing `1, 2, 3` (like Python `[1, 2, 3]`).",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("let nums = ___;"),
                            placeholder: "macro![...]",
                            accepted: &["vec![1, 2, 3]", "vec![1, 2, 3];"],
                        },
                        explanation: "`vec![...]` initializes a heap-allocated `Vec<T>`, Rust's counterpart to Python's `list`.",
                        hint: "`vec!` with square brackets.",
                    },
                    Exercise {
                        id: "z-9-2",
                        prompt: "Type the `Vec` method that replaces Python's `nums.append(4)`.",
                        kind: ExerciseKind::CodeType {
                            context_code: Some("nums.___(4);"),
                            placeholder: "method name",
                            accepted: &["push"],
                        },
                        explanation: "Rust uses `.push(value)` to append to the end of a `Vec` and `.pop()` to remove it (returning `Option<T>`).",
                        hint: "Four letters.",
                    },
                    Exercise {
                        id: "z-9-3",
                        prompt: "In Rust, returning `Option<i32>` tells callers they *must* handle the `None` case before using the `i32`.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: Some("let x: Option<i32> = items.first().copied();"),
                            answer: true,
                        },
                        explanation: "No more surprise `NoneType has no attribute ...` crashes — the compiler enforces safe handling!",
                        hint: "Option = `Some(T)` or `None`.",
                    },
                ],
            },
        ],
    }
}
