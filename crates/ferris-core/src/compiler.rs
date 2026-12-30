//! Optional local `rustc` runner for the interactive Sandbox tab.
//! Features:
//! - Unique per-invocation temp directories (PID + atomic counter) with RAII cleanup
//! - Wall-clock execution timeout (5 s) so `loop {}` never hangs the app
//! - Bounded stdout/stderr capture (64 KB each) so output floods never OOM
//! - `CREATE_NO_WINDOW` on Windows so GUI builds don't flash console windows
//! Automatically disabled on WASM/mobile targets.

#[derive(Debug, Clone)]
pub struct CompileRunResult {
    pub rustc_available: bool,
    pub compiled: bool,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

/// Checks whether `rustc` is available on the host PATH.
pub fn rustc_version() -> Option<String> {
    #[cfg(all(feature = "local-compiler", not(target_arch = "wasm32")))]
    {
        use std::process::Command;
        let mut cmd = Command::new("rustc");
        cmd.arg("--version");
        hide_console_window(&mut cmd);
        let out = cmd.output().ok()?;
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        None
    }
    #[cfg(not(all(feature = "local-compiler", not(target_arch = "wasm32"))))]
    {
        None
    }
}

#[cfg(all(feature = "local-compiler", not(target_arch = "wasm32"), windows))]
fn hide_console_window(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(all(feature = "local-compiler", not(target_arch = "wasm32"), not(windows)))]
fn hide_console_window(_cmd: &mut std::process::Command) {}

/// Compiles and executes a standalone Rust snippet using the local `rustc`
/// with a strict timeout and bounded output capture.
pub fn compile_and_run(source: &str) -> CompileRunResult {
    #[cfg(all(feature = "local-compiler", not(target_arch = "wasm32")))]
    {
        use std::fs;
        use std::io::Read;
        use std::path::PathBuf;
        use std::process::{Command, Stdio};
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

        const MAX_OUTPUT_BYTES: u64 = 64 * 1024;
        const COMPILE_TIMEOUT: Duration = Duration::from_secs(15);
        const RUN_TIMEOUT: Duration = Duration::from_secs(5);

        fn trim_utf8_tail(buf: &[u8]) -> &[u8] {
            match std::str::from_utf8(buf) {
                Ok(_) => buf,
                Err(e) => &buf[..e.valid_up_to()],
            }
        }

        fn drain_bounded<R: Read + Send + 'static>(pipe: Option<R>, cap: u64) -> std::sync::mpsc::Receiver<(String, bool)> {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut truncated = false;
                if let Some(mut r) = pipe {
                    let _ = r.by_ref().take(cap + 1).read_to_end(&mut buf);
                    if buf.len() as u64 > cap {
                        buf.truncate(cap as usize);
                        truncated = true;
                    }
                }
                let text = if truncated {
                    String::from_utf8_lossy(trim_utf8_tail(&buf)).into_owned()
                } else {
                    String::from_utf8_lossy(&buf).into_owned()
                };
                let _ = tx.send((text, truncated));
            });
            rx
        }

        fn kill_process_tree(child: &mut std::process::Child) {
            #[cfg(windows)]
            {
                let pid = child.id();
                let mut tk = Command::new("taskkill");
                tk.args(["/T", "/F", "/PID", &pid.to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                hide_console_window(&mut tk);
                let _ = tk.status();
            }
            let _ = child.kill();
            let _ = child.wait();
        }

        struct TempDirGuard(PathBuf);
        impl Drop for TempDirGuard {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let seq = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir_path = std::env::temp_dir().join(format!("ferris_quest_sb_{pid}_{stamp}_{seq}"));
        if let Err(e) = fs::create_dir_all(&dir_path) {
            return CompileRunResult {
                rustc_available: true,
                compiled: false,
                timed_out: false,
                stdout: String::new(),
                stderr: format!("Failed to create temp directory: {e}"),
                exit_code: None,
            };
        }
        let _guard = TempDirGuard(dir_path.clone());

        let src_path = dir_path.join("main.rs");
        let bin_name = if cfg!(windows) { "main.exe" } else { "main" };
        let bin_path = dir_path.join(bin_name);

        if let Err(e) = fs::write(&src_path, source) {
            return CompileRunResult {
                rustc_available: true,
                compiled: false,
                timed_out: false,
                stdout: String::new(),
                stderr: format!("Failed to write temp source file: {e}"),
                exit_code: None,
            };
        }

        let mut compile_cmd = Command::new("rustc");
        compile_cmd
            .arg("--edition")
            .arg("2024")
            .arg("--color")
            .arg("never")
            .arg("-o")
            .arg(&bin_path)
            .arg(&src_path)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        hide_console_window(&mut compile_cmd);

        let mut compiler_child = match compile_cmd.spawn() {
            Ok(c) => c,
            Err(_) => {
                return CompileRunResult {
                    rustc_available: false,
                    compiled: false,
                    timed_out: false,
                    stdout: String::new(),
                    stderr: "Could not find `rustc` on your PATH.\nInstall Rust via https://rustup.rs to run live code challenges directly inside FerrisQuest!".to_string(),
                    exit_code: None,
                };
            }
        };

        let c_err_rx = drain_bounded(compiler_child.stderr.take(), MAX_OUTPUT_BYTES);
        let c_start = Instant::now();
        let mut compile_timed_out = false;
        let compile_status = loop {
            match compiler_child.try_wait() {
                Ok(Some(st)) => break Some(st),
                Ok(None) => {
                    if c_start.elapsed() >= COMPILE_TIMEOUT {
                        compile_timed_out = true;
                        kill_process_tree(&mut compiler_child);
                        break None;
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(_) => break None,
            }
        };
        let (mut compile_stderr, c_err_trunc) = c_err_rx
            .recv_timeout(Duration::from_millis(500))
            .unwrap_or_default();
        if c_err_trunc {
            compile_stderr.push_str("\n… [compiler stderr truncated at 64 KB]");
        }
        if compile_timed_out {
            return CompileRunResult {
                rustc_available: true,
                compiled: false,
                timed_out: true,
                stdout: String::new(),
                stderr: "Compilation timed out after 15 seconds.".to_string(),
                exit_code: None,
            };
        }
        if !compile_status.is_some_and(|s| s.success()) {
            return CompileRunResult {
                rustc_available: true,
                compiled: false,
                timed_out: false,
                stdout: String::new(),
                stderr: compile_stderr,
                exit_code: compile_status.and_then(|s| s.code()),
            };
        }

        let mut run_cmd = Command::new(&bin_path);
        run_cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        hide_console_window(&mut run_cmd);

        let mut child = match run_cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                return CompileRunResult {
                    rustc_available: true,
                    compiled: true,
                    timed_out: false,
                    stdout: String::new(),
                    stderr: format!("Compiled successfully, but failed to execute: {e}"),
                    exit_code: None,
                };
            }
        };

        // Drain stdout/stderr concurrently with hard byte caps so pipes never deadlock.
        let out_rx = drain_bounded(child.stdout.take(), MAX_OUTPUT_BYTES);
        let err_rx = drain_bounded(child.stderr.take(), MAX_OUTPUT_BYTES);

        let start = Instant::now();
        let mut timed_out = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(st)) => break Some(st),
                Ok(None) => {
                    if start.elapsed() >= RUN_TIMEOUT {
                        timed_out = true;
                        kill_process_tree(&mut child);
                        break None;
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(_) => break None,
            }
        };

        let pipe_wait = if timed_out {
            Duration::from_millis(500)
        } else {
            Duration::from_secs(2)
        };
        let (mut stdout, out_trunc) = out_rx.recv_timeout(pipe_wait).unwrap_or_default();
        let (run_stderr, err_trunc) = err_rx.recv_timeout(pipe_wait).unwrap_or_default();
        if stdout.contains('\r') {
            stdout = stdout.replace("\r\n", "\n");
        }
        if out_trunc {
            stdout.push_str("\n… [output truncated at 64 KB]");
        }

        let mut stderr = String::new();
        if timed_out {
            stderr.push_str("Execution timed out after 5 seconds (possible infinite loop).\n");
        }
        if !compile_stderr.trim().is_empty() {
            stderr.push_str(&compile_stderr);
            stderr.push('\n');
        }
        stderr.push_str(&run_stderr);
        if err_trunc {
            stderr.push_str("\n… [stderr truncated at 64 KB]");
        }

        CompileRunResult {
            rustc_available: true,
            compiled: true,
            timed_out,
            stdout,
            stderr,
            exit_code: if timed_out {
                None
            } else {
                status.and_then(|s| s.code())
            },
        }
    }

    #[cfg(not(all(feature = "local-compiler", not(target_arch = "wasm32"))))]
    {
        let _ = source;
        CompileRunResult {
            rustc_available: false,
            compiled: false,
            timed_out: false,
            stdout: String::new(),
            stderr: "Live compilation is disabled on this platform target. Use https://play.rust-lang.org/ to run snippets!".to_string(),
            exit_code: None,
        }
    }
}
