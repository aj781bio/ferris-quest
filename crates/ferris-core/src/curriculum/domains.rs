use crate::model::{Exercise, ExerciseKind, Guidebook, Lesson, Pillar, Track};

pub fn tracks() -> Vec<Track> {
    vec![cli_book(), embedded_book()]
}

fn cli_book() -> Track {
    Track {
        id: "cli-book",
        pillar: Pillar::Domains,
        title: "Command Line Book",
        short_title: "CLI Apps",
        icon: "💻",
        source_name: "Command Line Applications in Rust",
        source_url: "https://rust-cli.github.io/book/index.html",
        description: "Build fast, friendly, rock-solid CLI tools: arg parsing, stdout vs stderr, exit codes, buffered I/O, signals, and CLI testing.",
        guidebook: Guidebook {
            summary: "Great CLIs play nicely with Unix pipes: send real output to `stdout`, errors/logs/progress bars to `stderr`, buffer heavy writes, and return clear exit codes.",
            key_points: &[
                "Use `std::env::args()` for tiny tools or `clap` (derive API) for rich flags, subcommands, and `--help`.",
                "Write data to `stdout` (`println!`) and diagnostics/errors to `stderr` (`eprintln!`).",
                "Wrap `io::stdout().lock()` in `io::BufWriter` when printing thousands of lines.",
                "Return `ExitCode` or `Result<(), Box<dyn Error>>` from `main` for proper non-zero exit statuses.",
                "Test CLI binaries end-to-end with `assert_cmd` and `predicates`.",
            ],
            example_code: "use std::io::{self, Write};\nuse std::process::ExitCode;\n\nfn main() -> ExitCode {\n    let mut out = io::BufWriter::new(io::stdout().lock());\n    if writeln!(out, \"ok\").is_err() {\n        eprintln!(\"write failed\");\n        return ExitCode::FAILURE;\n    }\n    ExitCode::SUCCESS\n}",
            rustup_tip: "In Cargo, pass arguments to your CLI after `--`, e.g. `cargo run -- --help`.",
        },
        lessons: vec![
            Lesson {
                id: "cli-1",
                track_id: "cli-book",
                title: "Args, Pipes & Exit Codes",
                subtitle: "stdout, stderr & ExitCode",
                concept_note: "When a user pipes your CLI into `jq` or `grep`, stray log lines on `stdout` break the pipe! Keep `stdout` strictly for data and send warnings/errors to `stderr` using `eprintln!`.",
                concept_code: Some("let pattern = std::env::args().nth(1)\n    .expect(\"no pattern given\");"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "cli-1-1",
                        prompt: "Which macro prints error messages to standard error (`stderr`)?",
                        kind: ExerciseKind::FillBlank {
                            template: "___(\"error: file not found\");",
                            answers: &["eprintln!"],
                            bank: &["eprintln!", "println!", "err!", "stderr!", "log!"],
                        },
                        explanation: "`eprintln!` writes to `stderr`, keeping `stdout` clean for piping into other programs.",
                        hint: "`println!` with an `e` prefix.",
                    },
                    Exercise {
                        id: "cli-1-2",
                        prompt: "Which index in `std::env::args()` holds the first user argument (not the executable path)?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("let args: Vec<String> = std::env::args().collect();"),
                            options: &["args[1]", "args[0]", "args[2]", "args.last()"],
                            correct_index: 0,
                        },
                        explanation: "`args[0]` is conventionally the path/name used to invoke the executable; user arguments start at index `1`.",
                        hint: "What is stored at index 0?",
                    },
                    Exercise {
                        id: "cli-1-3",
                        prompt: "Returning `Err(...)` from `fn main() -> Result<(), Box<dyn Error>>` exits with a non-zero exit code.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "When `main` returns `Err(e)`, Rust prints `Error: ...` to `stderr` and exits with status code `1`.",
                        hint: "Unix convention: 0 means success, non-zero means failure.",
                    },
                ],
            },
            Lesson {
                id: "cli-2",
                track_id: "cli-book",
                title: "Fast Buffered I/O & Testing",
                subtitle: "BufWriter, stdout.lock & assert_cmd",
                concept_note: "Calling `println!` inside a tight loop acquires the stdout lock AND flushes on every newline—dramatically slowing down CLI tools. Lock stdout once and wrap it in a `BufWriter` for massive speedups!",
                concept_code: Some("use std::io::{self, Write};\nlet stdout = io::stdout();\nlet mut handle = io::BufWriter::new(stdout.lock());\nfor i in 0..100_000 {\n    writeln!(handle, \"{i}\")?;\n}"),
                xp_reward: 35,
                gem_reward: 15,
                exercises: vec![
                    Exercise {
                        id: "cli-2-1",
                        prompt: "Why does wrapping `io::stdout().lock()` in `BufWriter` speed up heavy CLI output?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "It batches many small writes into fewer syscalls and avoids re-locking on every line",
                                "It compresses the output with gzip automatically",
                                "It moves stdout onto a background GPU thread",
                                "It skips UTF-8 validation",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Reducing lock acquisitions and OS `write()` syscalls can make line-heavy CLIs 5x–10x faster.",
                        hint: "Every syscall has overhead.",
                    },
                    Exercise {
                        id: "cli-2-2",
                        prompt: "Order the command so Cargo passes `--verbose` to YOUR binary instead of to Cargo itself.",
                        kind: ExerciseKind::TokenOrder {
                            instruction: "Build the command:",
                            tokens: &["--verbose", "cargo run", "--"],
                            correct_order: &[1, 2, 0],
                            join_with: " ",
                        },
                        explanation: "The double dash `--` separates Cargo's own flags from the arguments forwarded to your program.",
                        hint: "Separator goes right before your app's flags.",
                    },
                    Exercise {
                        id: "cli-2-3",
                        prompt: "Fill in the standard type used to return OS exit status codes from `main` cleanly.",
                        kind: ExerciseKind::FillBlank {
                            template: "use std::process::___;\nfn main() -> ___ { ___::SUCCESS }",
                            answers: &["ExitCode"],
                            bank: &["ExitCode", "Status", "ReturnCode", "Exit", "Signal"],
                        },
                        explanation: "`std::process::ExitCode` lets `main` return `ExitCode::SUCCESS` (0), `ExitCode::FAILURE` (1), or any `ExitCode::from(u8)`.",
                        hint: "Two-word type name in `std::process` representing exit status.",
                    },
                ],
            },
        ],
    }
}

