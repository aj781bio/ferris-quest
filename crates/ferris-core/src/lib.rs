//! `ferris-core` — Platform-agnostic curriculum, gamification engine, syntax highlighter,
//! persistence, and optional `rustc` runner for FerrisQuest.

pub mod achievements;
pub mod compiler;
pub mod curriculum;
pub mod editor_config;
pub mod engine;
pub mod highlighter;
pub mod model;
pub mod persistence;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{ACHIEVEMENTS, evaluate_achievements};
    use crate::curriculum::{build_curriculum, sandbox_challenges, total_exercises, total_lessons};
    use crate::engine::{
        LessonSession, buy_shop_item, check_answer, rank_info, regen_hearts, HEART_REGEN_SECS,
    };
    use crate::model::{ExerciseKind, Pillar, ShopItemKind, UserAnswer, UserProfile};
    use std::collections::HashSet;

    #[test]
    fn curriculum_covers_all_rust_lang_learn_pillars_and_resources() {
        let tracks = build_curriculum();
        for pillar in Pillar::ALL {
            assert!(
                tracks.iter().any(|t| t.pillar == pillar),
                "Missing pillar {:?}",
                pillar
            );
        }
        let expected_ids = [
            "book-foundations",
            "book-ownership",
            "book-collections",
            "book-concurrency",
            "rust-by-example",
            "rustlings",
            "std-library",
            "edition-guide",
            "cargo-book",
            "rustdoc-book",
            "rustc-book",
            "error-index",
            "cli-book",
            "embedded-book",
            "the-reference",
            "rustonomicon",
            "unstable-book",
        ];
        for id in expected_ids {
            assert!(
                tracks.iter().any(|t| t.id == id),
                "Missing track {id}"
            );
        }
        assert_eq!(sandbox_challenges().len(), 34);
        assert_eq!(total_lessons(&tracks), 74);
        assert_eq!(total_exercises(&tracks), 210);
    }

    #[test]
    fn every_exercise_has_unique_id_and_valid_canonical_answer() {
        let tracks = build_curriculum();
        let mut lesson_ids = HashSet::new();
        let mut exercise_ids = HashSet::new();

        for track in &tracks {
            for lesson in &track.lessons {
                assert!(
                    lesson_ids.insert(lesson.id),
                    "Duplicate lesson id: {}",
                    lesson.id
                );
                assert!(!lesson.exercises.is_empty(), "Empty lesson: {}", lesson.id);

                for ex in &lesson.exercises {
                    assert!(
                        exercise_ids.insert(ex.id),
                        "Duplicate exercise id: {}",
                        ex.id
                    );
                    let canonical = match &ex.kind {
                        ExerciseKind::MultipleChoice {
                            options,
                            correct_index,
                            ..
                        }
                        | ExerciseKind::ErrorDiagnosis {
                            options,
                            correct_index,
                            ..
                        } => {
                            assert!(*correct_index < options.len(), "Bad index in {}", ex.id);
                            UserAnswer::Choice(*correct_index)
                        }
                        ExerciseKind::FillBlank {
                            template,
                            answers,
                            bank,
                        } => {
                            assert!(template.contains("___"), "Missing blank in {}", ex.id);
                            assert!(!answers.is_empty(), "No answer in {}", ex.id);
                            assert!(
                                bank.contains(&answers[0]),
                                "Canonical answer '{}' missing from bank in {}",
                                answers[0],
                                ex.id
                            );
                            UserAnswer::Text(answers[0].to_string())
                        }
                        ExerciseKind::CodeType { accepted, .. } => {
                            assert!(!accepted.is_empty(), "No accepted code in {}", ex.id);
                            UserAnswer::Text(accepted[0].to_string())
                        }
                        ExerciseKind::TokenOrder {
                            tokens,
                            correct_order,
                            ..
                        } => {
                            for &idx in *correct_order {
                                assert!(idx < tokens.len(), "Bad token idx in {}", ex.id);
                            }
                            UserAnswer::Order(correct_order.to_vec())
                        }
                        ExerciseKind::SpotTheLine {
                            lines,
                            correct_line,
                            ..
                        } => {
                            assert!(*correct_line < lines.len(), "Bad line idx in {}", ex.id);
                            UserAnswer::Line(*correct_line)
                        }
                        ExerciseKind::TrueFalse { answer, .. } => UserAnswer::Bool(*answer),
                    };

                    let (ok, _) = check_answer(ex, &canonical);
                    assert!(ok, "Canonical answer failed validation for {}", ex.id);
                }
            }
        }
    }

    #[test]
    fn full_lesson_session_awards_xp_crowns_and_achievements() {
        let tracks = build_curriculum();
        let sb = sandbox_challenges();
        let mut profile = UserProfile::default();
        let lesson = &tracks[0].lessons[0];
        let mut session = LessonSession::from_lesson(lesson);

        let now = 1_767_000_000;
        while let Some(ex) = session.current_exercise() {
            let ans = match &ex.kind {
                ExerciseKind::MultipleChoice { correct_index, .. }
                | ExerciseKind::ErrorDiagnosis { correct_index, .. } => {
                    UserAnswer::Choice(*correct_index)
                }
                ExerciseKind::FillBlank { answers, .. } => UserAnswer::Text(answers[0].to_string()),
                ExerciseKind::CodeType { accepted, .. } => UserAnswer::Text(accepted[0].to_string()),
                ExerciseKind::TokenOrder { correct_order, .. } => {
                    UserAnswer::Order(correct_order.to_vec())
                }
                ExerciseKind::SpotTheLine { correct_line, .. } => UserAnswer::Line(*correct_line),
                ExerciseKind::TrueFalse { answer, .. } => UserAnswer::Bool(*answer),
            };
            let fb = session.submit_answer(&mut profile, &ans, now).unwrap();
            assert!(fb.is_correct);
            session.advance(&mut profile, &tracks, sb.len(), now);
        }

        let summary = session.summary.expect("Summary should be populated");
        assert_eq!(summary.accuracy_pct, 100);
        assert_eq!(summary.crowns_earned, 3);
        assert!(profile.xp >= lesson.xp_reward);
        assert!(profile.achievements.contains("first-lesson"));
        assert!(profile.achievements.contains("perfect-lesson"));
        assert_eq!(profile.streak_days, 1);
    }

    #[test]
    fn shop_hearts_regen_and_rank_progression_work() {
        let mut profile = UserProfile::default();
        profile.hearts = 3;
        profile.last_heart_regen_epoch = 1000;
        assert!(regen_hearts(&mut profile, 1000 + HEART_REGEN_SECS));
        assert_eq!(profile.hearts, 4);

        assert!(buy_shop_item(&mut profile, ShopItemKind::HeartRefill).is_ok());
        assert_eq!(profile.hearts, 5);
        assert!(buy_shop_item(&mut profile, ShopItemKind::HeartRefill).is_err());

        let r1 = rank_info(0);
        let r2 = rank_info(120);
        assert_eq!(r1.level, 1);
        assert_eq!(r2.level, 2);

        let tracks = build_curriculum();
        assert!(!ACHIEVEMENTS.is_empty());
        let _ = evaluate_achievements(&mut profile, &tracks, 7);
    }

    #[test]
    fn sandbox_solutions_compile_and_pass() {
        if compiler::rustc_version().is_none() {
            return;
        }
        for ch in sandbox_challenges() {
            let res = compiler::compile_and_run(ch.solution_code);
            assert!(
                res.compiled,
                "Challenge {} failed to compile:\n{}",
                ch.id, res.stderr
            );
            assert!(
                res.stdout.contains(ch.expected_output_contains),
                "Challenge {} stdout '{}' did not contain '{}'",
                ch.id,
                res.stdout,
                ch.expected_output_contains
            );
        }
    }

    #[test]
    fn procedural_puzzles_compile_and_pass() {
        use curriculum::procedural::{PuzzleArchetype, generate_puzzle};
        // Fast structural check across 200 seeds per archetype + verify starter can't instant-win
        for arch in PuzzleArchetype::ALL {
            for s in 1u64..=200 {
                let seed = s * 7919 + arch as u64 * 131;
                let p = generate_puzzle(seed, Some(arch));
                assert!(!p.title.is_empty());
                assert!(!p.starter_code.is_empty());
                assert!(!p.expected_output_contains.is_empty());
                assert_ne!(p.starter_code, p.solution_code);
            }
        }
        if compiler::rustc_version().is_none() {
            return;
        }
        // Compile & verify every archetype passes AND starter fails (regression for OptionDefault, VecFilterSum, SliceMax!)
        for (i, arch) in PuzzleArchetype::ALL.iter().copied().enumerate() {
            let p = generate_puzzle(1000 + i as u64 * 37, Some(arch));
            let sol_res = compiler::compile_and_run(&p.solution_code);
            assert!(
                sol_res.compiled && !sol_res.timed_out && sol_res.exit_code == Some(0),
                "procedural {:?} failed to compile/run: stderr={}",
                arch,
                sol_res.stderr
            );
            assert_eq!(
                sol_res.stdout.trim(),
                p.expected_output_contains.trim(),
                "procedural {:?} stdout {:?} != {:?}",
                arch,
                sol_res.stdout,
                p.expected_output_contains
            );
            let st_res = compiler::compile_and_run(&p.starter_code);
            let starter_passed = st_res.compiled
                && !st_res.timed_out
                && st_res.exit_code == Some(0)
                && st_res.stdout.trim() == p.expected_output_contains.trim();
            assert!(
                !starter_passed,
                "procedural {:?} seed={} starter unexpectedly passed! stdout={:?} expected={:?}",
                arch,
                p.seed,
                st_res.stdout,
                p.expected_output_contains
            );
        }
    }

    #[test]
    fn profile_json_roundtrip() {
        let mut p = UserProfile::default();
        p.xp = 420;
        p.gems = 99;
        p.streak_days = 5;
        let json = serde_json::to_string(&p).unwrap();
        let p2: UserProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(p2.xp, 420);
        assert_eq!(p2.gems, 99);
        assert_eq!(p2.streak_days, 5);
    }

    #[test]
    fn highlighter_tokenizes_rust_keywords_macros_and_blanks() {
        let toks = highlighter::tokenize("let ___ = println!(\"hi\"); // ok");
        assert!(toks.iter().any(|t| t.kind == highlighter::TokenKind::Keyword && t.text == "let"));
        assert!(toks.iter().any(|t| t.kind == highlighter::TokenKind::Blank && t.text == "___"));
        assert!(toks.iter().any(|t| t.kind == highlighter::TokenKind::Macro && t.text == "println!"));
        assert!(toks.iter().any(|t| t.kind == highlighter::TokenKind::String && t.text == "\"hi\""));
        assert!(toks.iter().any(|t| t.kind == highlighter::TokenKind::Comment));

        // Regression tests: escaped quote, emoji char literal, else! not a macro
        let esc = highlighter::tokenize("let q = '\\''; let c = '🦀'; else! {}");
        assert!(esc.iter().any(|t| t.kind == highlighter::TokenKind::String && t.text == "'\\''"));
        assert!(esc.iter().any(|t| t.kind == highlighter::TokenKind::String && t.text == "'🦀'"));
        assert!(!esc.iter().any(|t| t.kind == highlighter::TokenKind::Macro));
    }

    #[test]
    fn regression_edge_cases_for_engine_and_persistence() {
        // 1. Wrong answers never lock the user out (no hearts/lives gating)
        let tracks = build_curriculum();
        let mut p = UserProfile::default();
        let mut s = LessonSession::from_lesson(&tracks[0].lessons[0]);
        s.exercises.truncate(1);
        let fb = s.submit_answer(&mut p, &UserAnswer::Text("WRONG".into()), 1_767_000_000).unwrap();
        assert!(!fb.is_correct);
        assert!(!fb.lost_heart);
        assert!(!s.out_of_hearts);
        assert!(engine::is_lesson_unlocked(&tracks, &p, "ub-3"));
        assert!(s.advance(&mut p, &tracks, 34, 1_767_000_000).is_some());

        // 2. Clock rollback clamps heart regen epoch and ignores future streak day
        p.last_heart_regen_epoch = 5000;
        assert!(!regen_hearts(&mut p, 1000));
        assert_eq!(p.last_heart_regen_epoch, 1000);
        p.streak_days = 5;
        p.last_active_day = 20_000;
        engine::mark_active_today(&mut p, 19_990 * 86_400);
        assert_eq!(p.streak_days, 5);
        assert_eq!(p.last_active_day, 20_000);

        // 3. Streak freeze is NOT wasted on a 0-day streak
        let mut fresh = UserProfile::default();
        fresh.streak_days = 0;
        fresh.streak_freezes = 1;
        fresh.last_active_day = 100;
        engine::refresh_daily_state(&mut fresh, 102 * 86_400);
        assert_eq!(fresh.streak_freezes, 1);

        // 4. Partial JSON preserves existing progress via #[serde(default)]
        let partial = r#"{"xp": 750, "gems": 123}"#;
        let loaded: UserProfile = serde_json::from_str(partial).unwrap();
        assert_eq!(loaded.xp, 750);
        assert_eq!(loaded.gems, 123);
        assert_eq!(loaded.max_hearts, 5);

        // 5. normalize_typed_code handles spacing around punctuation & single `;`
        let ex = model::Exercise {
            id: "tmp",
            prompt: "",
            kind: ExerciseKind::CodeType {
                context_code: None,
                placeholder: "",
                accepted: &["let x = 1;"],
            },
            explanation: "",
            hint: "",
        };
        assert!(check_answer(&ex, &UserAnswer::Text("let x=1".into())).0);
        assert!(!check_answer(&ex, &UserAnswer::Text("let x = 1;;;;".into())).0);

        // 6. Saturating XP & rank_info(u32::MAX) never overflow
        let r = rank_info(u32::MAX);
        assert_eq!(r.title, "Rustacean Grandmaster");
    }

    #[test]
    fn concurrent_sandbox_compiles_do_not_collide() {
        if compiler::rustc_version().is_none() {
            return;
        }
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let handles: Vec<_> = (0..4)
            .map(|i| {
                let b = std::sync::Arc::clone(&barrier);
                std::thread::spawn(move || {
                    b.wait();
                    let code = format!("fn main() {{ println!(\"ok-{i}\"); }}");
                    let res = compiler::compile_and_run(&code);
                    assert!(res.compiled, "Worker {i} failed: {}", res.stderr);
                    assert_eq!(res.exit_code, Some(0));
                    assert!(res.stdout.contains(&format!("ok-{i}")));
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }
}
