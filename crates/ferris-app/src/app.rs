//! Main FerrisQuest eframe application shell.
//! - Rewards/Shop section removed to keep the desktop build focused & clean.
//! - Strict mathematically bounded `CentralPanel` layout so NO box ever extends off the right edge.
//! - Optional live in-app editor compiled ONLY with `--features editor` (toggle with `F12`).

#[cfg(all(feature = "editor", feature = "demo"))]
compile_error!("The `editor` and `demo` features cannot be enabled together.");

use crate::confetti::ConfettiSystem;
#[cfg(feature = "editor")]
use crate::editor::{DevEditorState, EditorAction, render_editor_panel};
use crate::theme::{
    FerrisMood, Palette, chunky_button, draw_ferris, glossy_progress_bar, pill_badge,
};
use crate::views::intro::{IntroState, render_intro};
use crate::views::learn::render_learn_path;
use crate::views::lesson::{LessonEvent, render_lesson_player};
use crate::views::meta::{render_docs_hub, render_guidebook_modal, render_quests_view};
use crate::views::practice::render_practice_hub;
use crate::views::sandbox::{SandboxAction, SandboxState, render_sandbox};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::achievements::evaluate_achievements;
use ferris_core::compiler::{CompileRunResult, compile_and_run, rustc_version};
use ferris_core::curriculum::{build_curriculum, find_lesson, sandbox_challenges};
use ferris_core::editor_config::{
    ContentOverrides, LayoutConfig, default_layout_path, default_overrides_path, load_layout,
    load_overrides,
};
use ferris_core::engine::{
    LessonSession, build_practice_batch, mark_active_today, now_epoch_secs, rank_info,
    refresh_daily_state,
};
use ferris_core::model::{Pillar, SandboxChallenge, Track, UserProfile};
use ferris_core::persistence::{default_save_path, load_profile, save_profile};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Learn,
    Practice,
    Sandbox,
    Quests,
    Docs,
}

#[derive(Debug, Clone)]
pub enum AppAction {
    StartLesson(String),
    StartPracticeMissed,
    StartPracticeErrors,
    StartPracticeRandom,
    OpenGuidebook(String),
    ToggleTheme,
    ReplayIntro,
    RequestReset,
    OpenDemoUpsell,
}

enum CompileTarget {
    Handcrafted(usize),
    Procedural {
        id: String,
        expected: String,
        xp_reward: u32,
    },
}

#[derive(Default)]
pub struct LessonUiState {
    pub selected_choice: Option<usize>,
    pub text_input: String,
    pub token_order: Vec<usize>,
    pub selected_line: Option<usize>,
    pub selected_bool: Option<bool>,
    pub show_hint: bool,
    pub show_chips: bool,
    pub focus_input: bool,
}

impl LessonUiState {
    pub fn reset(&mut self) {
        *self = Self {
            focus_input: true,
            ..Self::default()
        };
    }
}

pub struct FerrisQuestApp {
    tracks: Vec<Track>,
    challenges: Vec<SandboxChallenge>,
    profile: UserProfile,
    save_path: Option<PathBuf>,
    layout: LayoutConfig,
    overrides: ContentOverrides,
    #[cfg(feature = "editor")]
    editor: DevEditorState,
    tab: NavTab,
    active_session: Option<LessonSession>,
    lesson_ui: LessonUiState,
    pillar_filter: Option<Pillar>,
    guidebook_track_id: Option<String>,
    sandbox: SandboxState,
    version_rx: Option<Receiver<Option<String>>>,
    compile_rx: Option<Receiver<(u64, CompileTarget, CompileRunResult)>>,
    compile_gen: u64,
    toast: Option<(String, bool, f64)>,
    reset_confirm: bool,
    demo_upsell_open: bool,
    intro_state: IntroState,
    confetti: ConfettiSystem,
    last_time: Option<f64>,
    last_visual_key: Option<(bool, [u8; 3], [u8; 3], u8, f32)>,
}

impl FerrisQuestApp {
    pub fn new() -> Self {
        let tracks = build_curriculum();
        let challenges = sandbox_challenges();
        let save_path = default_save_path();
        let mut profile = load_profile(save_path.as_deref());
        let now = now_epoch_secs();
        refresh_daily_state(&mut profile, now);
        let sandbox = SandboxState::new(&challenges);
        let layout = load_layout(&default_layout_path());
        let overrides = load_overrides(&default_overrides_path());

        let (vtx, vrx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = vtx.send(rustc_version());
        });

