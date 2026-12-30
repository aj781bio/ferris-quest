//! Progress & Achievements, Settings/About, Docs Hub (https://rust-lang.org/learn/),
//! and the Track Guidebook modal — all using `bounded_frame` so nothing overflows right.

use crate::app::AppAction;
use crate::theme::{
    Palette, bounded_frame, card_frame, code_block, glossy_progress_bar, pill_badge, rgb,
};
use egui::{Color32, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::achievements::ACHIEVEMENTS;
use ferris_core::curriculum::total_lessons;
use ferris_core::editor_config::ContentOverrides;
use ferris_core::engine::rank_info;
use ferris_core::model::{Pillar, Track, UserProfile};

pub fn render_quests_view(
    ui: &mut Ui,
    pal: &Palette,
    profile: &UserProfile,
    tracks: &[Track],
) -> Option<AppAction> {
    let mut action = None;
    let rank = rank_info(profile.xp);

    ui.label(
        RichText::new("Progress & Achievements")
            .strong()
            .size(pal.h(24.0))
            .color(pal.text),
    );
    ui.add_space(pal.card_gap);

    // Level & Rank banner
    bounded_frame(ui, card_frame(pal), |ui| {
        ui.horizontal_wrapped(|ui| {
            pill_badge(
                ui,
                format!("LEVEL {}", rank.level),
                pal.blue,
                Color32::WHITE,
            );
            ui.add_space(6.0);
            ui.label(RichText::new(rank.title).strong().size(pal.h(19.0)).color(pal.text));
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("{} Total XP", profile.xp))
                    .strong()
                    .size(pal.body_font_size + 1.0)
                    .color(pal.gold),
            );
        });
        ui.add_space(8.0);
        glossy_progress_bar(
            ui,
            rank.xp_into_level as f32 / rank.xp_for_next_level.max(1) as f32,
            10.0,
            pal.orange,
            pal.surface_alt,
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{} / {} XP to Level {}",
                rank.xp_into_level,
                rank.xp_for_next_level,
                rank.level + 1
            ))
            .size(12.0)
            .color(pal.text_muted),
        );
    });

    ui.add_space(pal.card_gap);

    // Daily Goal Card
    bounded_frame(ui, card_frame(pal), |ui| {
        let done = profile.daily_xp >= profile.daily_goal_xp;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Daily Goal")
                    .strong()
                    .size(pal.h(16.5))
                    .color(pal.text),
            );
            pill_badge(
                ui,
                if done {
                    "COMPLETE".to_string()
                } else {
                    format!("{}/{} XP", profile.daily_xp, profile.daily_goal_xp)
                },
                if done { pal.green } else { pal.orange },
                Color32::WHITE,
            );
        });
        ui.add_space(8.0);
        glossy_progress_bar(
            ui,
            (profile.daily_xp as f32 / profile.daily_goal_xp.max(1) as f32).min(1.0),
            9.0,
            if done { pal.green } else { pal.orange },
            pal.surface_alt,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "Current Streak: {} day(s)  •  Best Streak: {} day(s)",
                profile.streak_days, profile.longest_streak
            ))
            .size(pal.body_font_size - 1.0)
            .color(pal.text_muted),
        );
    });

    ui.add_space(pal.card_gap);

    let total = total_lessons(tracks);
    let completed = profile.completed_lessons.len();
    ui.label(
        RichText::new(format!(
            "Achievements ({}/{})  •  Curriculum {completed}/{total} lessons",
            profile.achievements.len(),
            ACHIEVEMENTS.len()
        ))
        .strong()
        .size(pal.h(16.5))
        .color(pal.text),
    );
    ui.add_space(8.0);

    for ach in ACHIEVEMENTS {
        let unlocked = profile.achievements.contains(ach.id);
        let border = if unlocked { pal.gold } else { pal.border };
        let frame = egui::Frame::new()
            .fill(if unlocked {
                pal.gold.linear_multiply(0.1)
            } else {
                pal.surface
            })
            .stroke(Stroke::new(pal.border_width, border))
            .corner_radius(pal.radius())
            .inner_margin(Margin::symmetric(14, 10));
        bounded_frame(ui, frame, |ui| {
            let row_avail = ui.available_width();
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(if unlocked { ach.icon } else { "○" })
                        .size(20.0)
                        .color(if unlocked { pal.gold } else { pal.text_muted }),
                );
                ui.add_space(6.0);
                let badge_reserve = if row_avail >= 420.0 { 112.0 } else { 0.0 };
                let text_w = (row_avail - 36.0 - badge_reserve).max(150.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new(ach.title)
                                .strong()
                                .size(pal.body_font_size + 0.5)
                                .color(if unlocked { pal.text } else { pal.text_muted }),
                        );
                        ui.label(
                            RichText::new(ach.description)
                                .size(pal.body_font_size - 1.5)
                                .color(pal.text_muted),
                        );
                    },
                );
                if unlocked {
                    pill_badge(
                        ui,
                        "UNLOCKED",
                        pal.gold,
                        if pal.dark_mode {
                            Color32::from_rgb(35, 25, 0)
                        } else {
                            Color32::WHITE
                        },
                    );
                } else {
                    pill_badge(ui, "IN PROGRESS", pal.surface_alt, pal.text_muted);
                }
            });
        });
        ui.add_space(6.0);
    }

    ui.add_space(pal.card_gap);

    // Settings & Licensing (kept accessible after removing Rewards/Shop!)
    bounded_frame(ui, card_frame(pal), |ui| {
        ui.label(RichText::new("Settings & Progress").strong().size(pal.h(16.0)).color(pal.text));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if pal.dark_mode {
                    "Switch to Light Mode"
                } else {
                    "Switch to Dark Mode"
                })
                .clicked()
            {
                action = Some(AppAction::ToggleTheme);
            }
            if ui.button("Replay Intro").clicked() {
                action = Some(AppAction::ReplayIntro);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Reset Progress").color(pal.red))
                        .stroke(Stroke::new(1.0, pal.red)),
                )
                .clicked()
            {
                action = Some(AppAction::RequestReset);
            }
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Copyright (c) 2026 Aidan Johnson (https://github.com/aj781bio).\n\
                FerrisQuest is a free, open-source educational app dual-licensed under MIT OR Apache-2.0. \
                Third-party open-source libraries and fonts remain governed by their respective licenses (see THIRD_PARTY_NOTICES.md). \
                Not officially affiliated with or endorsed by the Rust Foundation. Links point to upstream documentation at rust-lang.org/learn/.",
            )
            .size(11.5)
            .color(pal.text_muted),
        );
    });

    action
}

