//! Permanent regression tests for bugs discovered during the 4-agent QA audit.

use ferris_core::compiler::{compile_and_run, rustc_version};
use ferris_core::curriculum::build_curriculum;
use ferris_core::curriculum::procedural::{PuzzleArchetype, generate_puzzle};
use ferris_core::editor_config::{LayoutConfig, load_layout, save_layout};
use ferris_core::engine::{LessonSession, check_answer, refresh_daily_state};
use ferris_core::model::{Exercise, ExerciseKind, UserAnswer, UserProfile};
use ferris_core::persistence::{load_profile, save_profile};
use std::time::{Duration, Instant};

#[test]
fn persistence_recovers_from_bak_without_overwriting_it() {
    let dir = std::env::temp_dir().join(format!("fq_reg_bak_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let save = dir.join("save.json");
    let bak = dir.join("save.json.bak");

    let mut good = UserProfile::default();
    good.xp = 9999;
    std::fs::write(&bak, serde_json::to_string(&good).unwrap()).unwrap();
    std::fs::write(&save, "{CORRUPTED!!!").unwrap();

    let recovered = load_profile(Some(&save));
    assert_eq!(recovered.xp, 9999, "should recover from valid .bak");
    let bak_after = std::fs::read_to_string(&bak).unwrap();
    assert!(bak_after.contains("9999"), ".bak must never be overwritten with garbage");

    // Invalid UTF-8 primary should also recover from .bak
    std::fs::write(&save, [0xFFu8, 0xFE, 0xFD, 0x00]).unwrap();
    let recovered2 = load_profile(Some(&save));
    assert_eq!(recovered2.xp, 9999);

    // save_profile writes atomically and preserves valid data
    let mut updated = recovered2;
    updated.xp = 12345;
    save_profile(Some(&save), &updated).unwrap();
    assert_eq!(load_profile(Some(&save)).xp, 12345);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn layout_config_sanitizes_extreme_values_and_creates_parent_dir() {
    let dir = std::env::temp_dir().join(format!("fq_reg_layout_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("nested").join("ferris_layout.json");
    let bad = LayoutConfig {
        content_max_width: -500.0,
        sandbox_max_width: 99999.0,
        sandbox_list_width: -10.0,
        sandbox_editor_rows: 0,
        outer_padding: -5.0,
        card_padding: 200.0,
        card_gap: -3.0,
        corner_radius: 255,
        border_width: -10.0,
        body_font_size: 0.0,
        code_font_size: -5.0,
        heading_scale: 100.0,
        letter_spacing: -20.0,
        roadmap_columns: 0,
        ..LayoutConfig::default()
    };
    save_layout(&path, &bad).unwrap();
    let loaded = load_layout(&path);
    assert!(loaded.content_max_width >= 520.0);
    assert!(loaded.sandbox_max_width <= 1500.0);
    assert!(loaded.sandbox_list_width >= 180.0);
    assert!(loaded.sandbox_editor_rows >= 6);
    assert!(loaded.body_font_size >= 11.0);
    assert!(loaded.code_font_size >= 10.0);
    assert!(loaded.border_width >= 0.5);
    assert!(loaded.corner_radius <= 20);
    assert!(loaded.roadmap_columns >= 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn normalize_typed_code_edge_cases() {
    let code_ex = |accepted: &'static [&'static str]| Exercise {
        id: "t",
        prompt: "",
        kind: ExerciseKind::CodeType {
            context_code: None,
            placeholder: "",
            accepted,
        },
        explanation: "",
        hint: "",
    };

    // Real false negatives fixed: quote spacing
    assert!(check_answer(&code_ex(&["println!(\"Hi Rust\");"]), &UserAnswer::Text("println!( \"Hi Rust\");".into())).0);
    assert!(check_answer(&code_ex(&["edition = \"2024\""]), &UserAnswer::Text("edition=\"2024\"".into())).0);
    assert!(check_answer(&code_ex(&["edition = \"2024\""]), &UserAnswer::Text("edition =\"2024\"".into())).0);

    // Real false positives fixed: double semicolon & split multi-char operators
    assert!(!check_answer(&code_ex(&[";"]), &UserAnswer::Text(";;".into())).0);
    assert!(check_answer(&code_ex(&[";"]), &UserAnswer::Text(";".into())).0);
    assert!(!check_answer(&code_ex(&["x == 1"]), &UserAnswer::Text("x = = 1".into())).0);
    assert!(!check_answer(&code_ex(&["fn f() -> i32"]), &UserAnswer::Text("fn f() - > i32".into())).0);
    assert!(!check_answer(&code_ex(&["std::io::stdin()"]), &UserAnswer::Text("std : : io : : stdin()".into())).0);

    // Escaped backslash and char literal '"'
    assert!(check_answer(&code_ex(&["let a = \"\\\\\"; let x = 1;"]), &UserAnswer::Text("let a = \"\\\\\"; let x=1;".into())).0);
    assert!(check_answer(&code_ex(&["let q = '\"'; let x = 1;"]), &UserAnswer::Text("let q = '\"'; let x=1;".into())).0);
}

#[test]
fn advance_resets_stale_daily_xp_before_adding_new_xp() {
    let tracks = build_curriculum();
    let mut p = UserProfile::default();
    p.daily_xp = 50;
    p.last_active_day = 100;
    let mut s = LessonSession::from_lesson(&tracks[0].lessons[0]);
    s.exercises.truncate(1);
    let _ = s.submit_answer(&mut p, &UserAnswer::Choice(0), 105 * 86_400);
    let sum = s.advance(&mut p, &tracks, 34, 105 * 86_400).unwrap();
    assert_eq!(p.daily_xp, sum.total_xp);

    // Zero last_active_day with stale daily_xp also resets
    p.last_active_day = 0;
    p.daily_xp = 500;
    refresh_daily_state(&mut p, 105 * 86_400);
    assert_eq!(p.daily_xp, 0);
}

#[test]
fn procedural_reproducer_seeds_never_instant_win() {
    if rustc_version().is_none() {
        return;
    }
    let bad_cases = [
        (1u64, PuzzleArchetype::OptionDefault),
        (7963307300u64, PuzzleArchetype::OptionDefault),
        (92905251652u64, PuzzleArchetype::VecFilterSum),
        (172538324482u64, PuzzleArchetype::VecFilterSum),
        (315877855576u64, PuzzleArchetype::SliceMax),
        (321186727098u64, PuzzleArchetype::SliceMax),
    ];
    for (seed, arch) in bad_cases {
        let p = generate_puzzle(seed, Some(arch));
        let st = compile_and_run(&p.starter_code);
        let won = st.compiled
            && !st.timed_out
            && st.exit_code == Some(0)
            && st.stdout.trim() == p.expected_output_contains.trim();
        assert!(!won, "{arch:?} seed={seed} starter still won! stdout={:?} exp={:?}", st.stdout, p.expected_output_contains);
        let sol = compile_and_run(&p.solution_code);
        assert!(sol.compiled && sol.exit_code == Some(0) && sol.stdout.trim() == p.expected_output_contains.trim());
    }
}

#[test]
fn compiler_caps_stderr_handles_crlf_and_kills_grandchild() {
    if rustc_version().is_none() {
        return;
    }
    // 1. Massive compile stderr is capped
    let mut bad_src = String::from("fn main() {\n");
    for _ in 0..400 {
        bad_src.push_str("let _: i32 = \"nope\";\n");
    }
    bad_src.push('}');
    let err_res = compile_and_run(&bad_src);
    assert!(!err_res.compiled);
    assert!(err_res.stderr.len() <= 66 * 1024, "stderr uncapped: {}", err_res.stderr.len());

    // 2. CRLF normalized to LF
    let crlf_res = compile_and_run("fn main() { print!(\"a\\r\\nb\\r\\n\"); }");
    assert!(crlf_res.compiled && !crlf_res.stdout.contains('\r'));

    // 3. UTF-8 truncation does not produce replacement char
    let utf8_res = compile_and_run("fn main() { let s = format!(\"A{}\", \"🦀\".repeat(17000)); print!(\"{s}\"); }");
    assert!(utf8_res.compiled && !utf8_res.stdout.contains('\u{FFFD}'));

    // 4. Grandchild inheriting stdout/stderr does NOT hang past timeout
    let start = Instant::now();
    let hang_src = if cfg!(windows) {
        r#"fn main() {
            let _ = std::process::Command::new("cmd").args(["/C", "ping -n 15 127.0.0.1 >nul"]).spawn();
            loop {}
        }"#
    } else {
        r#"fn main() {
            let _ = std::process::Command::new("sh").args(["-c", "sleep 15"]).spawn();
            loop {}
        }"#
    };
    let hang_res = compile_and_run(hang_src);
    assert!(hang_res.timed_out);
    assert!(start.elapsed() < Duration::from_secs(11), "grandchild hung: {:?}", start.elapsed());
}