        Self {
            tracks,
            challenges,
            profile,
            save_path,
            layout,
            overrides,
            #[cfg(feature = "editor")]
            editor: DevEditorState::default(),
            tab: NavTab::Learn,
            active_session: None,
            lesson_ui: LessonUiState::default(),
            pillar_filter: None,
            guidebook_track_id: None,
            sandbox,
            version_rx: Some(vrx),
            compile_rx: None,
            compile_gen: 0,
            toast: None,
            reset_confirm: false,
            demo_upsell_open: false,
            intro_state: IntroState::default(),
            confetti: ConfettiSystem::default(),
            last_time: None,
            last_visual_key: None,
        }
    }

    fn persist(&self) {
        let _ = save_profile(self.save_path.as_deref(), &self.profile);
    }

    fn handle_action(&mut self, action: AppAction, now_secs: u64, _time: f64) {
        match action {
            AppAction::StartLesson(lesson_id) => {
                if let Some((_track, lesson)) = find_lesson(&self.tracks, &lesson_id) {
                    self.active_session = Some(LessonSession::from_lesson(lesson));
                    self.lesson_ui.reset();
                }
            }
            AppAction::StartPracticeMissed => {
                let pool: Vec<Track> = if cfg!(feature = "demo") {
                    self.tracks
                        .iter()
                        .filter(|t| t.pillar == Pillar::AbsoluteBasics)
                        .cloned()
                        .collect()
                } else {
                    self.tracks.clone()
                };
                let batch = build_practice_batch(&pool, &self.profile, false, true, 6, now_secs);
                if !batch.is_empty() {
                    self.active_session =
                        Some(LessonSession::from_practice("Mistake Review", batch));
                    self.lesson_ui.reset();
                }
            }
            AppAction::StartPracticeErrors => {
                let pool: Vec<Track> = if cfg!(feature = "demo") {
                    self.tracks
                        .iter()
                        .filter(|t| t.pillar == Pillar::AbsoluteBasics)
                        .cloned()
                        .collect()
                } else {
                    self.tracks.clone()
                };
                let batch = build_practice_batch(&pool, &self.profile, true, false, 6, now_secs);
                if !batch.is_empty() {
                    self.active_session =
                        Some(LessonSession::from_practice("Compiler Error Blitz", batch));
                    self.lesson_ui.reset();
                }
            }
            AppAction::StartPracticeRandom => {
                let pool: Vec<Track> = if cfg!(feature = "demo") {
                    self.tracks
                        .iter()
                        .filter(|t| t.pillar == Pillar::AbsoluteBasics)
                        .cloned()
                        .collect()
                } else {
                    self.tracks.clone()
                };
                let batch = build_practice_batch(&pool, &self.profile, false, false, 6, now_secs);
                if !batch.is_empty() {
                    self.active_session =
                        Some(LessonSession::from_practice("Quick Random Mix", batch));
                    self.lesson_ui.reset();
                }
            }
            AppAction::OpenGuidebook(track_id) => {
                self.guidebook_track_id = Some(track_id);
            }
            AppAction::ToggleTheme => {
                self.profile.dark_mode = !self.profile.dark_mode;
                self.persist();
            }
            AppAction::ReplayIntro => {
                self.profile.seen_intro = false;
                self.intro_state = IntroState::default();
            }
            AppAction::RequestReset => {
                self.reset_confirm = true;
            }
            AppAction::OpenDemoUpsell => {
                self.demo_upsell_open = true;
            }
        }
    }

    fn handle_sandbox_action(&mut self, action: SandboxAction) {
        match action {
            SandboxAction::Select(idx) => {
                if !self.sandbox.is_running {
                    self.sandbox.select(&self.challenges, idx);
                }
            }
            SandboxAction::Reset => {
                if !self.sandbox.is_running {
                    self.sandbox.reset_active(&self.challenges);
                }
            }
            SandboxAction::GenerateProcedural => {}
            SandboxAction::DemoUpsell => {
                self.demo_upsell_open = true;
            }
            SandboxAction::ToggleSolution => {
                self.sandbox.show_solution = !self.sandbox.show_solution;
            }
            SandboxAction::Run => {
                if self.sandbox.is_running {
                    return;
                }
                let src = self.sandbox.code.clone();
                let target = if let Some(p) = &self.sandbox.active_procedural {
                    CompileTarget::Procedural {
                        id: p.id.clone(),
                        expected: p.expected_output_contains.clone(),
                        xp_reward: p.xp_reward,
                    }
                } else {
                    CompileTarget::Handcrafted(self.sandbox.selected_idx)
                };
                let (tx, rx) = mpsc::channel();
                self.compile_gen = self.compile_gen.wrapping_add(1);
                let my_gen = self.compile_gen;
                self.sandbox.is_running = true;
                self.sandbox.passed_banner = None;
                self.compile_rx = Some(rx);
                std::thread::spawn(move || {
                    let res = compile_and_run(&src);
                    let _ = tx.send((my_gen, target, res));
                });
            }
        }
    }

    fn poll_background_tasks(&mut self, ctx: &egui::Context, now_secs: u64) {
        if let Some(rx) = &self.version_rx {
            match rx.try_recv() {
                Ok(ver) => {
                    self.sandbox.rustc_version = ver;
                    self.sandbox.checking_rustc = false;
                    self.version_rx = None;
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.sandbox.checking_rustc = false;
                    self.version_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(80));
                }
            }
        }

        if let Some(rx) = &self.compile_rx {
            match rx.try_recv() {
                Ok((result_gen, target, res)) => {
                    self.compile_rx = None;
                    // Ignore stale results from before Reset Progress!
                    if result_gen != self.compile_gen {
                        return;
                    }
                    self.sandbox.is_running = false;
                    let on_sandbox = self.tab == NavTab::Sandbox && self.active_session.is_none();
                    let time_now = ctx.input(|i| i.time);
                    if res.compiled && !res.timed_out && res.exit_code == Some(0) {
                        match target {
                            CompileTarget::Procedural {
                                id,
                                expected,
                                xp_reward,
                            } => {
                                if res.stdout.trim() == expected.trim() {
                                    let first_solve =
                                        self.sandbox.session_solved_procedural.insert(id);
                                    if first_solve {
                                        self.profile.procedural_solved =
                                            self.profile.procedural_solved.saturating_add(1);
                                        self.profile.xp =
                                            self.profile.xp.saturating_add(xp_reward);
                                        self.profile.daily_xp =
                                            self.profile.daily_xp.saturating_add(xp_reward);
                                        mark_active_today(&mut self.profile, now_secs);
                                        let msg = format!(
                                            "Procedural puzzle passed! +{xp_reward} XP"
                                        );
                                        self.sandbox.passed_banner = Some(msg.clone());
                                        if on_sandbox {
                                            self.confetti.burst(ctx.content_rect(), 70);
                                        } else {
                                            self.toast = Some((msg, true, time_now));
                                        }
                                        self.persist();
                                    } else {
                                        self.sandbox.passed_banner = Some(
                                            "Output matches and exited cleanly (already solved this seed)."
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                            CompileTarget::Handcrafted(idx) => {
                                if let Some(ch) = self.challenges.get(idx)
                                    && res.stdout.contains(ch.expected_output_contains)
                                {
                                    let first_solve =
                                        self.profile.sandbox_solved.insert(ch.id.to_string());
                                    if first_solve {
                                        self.profile.xp =
                                            self.profile.xp.saturating_add(ch.xp_reward);
                                        self.profile.daily_xp =
                                            self.profile.daily_xp.saturating_add(ch.xp_reward);
                                        mark_active_today(&mut self.profile, now_secs);
                                        let new_ach = evaluate_achievements(
                                            &mut self.profile,
                                            &self.tracks,
                                            self.challenges.len(),
                                        );
                                        let mut banner =
                                            format!("Challenge passed! +{} XP", ch.xp_reward);
                                        if !new_ach.is_empty() {
                                            banner.push_str(&format!(
                                                "  •  Achievement: {}",
                                                new_ach.join(", ")
                                            ));
                                        }
                                        self.sandbox.passed_banner = Some(banner.clone());
                                        if on_sandbox {
                                            self.confetti.burst(ctx.content_rect(), 70);
                                        } else {
                                            self.toast = Some((banner, true, time_now));
                                        }
                                        self.persist();
                                    } else {
                                        self.sandbox.passed_banner = Some(
                                            "Output matches and exited cleanly (already solved)."
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    self.sandbox.last_result = Some(res);
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.sandbox.is_running = false;
                    self.compile_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(60));
                }
            }
        }
    }

    fn render_top_bar(&mut self, ui: &mut Ui, pal: &Palette, compact: bool) {
        let rank = rank_info(self.profile.xp);
        egui::Panel::top("top_stats_bar")
            .exact_size(52.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar)
                    .stroke(Stroke::new(1.0, pal.border))
                    .inner_margin(Margin::symmetric(14, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    if compact {
                        ui.label(
                            RichText::new("FerrisQuest")
                                .strong()
                                .size(15.5)
                                .color(pal.orange),
                        );
                        ui.add_space(6.0);
                        pill_badge(
                            ui,
                            format!("Lv.{}", rank.level),
                            pal.blue.linear_multiply(0.22),
                            pal.blue,
                        );
                        if cfg!(feature = "demo") {
                            ui.add_space(6.0);
                            pill_badge(ui, "DEMO", pal.blue, Color32::WHITE);
                        }
                    } else {
                        pill_badge(
                            ui,
                            format!("Lv.{}  {}", rank.level, rank.title),
                            pal.blue.linear_multiply(0.22),
                            pal.blue,
                        );
                        ui.add_space(10.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(110.0, 10.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                glossy_progress_bar(
                                    ui,
                                    rank.xp_into_level as f32 / rank.xp_for_next_level.max(1) as f32,
                                    8.0,
                                    pal.orange,
                                    pal.surface_alt,
                                );
                            },
                        );
                        ui.label(
                            RichText::new(format!("{} XP", self.profile.xp))
                                .strong()
                                .size(12.5)
                                .color(pal.gold),
                        );
                        if cfg!(feature = "demo") {
                            ui.add_space(8.0);
                            pill_badge(ui, "FREE DEMO", pal.blue, Color32::WHITE);
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        #[cfg(feature = "editor")]
                        {
                            let lbl = if self.editor.open { "EDITOR ON" } else { "EDITOR" };
                            if ui
                                .button(RichText::new(lbl).strong().size(11.5).color(pal.orange))
                                .on_hover_text("Toggle Live Inspector (F12)")
                                .clicked()
                            {
                                self.editor.open = !self.editor.open;
                            }
                            ui.add_space(6.0);
                        }

                        if ui
                            .button(if pal.dark_mode { "Light" } else { "Dark" })
                            .on_hover_text("Toggle light/dark theme")
                            .clicked()
                        {
                            self.profile.dark_mode = !self.profile.dark_mode;
                            self.persist();
                        }
                        ui.add_space(10.0);

                        let flame_col = if self.profile.streak_days > 0 {
                            pal.orange
                        } else {
                            pal.text_muted
                        };
                        ui.label(
                            RichText::new(format!("Streak: {}d", self.profile.streak_days))
                                .strong()
                                .size(13.0)
                                .color(flame_col),
                        )
                        .on_hover_text(format!(
                            "Current streak: {} day(s) • Best: {} day(s)",
                            self.profile.streak_days, self.profile.longest_streak
                        ));
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ui: &mut Ui, pal: &Palette) {
        egui::Panel::left("nav_sidebar")
            .exact_size(204.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar)
                    .stroke(Stroke::new(1.0, pal.border))
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            draw_ferris(ui, 74.0, FerrisMood::Happy);
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new("FerrisQuest")
                                    .strong()
                                    .size(21.0)
                                    .color(pal.orange),
                            );
                            ui.label(
                                RichText::new("Unofficial Rust companion")
                                    .size(11.0)
                                    .color(pal.text_muted),
                            );
                        });

                        ui.add_space(18.0);

                        let items = [
                            (NavTab::Learn, "ROADMAP", pal.orange),
                            (NavTab::Practice, "PRACTICE", pal.blue),
                            (NavTab::Sandbox, "SANDBOX", pal.orange),
                            (NavTab::Quests, "PROGRESS", pal.gold),
                            (NavTab::Docs, "DOCS HUB", pal.blue),
                        ];

                        for (tab, label, accent) in items {
                            let active = self.tab == tab && self.active_session.is_none();
                            let item_id = ui.make_persistent_id(("sidebar_nav", label));
                            let hovered = ui
                                .ctx()
                                .read_response(item_id)
                                .is_some_and(|r| r.hovered());
                            let bg = if active {
                                accent.linear_multiply(0.18)
                            } else if hovered {
                                pal.surface_alt
                            } else {
                                Color32::TRANSPARENT
                            };
                            let border = if active {
                                accent
                            } else if hovered {
                                pal.border
                            } else {
                                Color32::TRANSPARENT
                            };
                            let fg = if active {
                                accent
                            } else if hovered {
                                pal.text
                            } else {
                                pal.text_muted
                            };

                            let btn_w = ui.available_width().max(60.0);
                            let inner = egui::Frame::new()
                                .fill(bg)
                                .stroke(Stroke::new(1.5, border))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.set_min_width((btn_w - 28.0).max(40.0));
                                    ui.label(RichText::new(label).strong().size(13.0).color(fg));
                                });
                            let resp = ui.interact(
                                inner.response.rect,
                                item_id,
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                self.tab = tab;
                                self.active_session = None;
                            }
                            ui.add_space(4.0);
                        }

                        ui.add_space(16.0);
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                            ui.label(
                                RichText::new("© 2026 Aidan Johnson")
                                    .size(10.5)
                                    .color(pal.text_muted),
                            );
                            ui.add_space(4.0);
                            glossy_progress_bar(
                                ui,
                                (self.profile.daily_xp as f32
                                    / self.profile.daily_goal_xp.max(1) as f32)
                                    .min(1.0),
                                8.0,
                                pal.orange,
                                pal.surface_alt,
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} / {} XP today",
                                    self.profile.daily_xp, self.profile.daily_goal_xp
                                ))
                                .strong()
                                .size(12.0)
                                .color(pal.text),
                            );
                            ui.label(
                                RichText::new("Daily Goal")
                                    .size(11.0)
                                    .color(pal.text_muted),
                            );
                        });
                    });
            });
    }

    fn render_bottom_nav_mobile(&mut self, ui: &mut Ui, pal: &Palette) {
        egui::Panel::bottom("mobile_bottom_nav")
            .exact_size(52.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar)
                    .stroke(Stroke::new(1.0, pal.border))
                    .inner_margin(Margin::symmetric(6, 6)),
            )
            .show(ui, |ui| {
                ui.columns(5, |cols| {
                    let items = [
                        (NavTab::Learn, "Roadmap"),
                        (NavTab::Practice, "Practice"),
                        (NavTab::Sandbox, "Sandbox"),
                        (NavTab::Quests, "Progress"),
                        (NavTab::Docs, "Docs"),
                    ];
                    for (i, (tab, label)) in items.into_iter().enumerate() {
                        let active = self.tab == tab && self.active_session.is_none();
                        cols[i].vertical_centered(|ui| {
                            if ui
                                .selectable_label(active, RichText::new(label).strong().size(11.5))
                                .clicked()
                            {
                                self.tab = tab;
                                self.active_session = None;
                            }
                        });
                    }
                });
            });
    }
}

