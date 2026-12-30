//! Animated on-first-boot introduction inspired by the Preface of
//! *The Rust Programming Language* (paraphrased original prose).

use crate::theme::{FerrisMood, Palette, bounded_frame, chunky_button, draw_ferris, pill_badge};
use egui::{Color32, CornerRadius, Margin, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use ferris_core::editor_config::ContentOverrides;

pub struct IntroState {
    pub slide: usize,
    pub slide_start_time: f64,
}

impl Default for IntroState {
    fn default() -> Self {
        Self {
            slide: 0,
            slide_start_time: -1.0,
        }
    }
}

impl IntroState {
    pub fn set_slide(&mut self, idx: usize, now: f64) {
        self.slide = idx.min(SLIDES.len() - 1);
        self.slide_start_time = now;
    }
}

pub struct IntroSlide {
    pub tag: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub bullets: &'static [&'static str],
    mood: FerrisMood,
    accent_is_orange: bool,
}

pub const DEFAULT_INTRO_FOOTER: &str =
    "Inspired by the Preface of The Rust Programming Language (doc.rust-lang.org/book/).";

pub const SLIDES: &[IntroSlide] = &[
    IntroSlide {
        tag: "WELCOME TO RUST",
        title: "Software That Empowers Everyone",
        body: "Writing fast, reliable systems software once felt reserved for specialists willing to wrestle with crashes and memory bugs. Rust changes that equation—inviting builders from every background to reach further with confidence.",
        bullets: &[
            "Built for speed AND memory safety at the same time",
            "Friendly to learners coming from Python, JS, or C",
            "One cohesive toolchain: rustup, cargo, clippy & rustdoc",
        ],
        mood: FerrisMood::Happy,
        accent_is_orange: true,
    },
    IntroSlide {
        tag: "BREAKING TRADE-OFFS",
        title: "Ergonomics Without Giving Up Control",
        body: "Historically, languages forced a choice: either productive high-level abstractions or tight low-level performance. Rust removes that barrier through zero-cost abstractions, clear ownership rules, and fearless concurrency.",
        bullets: &[
            "No garbage collector pauses — predictable native speed",
            "Expressive enums, pattern matching, and lazy iterators",
            "Data races rejected at compile time before code ever ships",
        ],
        mood: FerrisMood::Thinking,
        accent_is_orange: false,
    },
    IntroSlide {
        tag: "YOUR COMPILER IS A TEAMMATE",
        title: "Errors Caught Early Are Superpowers",
        body: "Rust's compiler can feel strict at first, especially coming from Python. Think of it as an encouraging coach sitting beside you—pointing straight to subtle bugs and suggesting idiomatic fixes before your users ever see them.",
        bullets: &[
            "Every error code ships with offline notes: rustc --explain",
            "Readable diagnostics guide you straight to the fix",
            "Typing real Rust builds muscle memory faster than passively reading",
        ],
        mood: FerrisMood::Excited,
        accent_is_orange: true,
    },
    IntroSlide {
        tag: "NO LIVES • NO LOCKS",
        title: "Every Lesson Is Open From Day One",
        body: "FerrisQuest is an open workshop, not a gated obstacle course. Jump straight into Start From 0.5 (Python → Rust), explore any resource from rust-lang.org/learn/, or test ideas live inside the 34-puzzle Sandbox.",
        bullets: &[
            "No hearts or penalties — learn safely from every mistake",
            "All 74 lessons across all 5 tiers are unlocked immediately",
            "Replay this intro anytime from Progress → Settings",
        ],
        mood: FerrisMood::Excited,
        accent_is_orange: false,
    },
];

