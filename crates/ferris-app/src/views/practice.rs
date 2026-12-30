//! Practice Hub: Spaced repetition weak-spot review, Error Code Blitz & Quick Mix drills.

use crate::app::AppAction;
use crate::theme::{
    FerrisMood, Palette, bounded_frame, card_frame, chunky_button, draw_ferris, pill_badge,
};
use egui::{Color32, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::model::UserProfile;

pub fn render_practice_hub(
    ui: &mut Ui,
    pal: &Palette,
    profile: &UserProfile,
    toast: Option<(&str, bool)>,
) -> Option<AppAction> {
    let mut action = None;

    ui.horizontal_wrapped(|ui| {
        draw_ferris(ui, 68.0, FerrisMood::Thinking);
        ui.add_space(10.0);
        let text_w = (ui.available_width() - 90.0).max(160.0);
        ui.allocate_ui_with_layout(
            Vec2::new(text_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.label(
                    RichText::new("Practice Hub")
                        .strong()
                        .size(pal.h(24.0))
                        .color(pal.text),
                );
                ui.label(
                    RichText::new(
                        "Review missed questions, drill real rustc diagnostics, or take a shuffled mix across all 5 tiers.",
                    )
                    .size(pal.body_font_size)
                    .color(pal.text_muted),
                );
            },
        );
    });

    if let Some((msg, ok)) = toast {
        ui.add_space(pal.card_gap);
        let c = if ok { pal.green } else { pal.red };
        let f = egui::Frame::new()
            .fill(c.linear_multiply(0.16))
            .stroke(Stroke::new(pal.border_width.max(1.2), c))
            .corner_radius(pal.radius())
            .inner_margin(Margin::symmetric(12, 8));
        bounded_frame(ui, f, |ui| {
            ui.label(RichText::new(msg).strong().color(c));
        });
    }

    ui.add_space(pal.card_gap);

    let acc = if profile.total_exercises_answered > 0 {
        ((profile.total_correct_answers as u64 * 100) / profile.total_exercises_answered as u64)
            as u32
    } else {
        100
    };
    bounded_frame(ui, card_frame(pal), |ui| {
        let cols = if ui.available_width() >= 480.0 { 3 } else { 1 };
        if cols == 3 {
            ui.columns(3, |c| {
                metric(&mut c[0], pal, "LIFETIME ACCURACY", &format!("{acc}%"), pal.green);
                metric(
                    &mut c[1],
                    pal,
                    "EXERCISES ANSWERED",
                    &format!("{}", profile.total_exercises_answered),
                    pal.blue,
                );
                metric(
                    &mut c[2],
                    pal,
                    "WEAK SPOTS QUEUED",
                    &format!("{}", profile.missed_exercise_ids.len()),
                    if profile.missed_exercise_ids.is_empty() {
                        pal.green
                    } else {
                        pal.orange
                    },
                );
            });
        } else {
            metric(ui, pal, "LIFETIME ACCURACY", &format!("{acc}%"), pal.green);
            ui.add_space(6.0);
            metric(
                ui,
                pal,
                "EXERCISES ANSWERED",
                &format!("{}", profile.total_exercises_answered),
                pal.blue,
            );
            ui.add_space(6.0);
            metric(
                ui,
                pal,
                "WEAK SPOTS QUEUED",
                &format!("{}", profile.missed_exercise_ids.len()),
                if profile.missed_exercise_ids.is_empty() {
                    pal.green
                } else {
                    pal.orange
                },
            );
        }
    });

    ui.add_space(pal.card_gap);

    practice_card(
        ui,
        pal,
        "Mistake Review (Spaced Repetition)",
        if profile.missed_exercise_ids.is_empty() {
            "No missed questions right now — you're crushing it!"
        } else {
            "Re-attempt the exact Rust questions you missed previously to clear them from your queue."
        },
        &format!("{} queued", profile.missed_exercise_ids.len()),
        pal.orange,
        pal.orange_dark,
        "REVIEW MISTAKES",
        !profile.missed_exercise_ids.is_empty(),
        &mut action,
        AppAction::StartPracticeMissed,
    );

    ui.add_space(pal.card_gap);

    let err_desc = if cfg!(feature = "demo") {
        "In the Free Demo, Tier 0.5 includes 1 Spot-the-Bug challenge. Upgrade to the Full Edition for authentic rustc diagnostics (E0382, E0502, E0515, E0277, E0106) and all Spot-the-Bug drills."
    } else {
        "Rapid-fire drill featuring authentic rustc diagnostics (E0382, E0502, E0515, E0277, E0106) and Spot-the-Bug challenges."
    };
    let err_badge = if cfg!(feature = "demo") {
        "1 in demo"
    } else {
        "6 questions"
    };
    practice_card(
        ui,
        pal,
        "Compiler Error Blitz",
        err_desc,
        err_badge,
        pal.red,
        pal.red_dark,
        "START ERROR BLITZ",
        true,
        &mut action,
        AppAction::StartPracticeErrors,
    );

    ui.add_space(pal.card_gap);

    let mix_desc = if cfg!(feature = "demo") {
        "A shuffled 6-question workout drawn from Tier 0.5 (Python -> Rust) in the Free Demo."
    } else {
        "A shuffled 6-question workout across Start From 0.5, The Book, Rust by Example, Rustlings, std, Editions, Cargo, rustdoc, rustc, Error Index, CLI, Embedded, Reference, Rustonomicon & Unstable."
    };
    practice_card(
        ui,
        pal,
        "Full-Spectrum Random Mix",
        mix_desc,
        "6 questions",
        pal.blue,
        pal.blue_dark,
        "START QUICK MIX",
        true,
        &mut action,
        AppAction::StartPracticeRandom,
    );

    action
}

fn metric(ui: &mut Ui, pal: &Palette, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).strong().size(11.0).color(pal.text_muted));
        ui.label(RichText::new(value).strong().size(pal.h(24.0)).color(color));
    });
}

#[allow(clippy::too_many_arguments)]
fn practice_card(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    desc: &str,
    badge: &str,
    accent: Color32,
    accent_dark: Color32,
    btn_label: &str,
    enabled: bool,
    out_action: &mut Option<AppAction>,
    on_click: AppAction,
) {
    bounded_frame(ui, card_frame(pal), |ui| {
        let avail = ui.available_width();
        let btn_w = 172.0;
        if avail >= 520.0 {
            ui.horizontal(|ui| {
                let text_w = (avail - btn_w - 16.0).max(160.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(title).strong().size(pal.h(16.5)).color(pal.text));
                            pill_badge(ui, badge, accent.linear_multiply(0.18), accent);
                        });
                        ui.label(
                            RichText::new(desc)
                                .size(pal.body_font_size - 0.5)
                                .color(pal.text_muted),
                        );
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chunky_button(
                        ui,
                        btn_label,
                        accent,
                        accent_dark,
                        Color32::WHITE,
                        Vec2::new(btn_w, 40.0),
                        enabled,
                    )
                    .clicked()
                    {
                        *out_action = Some(on_click);
                    }
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(title).strong().size(pal.h(16.5)).color(pal.text));
                pill_badge(ui, badge, accent.linear_multiply(0.18), accent);
            });
            ui.label(
                RichText::new(desc)
                    .size(pal.body_font_size - 0.5)
                    .color(pal.text_muted),
            );
            ui.add_space(8.0);
            if chunky_button(
                ui,
                btn_label,
                accent,
                accent_dark,
                Color32::WHITE,
                Vec2::new(avail.min(220.0), 38.0),
                enabled,
            )
            .clicked()
            {
                *out_action = Some(on_click);
            }
        }
    });
}