impl eframe::App for FerrisQuestApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now_secs = now_epoch_secs();
        let time = ctx.input(|i| i.time);
        let dt = self.last_time.map(|p| (time - p) as f32).unwrap_or(0.016);
        self.last_time = Some(time);

        #[cfg(feature = "editor")]
        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            self.editor.open = !self.editor.open;
        }

        self.poll_background_tasks(&ctx, now_secs);

        if let Some((_, _, t0)) = &self.toast {
            let elapsed = time - t0;
            if elapsed > 4.5 {
                self.toast = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    (4.5 - elapsed).max(0.05),
                ));
            }
        }

        let pal = Palette::for_mode(self.profile.dark_mode, &self.layout);
        let visual_key = (
            self.profile.dark_mode,
            self.layout.accent_orange,
            self.layout.accent_blue,
            self.layout.corner_radius,
            self.layout.border_width,
        );
        if self.last_visual_key != Some(visual_key) {
            pal.apply_visuals(&ctx);
            self.last_visual_key = Some(visual_key);
        }

        #[cfg(feature = "editor")]
        if self.editor.open {
            if let Some(EditorAction::PreviewIntro(idx)) = render_editor_panel(
                ui,
                &pal,
                &mut self.editor,
                &mut self.layout,
                &mut self.overrides,
                &self.tracks,
            ) {
                self.profile.seen_intro = false;
                self.intro_state.set_slide(idx, time);
            }
        }

        if !self.profile.seen_intro {
            if render_intro(ui, &pal, &mut self.intro_state, &self.overrides) {
                self.profile.seen_intro = true;
                self.persist();
            }
            return;
        }

        // Strict single-layer Escape priority so one keypress never closes multiple overlays/lessons!
        if !ctx.egui_wants_keyboard_input()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            if self.reset_confirm {
                self.reset_confirm = false;
            } else if self.demo_upsell_open {
                self.demo_upsell_open = false;
            } else if self.guidebook_track_id.is_some() {
                self.guidebook_track_id = None;
            } else if self.active_session.is_some() {
                self.active_session = None;
                self.lesson_ui.reset();
            }
        }

        let compact = ctx.content_rect().width() < 860.0;
        let in_lesson = self.active_session.is_some();

        if !in_lesson {
            self.render_top_bar(ui, &pal, compact);
            if compact {
                self.render_bottom_nav_mobile(ui, &pal);
            } else {
                self.render_sidebar(ui, &pal);
            }
        }

        let mut pending_action: Option<AppAction> = None;
        let mut pending_sandbox: Option<SandboxAction> = None;
        let mut lesson_event: Option<LessonEvent> = None;

        let outer_pad = self.layout.outer_padding.clamp(4.0, 48.0) as i8;
        let max_w = if self.tab == NavTab::Sandbox {
            self.layout.sandbox_max_width
        } else {
            self.layout.content_max_width
        };

        let scroll_salt = match &self.active_session {
            Some(s) => (
                true,
                0u8,
                s.lesson_id.clone(),
                s.current_index,
                s.show_concept_intro,
                s.summary.is_some(),
            ),
            None => (false, self.tab as u8, String::new(), 0, false, false),
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg).inner_margin(Margin::same(outer_pad)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("central_scroll", scroll_salt))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Reserve scrollbar gutter and mathematically clamp inner width so
                        // NO box can ever extend off the right edge of the window!
                        let avail = (ui.available_width() - 14.0).max(260.0);
                        let content_w = avail.min(max_w);
                        let left_pad = ((avail - content_w) * 0.5).max(0.0);
                        let orig_item_spacing_x = ui.spacing().item_spacing.x;
                        let show_handles = {
                            #[cfg(feature = "editor")]
                            {
                                self.editor.open && self.layout.show_drag_handles
                            }
                            #[cfg(not(feature = "editor"))]
                            {
                                false
                            }
                        };
                        let mut width_delta = 0.0f32;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            if left_pad > 0.0 {
                                ui.add_space(left_pad);
                            }
                            let handle_w = if show_handles { 8.0 } else { 0.0 };
                            let inner_w = (content_w - handle_w * 2.0).max(240.0);
                            if show_handles {
                                let (lr, lresp) = ui.allocate_exact_size(
                                    Vec2::new(handle_w, 260.0),
                                    egui::Sense::drag(),
                                );
                                if lresp.hovered() || lresp.dragged() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                }
                                if lresp.dragged() {
                                    width_delta -= lresp.drag_delta().x * 2.0;
                                }
                                let lc = if lresp.hovered() || lresp.dragged() {
                                    pal.orange
                                } else {
                                    pal.orange.linear_multiply(0.4)
                                };
                                ui.painter().rect_filled(
                                    egui::Rect::from_center_size(
                                        lr.center(),
                                        Vec2::new(3.0, 96.0),
                                    ),
                                    CornerRadius::same(2),
                                    lc,
                                );
                                lresp.on_hover_text(format!("Drag left edge ({content_w:.0} px)"));
                            }
                            ui.allocate_ui_with_layout(
                                Vec2::new(inner_w, 0.0),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = orig_item_spacing_x;
                                    ui.set_max_width(inner_w);
                                    ui.set_min_width(inner_w);
                                    if let Some(session) = &self.active_session {
                                        lesson_event = render_lesson_player(
                                            ui,
                                            &pal,
                                            session,
                                            &self.overrides,
                                            &mut self.lesson_ui,
                                        );
                                    } else {
                                        match self.tab {
                                            NavTab::Learn => {
                                                pending_action = render_learn_path(
                                                    ui,
                                                    &pal,
                                                    &self.tracks,
                                                    &self.profile,
                                                    &self.overrides,
                                                    &mut self.pillar_filter,
                                                    self.layout.roadmap_columns,
                                                );
                                            }
                                            NavTab::Practice => {
                                                let t = self
                                                    .toast
                                                    .as_ref()
                                                    .map(|(m, ok, _)| (m.as_str(), *ok));
                                                pending_action = render_practice_hub(
                                                    ui,
                                                    &pal,
                                                    &self.profile,
                                                    t,
                                                );
                                            }
                                            NavTab::Sandbox => {
                                                pending_sandbox = render_sandbox(
                                                    ui,
                                                    &pal,
                                                    &self.challenges,
                                                    &mut self.sandbox,
                                                    &self.profile,
                                                    &mut self.layout,
                                                    show_handles,
                                                );
                                            }
                                            NavTab::Quests => {
                                                pending_action = render_quests_view(
                                                    ui,
                                                    &pal,
                                                    &self.profile,
                                                    &self.tracks,
                                                );
                                            }
                                            NavTab::Docs => {
                                                pending_action = render_docs_hub(
                                                    ui,
                                                    &pal,
                                                    &self.tracks,
                                                    &self.profile,
                                                    &self.overrides,
                                                );
                                            }
                                        }
                                    }
                                    ui.add_space(28.0);
                                },
                            );
                            if show_handles {
                                let (rr, rresp) = ui.allocate_exact_size(
                                    Vec2::new(handle_w, 260.0),
                                    egui::Sense::drag(),
                                );
                                if rresp.hovered() || rresp.dragged() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                }
                                if rresp.dragged() {
                                    width_delta += rresp.drag_delta().x * 2.0;
                                }
                                let rc = if rresp.hovered() || rresp.dragged() {
                                    pal.orange
                                } else {
                                    pal.orange.linear_multiply(0.4)
                                };
                                ui.painter().rect_filled(
                                    egui::Rect::from_center_size(
                                        rr.center(),
                                        Vec2::new(3.0, 96.0),
                                    ),
                                    CornerRadius::same(2),
                                    rc,
                                );
                                rresp.on_hover_text(format!("Drag right edge ({content_w:.0} px)"));
                            }
                        });
                        if width_delta.abs() > 0.0 {
                            // Anchor from currently visible `content_w` so dragging past viewport edges never overshoots.
                            if self.tab == NavTab::Sandbox {
                                self.layout.sandbox_max_width =
                                    (content_w + width_delta).clamp(640.0, avail.max(640.0).min(1500.0));
                            } else {
                                self.layout.content_max_width =
                                    (content_w + width_delta).clamp(520.0, avail.max(520.0).min(1400.0));
                            }
                        }
                    });
            });

        if let Some(ev) = lesson_event {
            match ev {
                LessonEvent::Close => {
                    self.active_session = None;
                    self.lesson_ui.reset();
                }
                LessonEvent::BeginFromIntro => {
                    if let Some(s) = &mut self.active_session {
                        s.show_concept_intro = false;
                        self.lesson_ui.reset();
                    }
                }
                LessonEvent::Submit(answer) => {
                    let mut burst = false;
                    if let Some(s) = &mut self.active_session {
                        if let Some(fb) = s.submit_answer(&mut self.profile, &answer, now_secs) {
                            burst = fb.is_correct;
                            self.persist();
                        }
                    }
                    if burst {
                        self.confetti.burst(ctx.content_rect(), 22);
                    }
                }
                LessonEvent::Continue => {
                    let mut finished = false;
                    if let Some(s) = &mut self.active_session {
                        if s.advance(
                            &mut self.profile,
                            &self.tracks,
                            self.challenges.len(),
                            now_secs,
                        )
                        .is_some()
                        {
                            finished = true;
                        }
                        self.lesson_ui.reset();
                    }
                    if finished {
                        self.persist();
                        self.confetti.burst(ctx.content_rect(), 110);
                    }
                }
            }
        }

        if let Some(act) = pending_action {
            self.handle_action(act, now_secs, time);
        }
        if let Some(sb_act) = pending_sandbox {
            self.handle_sandbox_action(sb_act);
        }

        let mut close_guidebook = false;
        if let Some(track_id) = self.guidebook_track_id.as_deref() {
            if let Some(track) = self.tracks.iter().find(|t| t.id == track_id) {
                if !render_guidebook_modal(&ctx, &pal, track, &self.overrides) {
                    close_guidebook = true;
                }
            } else {
                close_guidebook = true;
            }
        }
        if close_guidebook {
            self.guidebook_track_id = None;
        }

        if self.demo_upsell_open {
            let modal_resp = egui::Modal::new(egui::Id::unique("demo_upsell_modal"))
                .frame(
                    egui::Frame::new()
                        .fill(pal.surface)
                        .stroke(Stroke::new(pal.border_width.max(1.5), pal.blue))
                        .corner_radius(pal.radius())
                        .inner_margin(Margin::same(20)),
                )
                .show(&ctx, |ui| {
                    ui.set_width((ctx.content_rect().width() - 60.0).clamp(240.0, 460.0));
                    pill_badge(ui, "FREE DEMO", pal.blue, Color32::WHITE);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Included in FerrisQuest Full Edition")
                            .strong()
                            .size(pal.h(18.5))
                            .color(pal.text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "This Free Demo includes the animated Preface intro, all of Tier 0.5 (Python → Rust), the first 3 Sandbox puzzles, and 2 procedural puzzle generators.\n\n\
                            Upgrade to the Full Edition to unlock:",
                        )
                        .size(pal.body_font_size)
                        .color(pal.text_muted),
                    );
                    ui.add_space(6.0);
                    for line in [
                        "•  All 20 tracks & 74 lessons (Tiers 0.5 through 4)",
                        "•  All 210 interactive exercises & compiler diagnostics",
                        "•  All 34 handcrafted Sandbox coding puzzles",
                        "•  All 10 endless procedural puzzle archetypes",
                        "•  15 achievements & full Practice Hub mix",
                    ] {
                        ui.label(RichText::new(line).size(pal.body_font_size - 0.5).color(pal.text));
                        ui.add_space(2.0);
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if chunky_button(
                            ui,
                            "KEEP EXPLORING DEMO",
                            pal.orange,
                            pal.orange_dark,
                            Color32::WHITE,
                            Vec2::new(190.0, 36.0),
                            true,
                        )
                        .clicked()
                        {
                            self.demo_upsell_open = false;
                        }
                    });
                });
            if modal_resp.should_close() {
                self.demo_upsell_open = false;
            }
        }

        if self.reset_confirm {
            let modal_resp = egui::Modal::new(egui::Id::unique("reset_modal"))
                .frame(
                    egui::Frame::new()
                        .fill(pal.surface)
                        .stroke(Stroke::new(pal.border_width.max(1.2), pal.red))
                        .corner_radius(pal.radius())
                        .inner_margin(Margin::same(18)),
                )
                .show(&ctx, |ui| {
                    ui.set_width((ctx.content_rect().width() - 60.0).clamp(240.0, 420.0));
                    ui.label(
                        RichText::new("Reset All Progress?")
                            .strong()
                            .size(pal.h(18.0))
                            .color(pal.red),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "This clears your XP, streak, stars, completed lessons, missed-question queue, achievements, and solved sandbox puzzles. Your light/dark theme preference is kept.",
                        )
                        .size(pal.body_font_size)
                        .color(pal.text_muted),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if chunky_button(
                            ui,
                            "Yes, Reset",
                            pal.red,
                            pal.red_dark,
                            Color32::WHITE,
                            Vec2::new(124.0, 36.0),
                            true,
                        )
                        .clicked()
                        {
                            let dark = self.profile.dark_mode;
                            let seen_intro = self.profile.seen_intro;
                            let rustc_ver = self.sandbox.rustc_version.clone();
                            let checking = self.sandbox.checking_rustc;
                            // Cancel any in-flight Sandbox compile so it can never re-award XP after reset!
                            self.compile_gen = self.compile_gen.wrapping_add(1);
                            self.compile_rx = None;
                            self.profile = UserProfile::default();
                            self.profile.dark_mode = dark;
                            self.profile.seen_intro = seen_intro;
                            self.active_session = None;
                            self.lesson_ui.reset();
                            self.guidebook_track_id = None;
                            self.demo_upsell_open = false;
                            self.intro_state = IntroState::default();
                            self.confetti = ConfettiSystem::default();
                            self.pillar_filter = None;
                            self.toast = None;
                            self.sandbox = SandboxState::new(&self.challenges);
                            self.sandbox.rustc_version = rustc_ver;
                            self.sandbox.checking_rustc = checking;
                            self.reset_confirm = false;
                            self.persist();
                        }
                        if ui.button("Cancel").clicked() {
                            self.reset_confirm = false;
                        }
                    });
                });
            if modal_resp.should_close() {
                self.reset_confirm = false;
            }
        }

        self.confetti.update_and_paint(&ctx, dt);
    }
}