pub fn render_docs_hub(
    ui: &mut Ui,
    pal: &Palette,
    tracks: &[Track],
    profile: &UserProfile,
    overrides: &ContentOverrides,
) -> Option<AppAction> {
    let mut action = None;

    ui.label(
        RichText::new("Rust Documentation Hub")
            .strong()
            .size(pal.h(24.0))
            .color(pal.text),
    );
    ui.label(
        RichText::new(
            "Every resource from rust-lang.org/learn/ (plus Tier 0.5 Python → Rust), mapped to FerrisQuest tracks. Tip: run `rustup doc` locally for offline docs.",
        )
        .size(pal.body_font_size - 0.5)
        .color(pal.text_muted),
    );
    ui.add_space(pal.card_gap);

    for pillar in Pillar::ALL {
        let accent = rgb(pillar.color_rgb());
        ui.label(
            RichText::new(overrides.pillar_title(pillar))
                .strong()
                .size(pal.h(17.5))
                .color(accent),
        );
        ui.add_space(6.0);

        for track in tracks.iter().filter(|t| t.pillar == pillar) {
            let done = track
                .lessons
                .iter()
                .filter(|l| profile.completed_lessons.contains_key(l.id))
                .count();
            let total = track.lessons.len().max(1);
            let demo_locked_track = cfg!(feature = "demo") && pillar != Pillar::AbsoluteBasics;
            bounded_frame(ui, card_frame(pal), |ui| {
                let avail = ui.available_width();
                let stacked = avail < 560.0;
                if stacked {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(track.icon).size(20.0));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(overrides.track_title(track.id, track.title))
                                .strong()
                                .size(pal.body_font_size + 1.0)
                                .color(pal.text),
                        );
                    });
                    ui.label(
                        RichText::new(overrides.track_description(track.id, track.description))
                            .size(pal.body_font_size - 1.5)
                            .color(pal.text_muted),
                    );
                    ui.hyperlink_to("Open Upstream Docs →", track.source_url)
                        .on_hover_text(track.source_url);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        pill_badge(
                            ui,
                            format!("{done}/{total}"),
                            if done == total {
                                pal.green
                            } else {
                                accent.linear_multiply(0.22)
                            },
                            if done == total { Color32::WHITE } else { accent },
                        );
                        if ui
                            .button(if demo_locked_track {
                                "Guidebook (Full)"
                            } else {
                                "Guidebook"
                            })
                            .clicked()
                        {
                            action = Some(if demo_locked_track {
                                AppAction::OpenDemoUpsell
                            } else {
                                AppAction::OpenGuidebook(track.id.to_string())
                            });
                        }
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        let right_w = 185.0;
                        let text_w = (avail - 40.0 - right_w - 16.0).max(160.0);
                        ui.label(RichText::new(track.icon).size(20.0));
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(text_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.label(
                                    RichText::new(overrides.track_title(track.id, track.title))
                                        .strong()
                                        .size(pal.body_font_size + 1.0)
                                        .color(pal.text),
                                );
                                ui.label(
                                    RichText::new(
                                        overrides.track_description(track.id, track.description),
                                    )
                                    .size(pal.body_font_size - 1.5)
                                    .color(pal.text_muted),
                                );
                                ui.hyperlink_to("Open Upstream Docs →", track.source_url)
                                    .on_hover_text(track.source_url);
                            },
                        );
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                format!("{done}/{total}"),
                                if done == total {
                                    pal.green
                                } else {
                                    accent.linear_multiply(0.22)
                                },
                                if done == total { Color32::WHITE } else { accent },
                            );
                            if ui
                                .button(if demo_locked_track {
                                    "Guidebook (Full)"
                                } else {
                                    "Guidebook"
                                })
                                .clicked()
                            {
                                action = Some(if demo_locked_track {
                                    AppAction::OpenDemoUpsell
                                } else {
                                    AppAction::OpenGuidebook(track.id.to_string())
                                });
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                glossy_progress_bar(ui, done as f32 / total as f32, 6.0, accent, pal.surface_alt);
            });
            ui.add_space(pal.card_gap * 0.7);
        }
        ui.add_space(6.0);
    }

    action
}