/// Renders the animated full-screen intro. Returns `true` when the user finishes or skips it.
pub fn render_intro(
    ui: &mut Ui,
    pal: &Palette,
    state: &mut IntroState,
    overrides: &ContentOverrides,
) -> bool {
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    if state.slide_start_time < 0.0 {
        state.slide_start_time = now;
    }

    let elapsed = (now - state.slide_start_time).max(0.0) as f32;
    let fade = (elapsed / 0.45).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - fade).powi(3);
    if fade < 1.0 || elapsed < 6.0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    let slide = &SLIDES[state.slide];
    let accent = if slide.accent_is_orange {
        pal.orange
    } else {
        pal.blue
    };
    let accent_dark = if slide.accent_is_orange {
        pal.orange_dark
    } else {
        pal.blue_dark
    };
    let is_last = state.slide + 1 == SLIDES.len();

    // Keyboard shortcuts (ignored while typing inside the live editor!)
    if !ctx.egui_wants_keyboard_input() {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::Enter)) {
            if is_last {
                return true;
            }
            state.set_slide(state.slide + 1, now);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) && state.slide > 0 {
            state.set_slide(state.slide - 1, now);
        }
    }

    let default_body = if cfg!(feature = "demo") && state.slide == 3 {
        "This Free Demo gives you all of Tier 0.5 (Python → Rust), 3 Sandbox puzzles, and 2 procedural generators—with zero hearts or penalties."
    } else {
        slide.body
    };
    let demo_bullets: [&str; 3] = [
        "No hearts or penalties — learn safely from every mistake",
        "Tier 0.5 lessons & 3 Sandbox puzzles open right away",
        "Replay this intro anytime from Progress → Settings",
    ];
    let default_bullets: &[&str] = if cfg!(feature = "demo") && state.slide == 3 {
        &demo_bullets
    } else {
        slide.bullets
    };

    let mut done = false;

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(pal.bg).inner_margin(Margin::same(16)))
        .show(ui, |ui| {
            let avail_w = ui.available_width();
            let avail_h = ui.available_height();
            let card_w = avail_w.min(720.0).max(280.0);

            // Subtle animated geometric backdrop
            let p = ui.painter();
            let bg_rect = ui.max_rect();
            let cx = bg_rect.center().x;
            let cy = bg_rect.top() + (bg_rect.height() * 0.28).min(200.0);
            for k in 0..3 {
                let r = 80.0 + k as f32 * 56.0 + ((now as f32) * 1.4 + k as f32).sin() * 8.0;
                let alpha = (28 - k * 7).max(6) as u8;
                let col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha);
                p.circle_stroke(Pos2::new(cx, cy), r, Stroke::new(1.5, col));
            }

            egui::ScrollArea::vertical()
                .id_salt("intro_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Center card horizontally & softly vertically
                    let top_pad = if avail_h < 660.0 {
                        6.0
                    } else {
                        ((avail_h - 490.0) * 0.35).max(8.0)
                    };
                    ui.add_space(top_pad);
                    let scroll_w = (ui.available_width() - 8.0).max(260.0);
                    let cw = card_w.min(scroll_w);
                    let left_pad = ((scroll_w - cw) * 0.5).max(0.0);
                    let orig_x = ui.spacing().item_spacing.x;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if left_pad > 0.0 {
                            ui.add_space(left_pad);
                        }
                        ui.allocate_ui_with_layout(
                            Vec2::new(cw, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = orig_x;
                                ui.set_max_width(cw);
                                ui.set_min_width(cw);

                        // Top Skip bar
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                format!("PREFACE {} / {}", state.slide + 1, SLIDES.len()),
                                pal.surface_alt,
                                pal.text_muted,
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .button(RichText::new("Skip Intro").size(12.5).color(pal.text_muted))
                                        .clicked()
                                    {
                                        done = true;
                                    }
                                },
                            );
                        });

                        ui.add_space(10.0);

                        // Animated Slide Visual Header
                        let header_frame = egui::Frame::new()
                            .fill(pal.surface)
                            .stroke(Stroke::new(1.5, accent))
                            .corner_radius(pal.radius())
                            .inner_margin(Margin::same(22));
                        bounded_frame(ui, header_frame, |ui| {
                            // Small animated slide-in offset
                            let slide_offset = (1.0 - ease) * 18.0;
                            ui.add_space(slide_offset * 0.3);

                            // Animated artwork strip + Ferris
                            ui.horizontal(|ui| {
                                draw_ferris(ui, 82.0, slide.mood);
                                ui.add_space(16.0);
                                let bar_w = (ui.available_width() - 10.0).max(120.0);
                                draw_slide_diagram(ui, pal, state.slide, bar_w, elapsed, accent);
                            });

                            ui.add_space(16.0);
                            pill_badge(
                                ui,
                                overrides.intro_tag(state.slide, slide.tag),
                                accent,
                                Color32::WHITE,
                            );
                            ui.add_space(8.0);
                            let alpha = (ease * 255.0) as u8;
                            let title_col = Color32::from_rgba_unmultiplied(
                                pal.text.r(),
                                pal.text.g(),
                                pal.text.b(),
                                alpha,
                            );
                            ui.label(
                                RichText::new(overrides.intro_title(state.slide, slide.title))
                                    .strong()
                                    .size(pal.h(25.0))
                                    .color(title_col),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(overrides.intro_body(state.slide, default_body))
                                    .size(pal.body_font_size + 0.5)
                                    .color(pal.text_muted),
                            );

                            ui.add_space(14.0);
                            let bullet_iter: Vec<&str> = match overrides.intro_bullets(state.slide) {
                                Some(list) => list.iter().map(|s| s.as_str()).collect(),
                                None => default_bullets.to_vec(),
                            };
                            for (i, bullet) in bullet_iter.iter().enumerate() {
                                let b_fade = ((elapsed - 0.15 - i as f32 * 0.12) / 0.35).clamp(0.0, 1.0);
                                let b_alpha = (b_fade * 255.0) as u8;
                                let fg = Color32::from_rgba_unmultiplied(
                                    pal.text.r(),
                                    pal.text.g(),
                                    pal.text.b(),
                                    b_alpha,
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("■")
                                            .size(10.0)
                                            .color(Color32::from_rgba_unmultiplied(
                                                accent.r(),
                                                accent.g(),
                                                accent.b(),
                                                b_alpha,
                                            )),
                                    );
                                    ui.label(RichText::new(*bullet).size(pal.body_font_size - 0.5).color(fg));
                                });
                                ui.add_space(4.0);
                            }

                            ui.add_space(16.0);
                            ui.horizontal_wrapped(|ui| {
                                // Rectangular progress indicators
                                for i in 0..SLIDES.len() {
                                    let active = i == state.slide;
                                    let (dot_rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(if active { 26.0 } else { 12.0 }, 8.0),
                                        egui::Sense::click(),
                                    );
                                    ui.painter().rect_filled(
                                        dot_rect,
                                        CornerRadius::same(2),
                                        if active { accent } else { pal.surface_alt },
                                    );
                                    if resp.clicked() {
                                        state.set_slide(i, now);
                                    }
                                    ui.add_space(4.0);
                                }

                                ui.add_space(10.0);
                                if state.slide > 0 && ui.button("← Back").clicked() {
                                    state.set_slide(state.slide - 1, now);
                                }
                                let label = if is_last {
                                    "START LEARNING →"
                                } else {
                                    "NEXT →"
                                };
                                if chunky_button(
                                    ui,
                                    label,
                                    accent,
                                    accent_dark,
                                    Color32::WHITE,
                                    Vec2::new(if is_last { 164.0 } else { 114.0 }, 38.0),
                                    true,
                                )
                                .clicked()
                                {
                                    if is_last {
                                        done = true;
                                    } else {
                                        state.set_slide(state.slide + 1, now);
                                    }
                                }
                            });
                        });

                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(overrides.intro_footer_text(DEFAULT_INTRO_FOOTER))
                                .size(11.0)
                                .color(pal.text_muted),
                        );
                        ui.add_space(12.0);
                            },
                        );
                    });
                });
        });

    done
}

