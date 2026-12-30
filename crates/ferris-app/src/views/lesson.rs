//! Full-focus interactive lesson player supporting all 7 exercise types!

use crate::app::LessonUiState;
use crate::theme::{
    FerrisMood, Palette, bounded_frame, card_frame, chunky_button, code_block, draw_ferris,
    glossy_progress_bar, option_card, pill_badge,
};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::editor_config::ContentOverrides;
use ferris_core::engine::LessonSession;
use ferris_core::model::{ExerciseKind, UserAnswer};

pub enum LessonEvent {
    Close,
    BeginFromIntro,
    Submit(UserAnswer),
    Continue,
}

pub fn render_lesson_player(
    ui: &mut Ui,
    pal: &Palette,
    session: &LessonSession,
    overrides: &ContentOverrides,
    state: &mut LessonUiState,
) -> Option<LessonEvent> {
    let mut event = None;

    // Lesson Complete celebration screen — exact centered geometry, zero stretching!
    if let Some(summary) = &session.summary {
        let total_w = ui.available_width();
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            draw_ferris(ui, 120.0, FerrisMood::Excited);
            ui.add_space(8.0);
            ui.label(
                RichText::new(if summary.accuracy_pct == 100 {
                    "PERFECT LESSON! 🎉"
                } else {
                    "Lesson Complete!"
                })
                .strong()
                .size(pal.h(28.0))
                .color(pal.gold),
            );
            ui.label(
                RichText::new(overrides.lesson_title(&session.lesson_id, &summary.lesson_title))
                    .size(pal.body_font_size + 1.5)
                    .color(pal.text_muted),
            );
        });

        ui.add_space(18.0);

        // Centered fixed-width rectangular stat tiles (NO GEMS — shop removed!)
        let tile_count = if summary.is_practice { 2 } else { 3 };
        let gap = 12.0;
        let max_tile_w = 148.0;
        let row_fit = (total_w - gap * (tile_count - 1) as f32) / tile_count as f32;
        let tile_w = row_fit.clamp(76.0, max_tile_w);
        let row_w = tile_w * tile_count as f32 + gap * (tile_count - 1) as f32;
        let row_pad = ((total_w - row_w) * 0.5).max(0.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if row_pad > 0.0 {
                ui.add_space(row_pad);
            }
            stat_tile(
                ui,
                pal,
                tile_w,
                "TOTAL XP",
                &format!("+{}", summary.total_xp),
                pal.gold,
            );
            ui.add_space(gap);
            stat_tile(
                ui,
                pal,
                tile_w,
                "ACCURACY",
                &format!("{}%", summary.accuracy_pct),
                if summary.accuracy_pct == 100 {
                    pal.green
                } else {
                    pal.blue
                },
            );
            if !summary.is_practice {
                ui.add_space(gap);
                let stars = format!(
                    "{}{}",
                    "★".repeat(summary.crowns_earned as usize),
                    "☆".repeat(3usize.saturating_sub(summary.crowns_earned as usize))
                );
                stat_tile(ui, pal, tile_w, "MASTERY", &stars, pal.orange);
            }
        });

        ui.add_space(16.0);

        // Centered, clamped XP Breakdown card
        let card_w = total_w.min(468.0);
        let card_pad = ((total_w - card_w) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if card_pad > 0.0 {
                ui.add_space(card_pad);
            }
            ui.allocate_ui_with_layout(
                Vec2::new(card_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(card_w);
                    ui.set_min_width(card_w);
                    bounded_frame(ui, card_frame(pal), |ui| {
                        ui.label(
                            RichText::new("XP Breakdown")
                                .strong()
                                .size(pal.body_font_size + 0.5)
                                .color(pal.text),
                        );
                        ui.add_space(6.0);
                        xp_row(ui, pal, "Base reward", summary.base_xp);
                        if summary.combo_bonus_xp > 0 {
                            xp_row(ui, pal, "Combo streak bonus", summary.combo_bonus_xp);
                        }
                        if summary.perfect_bonus_xp > 0 {
                            xp_row(ui, pal, "Zero-mistake perfect bonus", summary.perfect_bonus_xp);
                        }
                    });
                },
            );
        });

        if let Some(lvl) = summary.leveled_up_to {
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                pill_badge(
                    ui,
                    format!("🎊  LEVEL UP! You reached Level {lvl}!"),
                    pal.purple,
                    Color32::WHITE,
                );
            });
        }

        if !summary.new_achievements.is_empty() {
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                for ach in &summary.new_achievements {
                    pill_badge(
                        ui,
                        format!("🏅 Achievement Unlocked: {ach}"),
                        pal.gold,
                        if pal.dark_mode {
                            Color32::from_rgb(35, 25, 0)
                        } else {
                            Color32::WHITE
                        },
                    );
                    ui.add_space(4.0);
                }
            });
        }

        ui.add_space(22.0);
        ui.vertical_centered(|ui| {
            if chunky_button(
                ui,
                "CONTINUE",
                pal.green,
                pal.green_dark,
                Color32::WHITE,
                Vec2::new(240.0, 46.0),
                true,
            )
            .clicked()
                || (!ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                event = Some(LessonEvent::Close);
            }
        });
        return event;
    }

    // Top Lesson Header Bar (Close, Progress bar, Combo — NO hearts/lives!)
    ui.horizontal(|ui| {
        if ui
            .button(RichText::new("✕").size(16.0).strong().color(pal.text_muted))
            .on_hover_text("Exit lesson (Esc)")
            .clicked()
        {
            event = Some(LessonEvent::Close);
        }
        ui.add_space(8.0);
        let reserve = if session.combo >= 2 { 84.0 } else { 10.0 };
        ui.allocate_ui_with_layout(
            Vec2::new((ui.available_width() - reserve).max(80.0), 18.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                glossy_progress_bar(
                    ui,
                    session.progress_fraction(),
                    10.0,
                    pal.orange,
                    pal.surface_alt,
                );
            },
        );
        if session.combo >= 2 {
            ui.add_space(8.0);
            pill_badge(ui, format!("{}× COMBO", session.combo), pal.orange, Color32::WHITE);
        }
    });

    ui.add_space(18.0);

    // 4. Optional bite-sized Concept Intro card before first exercise!
    if session.show_concept_intro {
        if let Some(note) = &session.concept_note {
            let live_title = overrides.lesson_title(&session.lesson_id, &session.lesson_title);
            let live_note = overrides.lesson_concept_note(&session.lesson_id, note);
            bounded_frame(ui, card_frame(pal), |ui| {
                ui.horizontal_wrapped(|ui| {
                    draw_ferris(ui, 64.0, FerrisMood::Happy);
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        pill_badge(ui, "QUICK CONCEPT", pal.blue, Color32::WHITE);
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(live_title)
                                .strong()
                                .size(pal.h(21.0))
                                .color(pal.text),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.label(RichText::new(live_note).size(pal.body_font_size + 1.0).color(pal.text));
                if let Some(code) = &session.concept_code {
                    ui.add_space(12.0);
                    code_block(ui, pal, code, pal.code_font_size);
                }
                ui.add_space(18.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chunky_button(
                        ui,
                        "GOT IT — START →",
                        pal.orange,
                        pal.orange_dark,
                        Color32::WHITE,
                        Vec2::new(200.0, 44.0),
                        true,
                    )
                    .clicked()
                        || (!ui.ctx().egui_wants_keyboard_input()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        event = Some(LessonEvent::BeginFromIntro);
                    }
                });
            });
            return event;
        }
    }

    // 5. Active Exercise Content
    let Some(ex) = session.current_exercise() else {
        return event;
    };

    let locked = session.last_feedback.is_some();
    let mut ready_answer: Option<UserAnswer> = None;
    const SHORTCUTS: [&str; 4] = ["1", "2", "3", "4"];

    ui.vertical(|ui| {
        let live_prompt = overrides.exercise_prompt(ex.id, ex.prompt);
        let live_hint = overrides.exercise_hint(ex.id, ex.hint);

        // Exercise badge + prompt
        ui.horizontal_wrapped(|ui| {
            let (badge, bcol) = match &ex.kind {
                ExerciseKind::MultipleChoice { .. } => ("MULTIPLE CHOICE", pal.blue),
                ExerciseKind::FillBlank { .. } => ("TYPE IN BLANK", pal.orange),
                ExerciseKind::CodeType { .. } => ("TYPE THE CODE", pal.orange),
                ExerciseKind::TokenOrder { .. } => ("ORDER TOKENS", pal.blue_dark),
                ExerciseKind::SpotTheLine { .. } => ("SPOT THE BUG", pal.red),
                ExerciseKind::ErrorDiagnosis { error_code, .. } => (*error_code, pal.red),
                ExerciseKind::TrueFalse { .. } => ("TRUE OR FALSE", pal.blue),
            };
            pill_badge(ui, badge, bcol, Color32::WHITE);
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Question {} of {}",
                    session.current_index + 1,
                    session.exercises.len()
                ))
                .size(12.5)
                .color(pal.text_muted),
            );
            if !locked
                && ui
                    .button(
                        RichText::new(if state.show_hint {
                            "Hide Hint"
                        } else {
                            "Hint"
                        })
                        .size(12.0),
                    )
                    .clicked()
            {
                state.show_hint = !state.show_hint;
            }
        });

        ui.add_space(10.0);
        ui.label(
            RichText::new(live_prompt)
                .strong()
                .size(pal.h(20.0))
                .color(pal.text),
        );

        if state.show_hint && !locked {
            ui.add_space(8.0);
            let h_frame = egui::Frame::new()
                .fill(pal.gold.linear_multiply(0.14))
                .stroke(Stroke::new(pal.border_width, pal.gold))
                .corner_radius(pal.radius())
                .inner_margin(Margin::symmetric(12, 8));
            bounded_frame(ui, h_frame, |ui| {
                ui.label(
                    RichText::new(format!("Hint: {live_hint}"))
                        .size(pal.body_font_size - 0.5)
                        .color(pal.gold),
                );
            });
        }

        ui.add_space(16.0);

        match &ex.kind {
            ExerciseKind::MultipleChoice {
                code,
                options,
                correct_index,
            } => {
                if let Some(c) = code {
                    code_block(ui, pal, c, 14.5);
                    ui.add_space(14.0);
                }
                for (i, opt) in options.iter().enumerate() {
                    let chosen = state.selected_choice == Some(i);
                    let highlight = if let Some(fb) = &session.last_feedback {
                        if i == *correct_index {
                            Some(true)
                        } else if chosen && !fb.is_correct {
                            Some(false)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if option_card(ui, pal, SHORTCUTS[i.min(3)], opt, chosen, highlight).clicked()
                        && !locked
                    {
                        state.selected_choice = Some(i);
                    }
                    ui.add_space(8.0);
                }
                ready_answer = state.selected_choice.map(UserAnswer::Choice);
            }

            ExerciseKind::ErrorDiagnosis {
                error_code: _,
                diagnostic,
                options,
                correct_index,
            } => {
                // Authentic rustc terminal output panel (bounded!)
                let diag_frame = egui::Frame::new()
                    .fill(Color32::from_rgb(24, 16, 20))
                    .stroke(Stroke::new(1.5, pal.red))
                    .corner_radius(pal.radius())
                    .inner_margin(Margin::same(12));
                bounded_frame(ui, diag_frame, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt(("diag_scroll", ex.id))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(*diagnostic)
                                    .monospace()
                                    .size(pal.code_font_size - 0.5)
                                    .color(Color32::from_rgb(255, 195, 190)),
                            );
                        });
                });
                ui.add_space(14.0);
                for (i, opt) in options.iter().enumerate() {
                    let chosen = state.selected_choice == Some(i);
                    let highlight = if let Some(fb) = &session.last_feedback {
                        if i == *correct_index {
                            Some(true)
                        } else if chosen && !fb.is_correct {
                            Some(false)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if option_card(ui, pal, SHORTCUTS[i.min(3)], opt, chosen, highlight).clicked()
                        && !locked
                    {
                        state.selected_choice = Some(i);
                    }
                    ui.add_space(8.0);
                }
                ready_answer = state.selected_choice.map(UserAnswer::Choice);
            }

            ExerciseKind::FillBlank {
                template,
                answers: _,
                bank,
            } => {
                let preview = if state.text_input.trim().is_empty() {
                    template.to_string()
                } else {
                    template.replace("___", state.text_input.trim())
                };
                code_block(ui, pal, &preview, 15.5);
                ui.add_space(14.0);

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Type answer:").strong().color(pal.text_muted));
                    let w = ui.available_width().clamp(140.0, 280.0);
                    let resp = ui.add_enabled(
                        !locked,
                        egui::TextEdit::singleline(&mut state.text_input)
                            .font(egui::FontId::monospace(pal.code_font_size + 1.0))
                            .hint_text("type the missing Rust code...")
                            .desired_width(w),
                    );
                    if !locked && state.focus_input {
                        resp.request_focus();
                        state.focus_input = false;
                    }
                    if resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        && !state.text_input.trim().is_empty()
                    {
                        event = Some(LessonEvent::Submit(UserAnswer::Text(
                            state.text_input.clone(),
                        )));
                    }
                });

                ui.add_space(10.0);
                if !locked {
                    if ui
                        .button(
                            RichText::new(if state.show_chips {
                                "Hide word hints"
                            } else {
                                "Need word hints?"
                            })
                            .size(12.0),
                        )
                        .clicked()
                    {
                        state.show_chips = !state.show_chips;
                    }
                }
                if state.show_chips && !locked {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for chip in *bank {
                            let active = state.text_input.trim() == *chip;
                            let btn = egui::Button::new(
                                RichText::new(*chip)
                                    .monospace()
                                    .strong()
                                    .size(13.5)
                                    .color(if active { Color32::WHITE } else { pal.text }),
                            )
                            .fill(if active { pal.orange } else { pal.surface })
                            .stroke(Stroke::new(
                                1.2,
                                if active { pal.orange } else { pal.border },
                            ))
                            .corner_radius(CornerRadius::same(3));
                            if ui.add_enabled(!locked, btn).clicked() {
                                state.text_input = (*chip).to_string();
                            }
                        }
                    });
                }

                if !state.text_input.trim().is_empty() {
                    ready_answer = Some(UserAnswer::Text(state.text_input.clone()));
                }
            }

            ExerciseKind::CodeType {
                context_code,
                placeholder,
                accepted: _,
            } => {
                if let Some(ctx_code) = context_code {
                    let preview = if state.text_input.trim().is_empty() {
                        ctx_code.to_string()
                    } else {
                        ctx_code.replace("___", state.text_input.trim())
                    };
                    code_block(ui, pal, &preview, 15.0);
                    ui.add_space(14.0);
                }

                ui.label(
                    RichText::new("Type your answer directly (press Enter to check):")
                        .size(13.0)
                        .color(pal.text_muted),
                );
                ui.add_space(6.0);
                let code_frame = egui::Frame::new()
                    .fill(pal.code_bg)
                    .stroke(Stroke::new(1.5, pal.orange))
                    .corner_radius(pal.radius())
                    .inner_margin(Margin::symmetric(12, 10));
                bounded_frame(ui, code_frame, |ui| {
                    let resp = ui.add_enabled(
                        !locked,
                        egui::TextEdit::singleline(&mut state.text_input)
                            .font(egui::FontId::monospace(pal.code_font_size + 1.5))
                            .text_color(Color32::from_rgb(236, 243, 250))
                            .hint_text(*placeholder)
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY),
                    );
                    if !locked && state.focus_input {
                        resp.request_focus();
                        state.focus_input = false;
                    }
                    if resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        && !state.text_input.trim().is_empty()
                    {
                        event = Some(LessonEvent::Submit(UserAnswer::Text(
                            state.text_input.clone(),
                        )));
                    }
                });

                if !state.text_input.trim().is_empty() {
                    ready_answer = Some(UserAnswer::Text(state.text_input.clone()));
                }
            }

            ExerciseKind::TokenOrder {
                instruction,
                tokens,
                correct_order: _,
                join_with,
            } => {
                ui.label(RichText::new(*instruction).size(14.0).color(pal.text_muted));
                ui.add_space(8.0);

                // Answer assembly slot (bounded!)
                let slot_frame = egui::Frame::new()
                    .fill(pal.code_bg)
                    .stroke(Stroke::new(pal.border_width, pal.border))
                    .corner_radius(pal.radius())
                    .inner_margin(Margin::same(12));
                bounded_frame(ui, slot_frame, |ui| {
                    ui.set_min_height(48.0);
                        if state.token_order.is_empty() {
                            ui.label(
                                RichText::new("Tap tokens below to assemble your answer…")
                                    .italics()
                                    .color(pal.text_muted),
                            );
                        } else {
                            let sep_newline = join_with.contains('\n');
                            if sep_newline {
                                ui.vertical(|ui| {
                                    let mut remove_pos = None;
                                    for (pos, &idx) in state.token_order.iter().enumerate() {
                                        let btn = egui::Button::new(
                                            RichText::new(tokens[idx])
                                                .monospace()
                                                .size(14.0)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(pal.blue_dark)
                                        .corner_radius(CornerRadius::same(8));
                                        if ui.add_enabled(!locked, btn).clicked() {
                                            remove_pos = Some(pos);
                                        }
                                    }
                                    if let Some(p) = remove_pos {
                                        state.token_order.remove(p);
                                    }
                                });
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    let mut remove_pos = None;
                                    for (pos, &idx) in state.token_order.iter().enumerate() {
                                        let btn = egui::Button::new(
                                            RichText::new(tokens[idx])
                                                .monospace()
                                                .size(14.0)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(pal.blue_dark)
                                        .corner_radius(CornerRadius::same(8));
                                        if ui.add_enabled(!locked, btn).clicked() {
                                            remove_pos = Some(pos);
                                        }
                                    }
                                    if let Some(p) = remove_pos {
                                        state.token_order.remove(p);
                                    }
                                });
                            }
                        }
                    });

                ui.add_space(12.0);
                // Word bank chips
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for (idx, tok) in tokens.iter().enumerate() {
                        if tok.is_empty() {
                            continue;
                        }
                        let used = state.token_order.contains(&idx);
                        let btn = egui::Button::new(
                            RichText::new(*tok).monospace().strong().size(14.0).color(
                                if used { pal.text_muted } else { pal.text },
                            ),
                        )
                        .fill(if used { pal.surface_alt } else { pal.surface })
                        .stroke(Stroke::new(1.5, pal.border))
                        .corner_radius(CornerRadius::same(10));
                        if ui.add_enabled(!locked && !used, btn).clicked() {
                            state.token_order.push(idx);
                        }
                    }
                    if !state.token_order.is_empty() && !locked && ui.button("Clear").clicked() {
                        state.token_order.clear();
                    }
                });

                if !state.token_order.is_empty() {
                    ready_answer = Some(UserAnswer::Order(state.token_order.clone()));
                }
            }

            ExerciseKind::SpotTheLine {
                lines,
                correct_line,
                compiler_note: _,
            } => {
                ui.label(
                    RichText::new("Click the exact line below that triggers the issue:")
                        .size(13.5)
                        .color(pal.text_muted),
                );
                ui.add_space(8.0);
                let lines_frame = egui::Frame::new()
                    .fill(pal.code_bg)
                    .stroke(Stroke::new(pal.border_width, pal.border))
                    .corner_radius(pal.radius())
                    .inner_margin(Margin::same(10));
                bounded_frame(ui, lines_frame, |ui| {
                    for (i, line) in lines.iter().enumerate() {
                        let selected = state.selected_line == Some(i);
                        let mut bg = if let Some(fb) = &session.last_feedback {
                            if i == *correct_line {
                                pal.green.linear_multiply(0.28)
                            } else if selected && !fb.is_correct {
                                pal.red.linear_multiply(0.28)
                            } else {
                                Color32::TRANSPARENT
                            }
                        } else if selected {
                            pal.orange.linear_multiply(0.26)
                        } else {
                            Color32::TRANSPARENT
                        };
                        let border = if let Some(fb) = &session.last_feedback {
                            if i == *correct_line {
                                pal.green
                            } else if selected && !fb.is_correct {
                                pal.red
                            } else {
                                Color32::TRANSPARENT
                            }
                        } else if selected {
                            pal.orange
                        } else {
                            Color32::TRANSPARENT
                        };
                        let row_id = ui.scope_id().with(("spot_row", ex.id, i));
                        let was_hovered = ui.ctx().memory(|m| m.data.get_temp::<bool>(row_id)).unwrap_or(false);
                        if was_hovered && !locked && !selected {
                            bg = pal.blue.linear_multiply(0.14);
                        }

                        let rf = egui::Frame::new()
                            .fill(bg)
                            .stroke(Stroke::new(1.2, border))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(Margin::symmetric(8, 5));
                        let resp = bounded_frame(ui, rf, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{:>2}", i + 1))
                                        .monospace()
                                        .color(pal.text_muted),
                                );
                                ui.add_space(10.0);
                                ui.label(crate::theme::highlight_rust_job_tracked(
                                    line,
                                    pal.code_font_size,
                                    pal.letter_spacing,
                                ));
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                        ui.ctx().memory_mut(|m| m.data.insert_temp(row_id, resp.hovered()));
                        if resp.hovered() && !locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() && !locked {
                            state.selected_line = Some(i);
                        }
                    }
                });
                ready_answer = state.selected_line.map(UserAnswer::Line);
            }

            ExerciseKind::TrueFalse {
                statement_code,
                answer: truth,
            } => {
                if let Some(c) = statement_code {
                    code_block(ui, pal, c, 15.0);
                    ui.add_space(14.0);
                }
                ui.columns(2, |cols| {
                    let t_sel = state.selected_bool == Some(true);
                    let f_sel = state.selected_bool == Some(false);
                    let t_hl = session.last_feedback.as_ref().and_then(|fb| {
                        if *truth {
                            Some(true)
                        } else if t_sel && !fb.is_correct {
                            Some(false)
                        } else {
                            None
                        }
                    });
                    let f_hl = session.last_feedback.as_ref().and_then(|fb| {
                        if !*truth {
                            Some(true)
                        } else if f_sel && !fb.is_correct {
                            Some(false)
                        } else {
                            None
                        }
                    });
                    if option_card(&mut cols[0], pal, "1", "TRUE", t_sel, t_hl).clicked() && !locked {
                        state.selected_bool = Some(true);
                    }
                    if option_card(&mut cols[1], pal, "2", "FALSE", f_sel, f_hl).clicked() && !locked {
                        state.selected_bool = Some(false);
                    }
                });
                ready_answer = state.selected_bool.map(UserAnswer::Bool);
            }
        }

        // Keyboard shortcuts: 1-4 pick options, Enter submits/continues!
        if !locked {
            if let Some(idx) = pressed_digit_key(ui) {
                match &ex.kind {
                    ExerciseKind::MultipleChoice { options, .. }
                    | ExerciseKind::ErrorDiagnosis { options, .. } => {
                        if idx < options.len() {
                            state.selected_choice = Some(idx);
                            ready_answer = Some(UserAnswer::Choice(idx));
                        }
                    }
                    ExerciseKind::TrueFalse { .. } => {
                        if idx == 0 {
                            state.selected_bool = Some(true);
                            ready_answer = Some(UserAnswer::Bool(true));
                        } else if idx == 1 {
                            state.selected_bool = Some(false);
                            ready_answer = Some(UserAnswer::Bool(false));
                        }
                    }
                    _ => {}
                }
            }
        }

        ui.add_space(22.0);

        // 6. Iconic Duolingo Bottom Feedback Drawer / Action Bar
        if let Some(fb) = &session.last_feedback {
            let (bg, border, heading, fg, mood) = if fb.is_correct {
                (
                    pal.green.linear_multiply(0.16),
                    pal.green,
                    format!("Correct!  +{} XP", fb.xp_gained),
                    pal.green,
                    FerrisMood::Excited,
                )
            } else {
                (
                    pal.red.linear_multiply(0.16),
                    pal.red,
                    "Not quite — try noting the explanation below".to_string(),
                    pal.red,
                    FerrisMood::Oops,
                )
            };
            let live_expl = overrides.exercise_explanation(ex.id, &fb.explanation);
            let fb_frame = egui::Frame::new()
                .fill(bg)
                .stroke(Stroke::new(1.8, border))
                .corner_radius(pal.radius())
                .inner_margin(Margin::same(14));
            let (c_fill, c_bevel) = if fb.is_correct {
                (pal.green, pal.green_dark)
            } else {
                (pal.red, pal.red_dark)
            };
            bounded_frame(ui, fb_frame, |ui| {
                let wide = ui.available_width() >= 520.0;
                let btn_w = 156.0;
                if wide {
                    ui.horizontal(|ui| {
                        let text_w = (ui.available_width() - 74.0 - btn_w - 18.0).max(160.0);
                        draw_ferris(ui, 56.0, mood);
                        ui.add_space(8.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(text_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.label(RichText::new(&heading).strong().size(pal.h(17.5)).color(fg));
                                if !fb.is_correct {
                                    ui.label(
                                        RichText::new(format!("Expected: {}", fb.expected_summary))
                                            .strong()
                                            .size(pal.body_font_size - 0.5)
                                            .color(pal.text),
                                    );
                                }
                                ui.label(
                                    RichText::new(live_expl)
                                        .size(pal.body_font_size - 0.5)
                                        .color(pal.text_muted),
                                );
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if chunky_button(
                                ui,
                                "CONTINUE →",
                                c_fill,
                                c_bevel,
                                Color32::WHITE,
                                Vec2::new(btn_w, 42.0),
                                true,
                            )
                            .clicked()
                            {
                                event = Some(LessonEvent::Continue);
                            }
                        });
                    });
                } else {
                    ui.label(RichText::new(&heading).strong().size(pal.h(17.0)).color(fg));
                    if !fb.is_correct {
                        ui.label(
                            RichText::new(format!("Expected: {}", fb.expected_summary))
                                .strong()
                                .size(pal.body_font_size - 0.5)
                                .color(pal.text),
                        );
                    }
                    ui.label(
                        RichText::new(live_expl)
                            .size(pal.body_font_size - 0.5)
                            .color(pal.text_muted),
                    );
                    ui.add_space(10.0);
                    if chunky_button(
                        ui,
                        "CONTINUE →",
                        c_fill,
                        c_bevel,
                        Color32::WHITE,
                        Vec2::new(ui.available_width(), 42.0),
                        true,
                    )
                    .clicked()
                    {
                        event = Some(LessonEvent::Continue);
                    }
                }
                if !ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    event = Some(LessonEvent::Continue);
                }
            });
        } else {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can_submit = ready_answer.is_some();
                    if chunky_button(
                        ui,
                        "CHECK",
                        pal.orange,
                        pal.orange_dark,
                        Color32::WHITE,
                        Vec2::new(160.0, 44.0),
                        can_submit,
                    )
                    .clicked()
                        || (event.is_none()
                            && !ui.ctx().egui_wants_keyboard_input()
                            && can_submit
                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        if let Some(ans) = ready_answer {
                            event = Some(LessonEvent::Submit(ans));
                        }
                    }
                });
            });
        }
    });

    event
}