fn embedded_book() -> Track {
    Track {
        id: "embedded-book",
        pillar: Pillar::Domains,
        title: "Embedded Book",
        short_title: "Embedded",
        icon: "🔌",
        source_name: "The Embedded Rust Book",
        source_url: "https://doc.rust-lang.org/embedded-book/",
        description: "Program bare-metal microcontrollers with Rust: `#![no_std]`, `#![no_main]`, PAC vs HAL, volatile MMIO, interrupts, and cross-compilation.",
        guidebook: Guidebook {
            summary: "On bare-metal microcontrollers without an OS, you drop `std` and keep `core` using `#![no_std]`. Safe hardware abstractions (HALs) let you drive pins, timers, and SPI without losing zero-cost performance.",
            key_points: &[
                "`#![no_std]` removes OS-dependent APIs (`fs`, `net`, `thread`, heap allocator by default) while keeping `core`.",
                "`#![no_main]` lets crates like `cortex-m-rt` supply the reset vector and entry point.",
                "A `#[panic_handler]` function returning `-> !` (never) is required in `#![no_std]` binaries.",
                "PAC = Peripheral Access Crate (register-level); HAL = Hardware Abstraction Layer (ergonomic `embedded-hal` traits).",
                "Cross-compile with `cargo build --target thumbv7em-none-eabihf`.",
            ],
            example_code: "#![no_std]\n#![no_main]\n\nuse core::panic::PanicInfo;\n\n#[panic_handler]\nfn panic(_info: &PanicInfo) -> ! {\n    loop {}\n}",
            rustup_tip: "Install microcontroller targets via `rustup target add thumbv7em-none-eabihf`.",
        },
        lessons: vec![
            Lesson {
                id: "emb-1",
                track_id: "embedded-book",
                title: "Bare Metal: no_std & no_main",
                subtitle: "core vs std & panic handlers",
                concept_note: "Without an operating system there is no filesystem, no threads, and often no heap. Adding `#![no_std]` switches your crate to `core`, giving you `Option`, `Result`, iterators, and Rust's full type safety on a 32KB chip!",
                concept_code: Some("#![no_std]\n#![no_main]\n\n#[panic_handler]\nfn panic(_: &core::panic::PanicInfo) -> ! { loop {} }"),
                xp_reward: 40,
                gem_reward: 18,
                exercises: vec![
                    Exercise {
                        id: "emb-1-1",
                        prompt: "Fill in the crate-level attribute that opts out of the OS-dependent standard library.",
                        kind: ExerciseKind::FillBlank {
                            template: "#![___]\n#![no_main]",
                            answers: &["no_std"],
                            bank: &["no_std", "no_alloc", "bare_metal", "core_only", "embedded"],
                        },
                        explanation: "`#![no_std]` links only `core` instead of `std`, unlocking Rust for microcontrollers, kernels, and bootloaders.",
                        hint: "No `std`.",
                    },
                    Exercise {
                        id: "emb-1-2",
                        prompt: "What return type must a `#[panic_handler]` function have?",
                        kind: ExerciseKind::MultipleChoice {
                            code: Some("#[panic_handler]\nfn panic(info: &PanicInfo) -> ___ { loop {} }"),
                            options: &[
                                "`!` (the never type, because it must not return)",
                                "`()` (unit)",
                                "`i32` (an exit code)",
                                "`Result<(), ()>`",
                            ],
                            correct_index: 0,
                        },
                        explanation: "A panic handler cannot unwind back into the caller on bare metal; it loops, resets, or halts forever (`-> !`).",
                        hint: "One punctuation mark representing divergence.",
                    },
                    Exercise {
                        id: "emb-1-3",
                        prompt: "In `#![no_std]` crates, `Option`, `Result`, slices, and `Iterator` are still available via `core`.",
                        kind: ExerciseKind::TrueFalse {
                            statement_code: None,
                            answer: true,
                        },
                        explanation: "`core` is dependency-free and requires no OS or heap allocator, so almost all ergonomic Rust abstractions still work!",
                        hint: "`std` is built on top of `core` + `alloc` + OS layers.",
                    },
                ],
            },
            Lesson {
                id: "emb-2",
                track_id: "embedded-book",
                title: "PAC, HAL & Memory-Mapped I/O",
                subtitle: "Volatile reads/writes & peripherals",
                concept_note: "Hardware registers are accessed via special memory addresses (MMIO). Normal reads/writes could be optimized away or reordered by LLVM, so PACs use `read_volatile` / `write_volatile`, and HALs build ergonomic traits on top!",
                concept_code: Some("// Never optimize away a hardware register write:\nunsafe { core::ptr::write_volatile(gpio_odr, 1 << 5); }"),
                xp_reward: 40,
                gem_reward: 18,
                exercises: vec![
                    Exercise {
                        id: "emb-2-1",
                        prompt: "Why must memory-mapped hardware registers be accessed with `read_volatile` / `write_volatile`?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "So the compiler does not optimize away, merge, or elide hardware side effects",
                                "To make them thread-safe across CPU cores automatically",
                                "To allocate the register on the heap",
                                "To enable floating-point arithmetic",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Writing to a register might toggle an LED or send a UART byte even if the program never reads that address back.",
                        hint: "Think about aggressive LLVM dead-store elimination.",
                    },
                    Exercise {
                        id: "emb-2-2",
                        prompt: "What does the `HAL` layer provide in the Embedded Rust ecosystem?",
                        kind: ExerciseKind::MultipleChoice {
                            code: None,
                            options: &[
                                "Portable high-level abstractions (e.g. `OutputPin`, `SpiBus`) built on top of raw PAC registers",
                                "A Linux kernel replacement",
                                "A GUI window toolkit for desktops",
                                "A JavaScript transpiler",
                            ],
                            correct_index: 0,
                        },
                        explanation: "Drivers written against `embedded-hal` traits work across STM32, nRF, ESP32, and RP2040 chips unchanged!",
                        hint: "HAL = Hardware Abstraction Layer.",
                    },
                    Exercise {
                        id: "emb-2-3",
                        prompt: "Order the stack from lowest-level (closest to silicon) to highest-level driver code.",
                        kind: ExerciseKind::TokenOrder {
                            instruction: "Bottom to top:",
                            tokens: &["Board Driver", "PAC (Registers)", "HAL (Traits)", "Silicon MMIO"],
                            correct_order: &[3, 1, 2, 0],
                            join_with: " → ",
                        },
                        explanation: "Silicon registers → PAC (typed register wrappers) → HAL (ergonomic `embedded-hal` traits) → portable Board/Sensor Drivers.",
                        hint: "Start with physical silicon.",
                    },
                ],
            },
        ],
    }
}
