//! Structured Rectangular Learning Roadmap view — EVERY lesson across all 5 tiers
//! is open and playable from day one (zero locks, zero lives!).

use crate::app::AppAction;
use crate::theme::{Palette, bounded_frame, chunky_button, glossy_progress_bar, pill_badge, rgb};
use egui::{Color32, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::editor_config::ContentOverrides;
use ferris_core::model::{Pillar, Track, UserProfile};

pub fn render_learn_path(
    ui: &mut Ui,
    pal: &Palette,
    tracks: &[Track],
    profile: &UserProfile,
    overrides: &ContentOverrides,
    pillar_filter: &mut Option<Pillar>,
    roadmap_columns: usize,
) -> Option<AppAction> {
    let mut action = None;

    // Tier filter bar
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        if filter_tab(ui, pal, "All Tiers", pillar_filter.is_none(), pal.orange) {
            *pillar_filter = None;
        }
        for p in Pillar::ALL {
            let active = *pillar_filter == Some(p);
            let label = match p {
                Pillar::AbsoluteBasics => "0.5 · Python→Rust",
                Pillar::GetStarted => "1 · Get Started",
                Pillar::CoreDocs => "2 · Core Docs",
                Pillar::Domains => "3 · Domains",
                Pillar::MasterRust => "4 · Master",
            };
            if filter_tab(ui, pal, label, active, rgb(p.color_rgb())) {
                *pillar_filter = Some(p);
            }
        }
    });

    ui.add_space(pal.card_gap);

    // Highlight the first uncompleted lesson as the recommended NEXT step.
    let next_lesson_id: Option<&'static str> = tracks
        .iter()
        .flat_map(|t| &t.lessons)
        .find(|l| !profile.completed_lessons.contains_key(l.id))
        .map(|l| l.id);

    for pillar in Pillar::ALL {
        if let Some(f) = *pillar_filter
            && f != pillar
        {
            continue;
        }
        let accent = rgb(pillar.color_rgb());
        let accent_dark = rgb(pillar.dark_rgb());

        let demo_locked_tier = cfg!(feature = "demo") && pillar != Pillar::AbsoluteBasics;
        ui.add_space(6.0);
        let tier_frame = egui::Frame::new()
            .fill(pal.surface)
            .stroke(Stroke::new(pal.border_width, pal.border))
            .corner_radius(pal.radius())
            .inner_margin(Margin::symmetric(14, 10));
        bounded_frame(ui, tier_frame, |ui| {
            ui.horizontal_wrapped(|ui| {
                pill_badge(ui, overrides.pillar_badge(pillar), accent, Color32::WHITE);
                if demo_locked_tier {
                    pill_badge(ui, "FULL EDITION", pal.surface_alt, pal.text_muted);
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new(overrides.pillar_title(pillar))
                        .strong()
                        .size(pal.h(17.0))
                        .color(if demo_locked_tier { pal.text_muted } else { pal.text }),
                );
                ui.label(
                    RichText::new(format!("—  {}", overrides.pillar_subtitle(pillar)))
                        .size(pal.body_font_size - 1.5)
                        .color(pal.text_muted),
                );
            });
        });
        ui.add_space(pal.card_gap);

        for track in tracks.iter().filter(|t| t.pillar == pillar) {
            let done_count = track
                .lessons
                .iter()
                .filter(|l| profile.completed_lessons.contains_key(l.id))
                .count();
            let total_count = track.lessons.len().max(1);

            let track_frame = egui::Frame::new()
                .fill(accent.linear_multiply(if pal.dark_mode { 0.2 } else { 0.12 }))
                .stroke(Stroke::new(pal.border_width.max(1.2), accent))
                .corner_radius(pal.radius())
                .inner_margin(Margin::symmetric(14, 10));
            bounded_frame(ui, track_frame, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let btn_w = 112.0;
                    let text_w = (ui.available_width() - btn_w - 16.0).max(160.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{}  {}",
                                    track.icon,
                                    overrides.track_title(track.id, track.title)
                                ))
                                .strong()
                                .size(pal.h(16.0))
                                .color(pal.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{}  •  {done_count}/{total_count} lessons complete",
                                    overrides.track_source_name(track.id, track.source_name)
                                ))
                                .size(12.0)
                                .color(pal.text_muted),
                            );
                        },
                    );
                    if chunky_button(
                        ui,
                        if demo_locked_tier { "FULL" } else { "GUIDEBOOK" },
                        if demo_locked_tier { pal.surface_alt } else { accent },
                        if demo_locked_tier { pal.border } else { accent_dark },
                        if demo_locked_tier { pal.text_muted } else { Color32::WHITE },
                        Vec2::new(btn_w, 32.0),
                        true,
                    )
                    .clicked()
                    {
                        action = Some(if demo_locked_tier {
                            AppAction::OpenDemoUpsell
                        } else {
                            AppAction::OpenGuidebook(track.id.to_string())
                        });
                    }
                });
                ui.add_space(6.0);
                glossy_progress_bar(
                    ui,
                    done_count as f32 / total_count as f32,
                    5.0,
                    accent,
                    pal.surface_alt,
                );
            });

            ui.add_space(pal.card_gap * 0.8);

            let max_cols = roadmap_columns.clamp(1, 3);
            let cols = if ui.available_width() >= 820.0 {
                max_cols
            } else if ui.available_width() >= 560.0 {
                max_cols.min(2)
            } else {
                1
            };

            for (row_idx, chunk) in track.lessons.chunks(cols).enumerate() {
                ui.columns(cols, |columns| {
                    for (col_idx, lesson) in chunk.iter().enumerate() {
                        let ui = &mut columns[col_idx];
                        let num = row_idx * cols + col_idx + 1;
                        let progress = profile.completed_lessons.get(lesson.id);
                        let completed = progress.is_some();
                        let crowns = progress.map(|p| p.crowns).unwrap_or(0);
                        let is_next = next_lesson_id == Some(lesson.id);

                        let border = if is_next {
                            pal.orange
                        } else if completed {
                            pal.green
                        } else {
                            pal.border
                        };

                        let card = egui::Frame::new()
                            .fill(pal.surface)
                            .stroke(Stroke::new(
                                if is_next {
                                    pal.border_width.max(2.0)
                                } else {
                                    pal.border_width
                                },
                                border,
                            ))
                            .corner_radius(pal.radius())
                            .inner_margin(Margin::same(pal.card_padding.clamp(6.0, 28.0) as i8));

                        bounded_frame(ui, card, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let (badge_txt, badge_bg) = if demo_locked_tier {
                                    ("FULL", pal.surface_alt)
                                } else if completed {
                                    if crowns >= 3 {
                                        ("PERFECT", pal.gold)
                                    } else {
                                        ("DONE", pal.green)
                                    }
                                } else if is_next {
                                    ("NEXT", pal.orange)
                                } else {
                                    ("OPEN", pal.blue)
                                };
                                pill_badge(ui, format!("{num:02}"), pal.surface_alt, pal.text_muted);
                                pill_badge(
                                    ui,
                                    badge_txt,
                                    badge_bg,
                                    if demo_locked_tier { pal.text_muted } else { Color32::WHITE },
                                );
                                ui.label(
                                    RichText::new(format!("+{} XP", lesson.xp_reward))
                                        .strong()
                                        .size(11.5)
                                        .color(pal.gold),
                                );
                            });
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new(overrides.lesson_title(lesson.id, lesson.title))
                                    .strong()
                                    .size(pal.body_font_size + 0.5)
                                    .color(pal.text),
                            );
                            ui.label(
                                RichText::new(overrides.lesson_subtitle(lesson.id, lesson.subtitle))
                                    .size(pal.body_font_size - 2.0)
                                    .color(pal.text_muted),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                let stars = if completed {
                                    format!(
                                        "{}{}  {}%",
                                        "★".repeat(crowns as usize),
                                        "☆".repeat(3usize.saturating_sub(crowns as usize)),
                                        progress.map(|p| p.best_accuracy_pct).unwrap_or(0)
                                    )
                                } else {
                                    format!("{} tasks", lesson.exercises.len())
                                };
                                ui.label(
                                    RichText::new(stars)
                                        .size(11.5)
                                        .color(if completed { pal.gold } else { pal.text_muted }),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let btn_text = if demo_locked_tier {
                                            "FULL"
                                        } else if completed {
                                            "REVIEW"
                                        } else {
                                            "START"
                                        };
                                        let (bf, bb) = if demo_locked_tier {
                                            (pal.surface_alt, pal.border)
                                        } else if is_next {
                                            (pal.orange, pal.orange_dark)
                                        } else if completed {
                                            (pal.blue, pal.blue_dark)
                                        } else {
                                            (accent, accent_dark)
                                        };
                                        let bfg = if demo_locked_tier {
                                            pal.text_muted
                                        } else {
                                            Color32::WHITE
                                        };
                                        if chunky_button(
                                            ui,
                                            btn_text,
                                            bf,
                                            bb,
                                            bfg,
                                            Vec2::new(82.0, 28.0),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            action = Some(if demo_locked_tier {
                                                AppAction::OpenDemoUpsell
                                            } else {
                                                AppAction::StartLesson(lesson.id.to_string())
                                            });
                                        }
                                    },
                                );
                            });
                        });
                    }
                });
                ui.add_space(pal.card_gap * 0.8);
            }
            ui.add_space(pal.card_gap);
        }
    }

    action
}

fn filter_tab(ui: &mut Ui, pal: &Palette, text: &str, active: bool, accent: Color32) -> bool {
    let bg = if active { accent } else { pal.surface };
    let fg = if active { Color32::WHITE } else { pal.text_muted };
    let stroke = if active { accent } else { pal.border };
    let btn = egui::Button::new(RichText::new(text).color(fg).strong().size(12.0))
        .fill(bg)
        .stroke(Stroke::new(pal.border_width.max(1.0), stroke))
        .corner_radius(pal.radius());
    ui.add(btn).clicked()
}