fn pressed_digit_key(ui: &Ui) -> Option<usize> {
    if ui.ctx().egui_wants_keyboard_input() {
        return None;
    }
    ui.input(|i| {
        if i.key_pressed(egui::Key::Num1) {
            Some(0)
        } else if i.key_pressed(egui::Key::Num2) {
            Some(1)
        } else if i.key_pressed(egui::Key::Num3) {
            Some(2)
        } else if i.key_pressed(egui::Key::Num4) {
            Some(3)
        } else {
            None
        }
    })
}

/// Fixed-width rectangular stat tile — immune to `vertical_centered` stretching!
fn stat_tile(ui: &mut Ui, pal: &Palette, width: f32, title: &str, value: &str, accent: Color32) {
    let pad = Vec2::new(12.0, 12.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 72.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, pal.radius(), pal.surface);
    p.rect_stroke(
        rect,
        pal.radius(),
        Stroke::new(pal.border_width.max(1.5), accent),
        egui::StrokeKind::Inside,
    );
    p.text(
        egui::Pos2::new(rect.center().x, rect.min.y + pad.y + 8.0),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(11.0),
        accent,
    );
    p.text(
        egui::Pos2::new(rect.center().x, rect.max.y - pad.y - 12.0),
        egui::Align2::CENTER_CENTER,
        value,
        egui::FontId::proportional(20.0),
        pal.text,
    );
}

fn xp_row(ui: &mut Ui, pal: &Palette, label: &str, val: u32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.5).color(pal.text_muted));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("+{val} XP")).strong().color(pal.gold));
        });
    });
}