pub fn render_guidebook_modal(
    ctx: &egui::Context,
    pal: &Palette,
    track: &Track,
    overrides: &ContentOverrides,
) -> bool {
    let mut keep_open = true;
    let accent = rgb(track.pillar.color_rgb());
    let screen = ctx.content_rect();
    let max_w = (screen.width() - 60.0).clamp(240.0, 580.0);
    let max_h = (screen.height() - 120.0).clamp(200.0, 460.0);

    let modal_resp = egui::Modal::new(egui::Id::unique("guidebook_modal"))
        .frame(
            egui::Frame::new()
                .fill(pal.surface)
                .stroke(Stroke::new(pal.border_width.max(1.2), pal.border))
                .corner_radius(pal.radius())
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.set_width(max_w);
            ui.horizontal(|ui| {
                let title_w = (max_w - 36.0).max(160.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(title_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  {} — Guidebook",
                                track.icon,
                                overrides.track_title(track.id, track.title)
                            ))
                            .strong()
                            .size(pal.h(17.0))
                            .color(pal.text),
                        );
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("✕").clicked() {
                        keep_open = false;
                    }
                });
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .id_salt("guidebook_modal_scroll")
                .max_height(max_h)
                .show(ui, |ui| {
                    pill_badge(
                        ui,
                        overrides.track_source_name(track.id, track.source_name),
                        accent,
                        Color32::WHITE,
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(overrides.guidebook_summary(track.id, track.guidebook.summary))
                            .size(pal.body_font_size + 0.5)
                            .color(pal.text),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Key Takeaways")
                            .strong()
                            .size(pal.body_font_size)
                            .color(accent),
                    );
                    ui.add_space(4.0);
                    for pt in track.guidebook.key_points {
                        ui.label(
                            RichText::new(format!("•  {pt}"))
                                .size(pal.body_font_size - 0.5)
                                .color(pal.text),
                        );
                        ui.add_space(2.0);
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Idiomatic Example")
                            .strong()
                            .size(pal.body_font_size)
                            .color(accent),
                    );
                    ui.add_space(4.0);
                    code_block(ui, pal, track.guidebook.example_code, pal.code_font_size);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "Tip: {}",
                            overrides.guidebook_tip(track.id, track.guidebook.rustup_tip)
                        ))
                        .italics()
                        .size(pal.body_font_size - 1.0)
                        .color(pal.text_muted),
                    );
                    ui.add_space(6.0);
                    ui.hyperlink_to("Open Upstream Docs →", track.source_url)
                        .on_hover_text(track.source_url);
                });
        });

    if modal_resp.should_close() {
        keep_open = false;
    }
    keep_open
}