/// Small crisp procedural vector animation tailored to each Preface slide.
fn draw_slide_diagram(
    ui: &mut Ui,
    pal: &Palette,
    slide: usize,
    width: f32,
    elapsed: f32,
    accent: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width.max(120.0), 64.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(4), pal.code_bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );

    let grow = (elapsed / 0.85).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - grow).powi(3);

    match slide {
        0 => {
            // Empowerment: rising modular blocks
            let cols = [pal.blue, pal.orange, pal.blue, pal.orange, pal.green];
            let count = cols.len();
            let gap = 8.0;
            let bw = ((rect.width() - 28.0 - gap * (count - 1) as f32) / count as f32).max(8.0);
            for (i, c) in cols.iter().enumerate() {
                let h = (14.0 + i as f32 * 8.0) * ease;
                let x = rect.min.x + 14.0 + i as f32 * (bw + gap);
                let bar = Rect::from_min_max(
                    Pos2::new(x, rect.max.y - 10.0 - h),
                    Pos2::new(x + bw, rect.max.y - 10.0),
                );
                p.rect_filled(bar, CornerRadius::same(2), *c);
            }
        }
        1 => {
            // Speed & Safety twin bars converging together
            let inner = rect.width() - 28.0;
            let top_w = inner * 0.88 * ease;
            let bot_w = inner * 0.88 * ease;
            let r1 = Rect::from_min_size(
                Pos2::new(rect.min.x + 14.0, rect.min.y + 14.0),
                Vec2::new(top_w, 12.0),
            );
            let r2 = Rect::from_min_size(
                Pos2::new(rect.max.x - 14.0 - bot_w, rect.max.y - 26.0),
                Vec2::new(bot_w, 12.0),
            );
            p.rect_filled(r1, CornerRadius::same(2), pal.orange);
            p.rect_filled(r2, CornerRadius::same(2), pal.blue);
        }
        2 => {
            // Compiler scanner sweeping left-to-right
            let x = rect.min.x + 14.0 + ((elapsed * 0.7).fract()) * (rect.width() - 28.0);
            for row in 0..3 {
                let y = rect.min.y + 16.0 + row as f32 * 14.0;
                let lw = (rect.width() - 40.0) * [0.7, 0.9, 0.55][row];
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(rect.min.x + 14.0, y), Vec2::new(lw, 6.0)),
                    CornerRadius::same(2),
                    if row == 1 { pal.green } else { pal.border },
                );
            }
            p.line_segment(
                [Pos2::new(x, rect.min.y + 6.0), Pos2::new(x, rect.max.y - 6.0)],
                Stroke::new(2.0, accent),
            );
        }
        _ => {
            // Open roadmap grid — every tile lit!
            let tiles = 6;
            let gap = 6.0;
            let tw = ((rect.width() - 28.0 - gap * (tiles - 1) as f32) / tiles as f32).max(8.0);
            for i in 0..tiles {
                let delay = i as f32 * 0.08;
                let lit = ((elapsed - delay) / 0.25).clamp(0.0, 1.0);
                let col = if i % 2 == 0 { pal.orange } else { pal.blue };
                let c = Color32::from_rgba_unmultiplied(
                    col.r(),
                    col.g(),
                    col.b(),
                    (60.0 + lit * 195.0) as u8,
                );
                let r = Rect::from_min_size(
                    Pos2::new(rect.min.x + 14.0 + i as f32 * (tw + gap), rect.center().y - 14.0),
                    Vec2::new(tw, 28.0),
                );
                p.rect_filled(r, CornerRadius::same(3), c);
            }
        }
    }
}
