//! Interactive Rust Sandbox Workbench — 34 live-compilable puzzles with
//! category filtering, keyword search, solved counters, and strict `bounded_frame` layout.

use crate::theme::{Palette, bounded_frame, card_frame, chunky_button, code_block, pill_badge, rgb};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::compiler::CompileRunResult;
use ferris_core::curriculum::procedural::{GeneratedPuzzle, PuzzleArchetype, generate_puzzle};
use ferris_core::editor_config::LayoutConfig;
use ferris_core::model::{SandboxCategory, SandboxChallenge, UserProfile};
use std::collections::BTreeSet;

pub const DEMO_SANDBOX_COUNT: usize = 3;

pub struct SandboxState {
    pub selected_idx: usize,
    pub category_filter: Option<SandboxCategory>,
    pub search_query: String,
    pub code: String,
    pub rustc_version: Option<String>,
    pub checking_rustc: bool,
    pub is_running: bool,
    pub last_result: Option<CompileRunResult>,
    pub show_solution: bool,
    pub passed_banner: Option<String>,
    pub active_procedural: Option<GeneratedPuzzle>,
    pub procedural_archetype: Option<PuzzleArchetype>,
    pub procedural_seed: u64,
    pub session_solved_procedural: BTreeSet<String>,
    pub editor_drag_accum: f32,
    category_counts: [usize; 10],
    haystacks: Vec<String>,
    cached_filter_key: (Option<SandboxCategory>, String),
    filtered_indices: Vec<usize>,
}

impl SandboxState {
    pub fn new(challenges: &[SandboxChallenge]) -> Self {
        let code = challenges
            .first()
            .map(|c| c.starter_code.to_string())
            .unwrap_or_default();
        let mut category_counts = [0usize; 10];
        let mut haystacks = Vec::with_capacity(challenges.len());
        for ch in challenges {
            if let Some(pos) = SandboxCategory::ALL.iter().position(|&c| c == ch.category) {
                category_counts[pos] += 1;
            }
            haystacks.push(
                format!(
                    "{} {} {} {} {}",
                    ch.title,
                    ch.description,
                    ch.category.label(),
                    ch.difficulty,
                    ch.source_name
                )
                .to_lowercase(),
            );
        }
        let filtered_indices: Vec<usize> = (0..challenges.len()).collect();
        Self {
            selected_idx: 0,
            category_filter: None,
            search_query: String::new(),
            code,
            rustc_version: None,
            checking_rustc: true,
            is_running: false,
            last_result: None,
            show_solution: false,
            passed_banner: None,
            active_procedural: None,
            procedural_archetype: None,
            procedural_seed: 1001,
            session_solved_procedural: BTreeSet::new(),
            editor_drag_accum: 0.0,
            category_counts,
            haystacks,
            cached_filter_key: (None, String::new()),
            filtered_indices,
        }
    }

    pub fn select(&mut self, challenges: &[SandboxChallenge], idx: usize) {
        if let Some(ch) = challenges.get(idx) {
            self.selected_idx = idx;
            self.active_procedural = None;
            self.code = ch.starter_code.to_string();
            self.last_result = None;
            self.show_solution = false;
            self.passed_banner = None;
        }
    }

    pub fn load_procedural(&mut self, puzzle: GeneratedPuzzle) {
        self.code = puzzle.starter_code.clone();
        self.active_procedural = Some(puzzle);
        self.last_result = None;
        self.show_solution = false;
        self.passed_banner = None;
    }

    pub fn next_seed(&mut self) -> u64 {
        let now_nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(17);
        self.procedural_seed = self
            .procedural_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407 ^ now_nanos);
        self.procedural_seed
    }

    pub fn reset_active(&mut self, challenges: &[SandboxChallenge]) {
        if let Some(p) = &self.active_procedural {
            self.code = p.starter_code.clone();
            self.last_result = None;
            self.show_solution = false;
            self.passed_banner = None;
        } else {
            let idx = self.selected_idx;
            self.select(challenges, idx);
        }
    }

    fn refresh_filter_cache(&mut self) {
        let q = self.search_query.trim().to_lowercase();
        if self.cached_filter_key.0 == self.category_filter && self.cached_filter_key.1 == q {
            return;
        }
        self.cached_filter_key = (self.category_filter, q.clone());
        self.filtered_indices.clear();
        for idx in 0..self.haystacks.len() {
            if !q.is_empty() && !self.haystacks[idx].contains(&q) {
                continue;
            }
            self.filtered_indices.push(idx);
        }
    }
}

pub enum SandboxAction {
    Run,
    Reset,
    ToggleSolution,
    Select(usize),
    GenerateProcedural,
    DemoUpsell,
}

pub fn render_sandbox(
    ui: &mut Ui,
    pal: &Palette,
    challenges: &[SandboxChallenge],
    state: &mut SandboxState,
    profile: &UserProfile,
    layout: &mut LayoutConfig,
    show_drag_handles: bool,
) -> Option<SandboxAction> {
    let mut action = None;

    // Header
    ui.horizontal_wrapped(|ui| {
        let badge_w = 240.0;
        let text_w = (ui.available_width() - badge_w - 16.0).max(200.0);
        ui.allocate_ui_with_layout(
            Vec2::new(text_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.label(
                    RichText::new(format!(
                        "Coding Sandbox ({}/{} solved • {} generated)",
                        profile.sandbox_solved.len(),
                        challenges.len(),
                        profile.procedural_solved
                    ))
                    .strong()
                    .size(pal.h(22.0))
                    .color(pal.text),
                );
                ui.label(
                    RichText::new(
                        "Filter puzzles by category, or generate endless fresh Rust challenges compiled with local `rustc`.",
                    )
                    .size(pal.body_font_size - 0.5)
                    .color(pal.text_muted),
                );
            },
        );
        if state.checking_rustc {
            pill_badge(
                ui,
                "Checking rustc...",
                pal.blue.linear_multiply(0.18),
                pal.blue,
            );
        } else if let Some(ver) = &state.rustc_version {
            let short_ver = ver
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            pill_badge(
                ui,
                format!("READY: {short_ver}"),
                pal.green.linear_multiply(0.18),
                pal.green,
            );
        } else {
            pill_badge(
                ui,
                "rustc not found on PATH",
                pal.red.linear_multiply(0.18),
                pal.red,
            );
        }
    });

    ui.add_space(pal.card_gap);

    // Search + Category filter box (strictly bounded!)
    let filter_frame = egui::Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(pal.border_width, pal.border))
        .corner_radius(pal.radius())
        .inner_margin(Margin::same(10));
    bounded_frame(ui, filter_frame, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("SEARCH:")
                    .strong()
                    .size(11.5)
                    .color(pal.text_muted),
            );
            let clear_w = if state.search_query.is_empty() { 0.0 } else { 64.0 };
            let edit_w = (ui.available_width() - clear_w - 8.0).max(120.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.search_query)
                    .hint_text("find puzzle (e.g. fizzbuzz, borrow, hashmap, mutex, E0502)...")
                    .desired_width(edit_w),
            );
            if !state.search_query.is_empty() && ui.button("Clear").clicked() {
                state.search_query.clear();
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            let all_active = state.category_filter.is_none();
            if cat_chip(
                ui,
                pal,
                &format!("All ({})", challenges.len()),
                all_active,
                pal.orange,
            ) {
                state.category_filter = None;
            }
            for (cat_i, cat) in SandboxCategory::ALL.iter().copied().enumerate() {
                let count = state.category_counts[cat_i];
                let active = state.category_filter == Some(cat);
                if cat_chip(
                    ui,
                    pal,
                    &format!("{} ({count})", cat.label()),
                    active,
                    pal.blue,
                ) {
                    state.category_filter = if active { None } else { Some(cat) };
                }
            }
        });
    });

    ui.add_space(pal.card_gap);

    // Procedural Puzzle Generator bar (endless compilable challenges!)
    let proc_frame = egui::Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(pal.border_width, pal.blue.linear_multiply(0.75)))
        .corner_radius(pal.radius())
        .inner_margin(Margin::symmetric(10, 8));
    bounded_frame(ui, proc_frame, |ui| {
        ui.horizontal_wrapped(|ui| {
            pill_badge(ui, "PROCEDURAL", pal.blue, Color32::WHITE);
            let sel_label = match state.procedural_archetype {
                None => "Random Archetype",
                Some(a) => a.label(),
            };
            ui.add_enabled_ui(!state.is_running, |ui| {
                let prev_arch = state.procedural_archetype;
                egui::ComboBox::from_id_salt("sb_proc_arch")
                    .selected_text(sel_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.procedural_archetype, None, "Random Archetype");
                        for arch in PuzzleArchetype::ALL {
                            let allowed = !cfg!(feature = "demo")
                                || PuzzleArchetype::DEMO_ALLOWED.contains(&arch);
                            let lbl = if allowed {
                                arch.label().to_string()
                            } else {
                                format!("{} (Full)", arch.label())
                            };
                            if ui
                                .selectable_value(&mut state.procedural_archetype, Some(arch), lbl)
                                .clicked()
                                && !allowed
                            {
                                state.procedural_archetype = prev_arch;
                                action = Some(SandboxAction::DemoUpsell);
                            }
                        }
                    });
            });
            if chunky_button(
                ui,
                "GENERATE NEW PUZZLE",
                pal.blue,
                pal.blue_dark,
                Color32::WHITE,
                Vec2::new(178.0, 30.0),
                !state.is_running,
            )
            .clicked()
            {
                let seed = state.next_seed();
                let arch = state.procedural_archetype;
                #[cfg(feature = "demo")]
                let arch = match arch {
                    Some(a) if PuzzleArchetype::DEMO_ALLOWED.contains(&a) => Some(a),
                    _ => Some(
                        PuzzleArchetype::DEMO_ALLOWED
                            [(seed as usize) % PuzzleArchetype::DEMO_ALLOWED.len()],
                    ),
                };
                state.load_procedural(generate_puzzle(seed, arch));
                action = Some(SandboxAction::GenerateProcedural);
            }
            if let Some(p) = &state.active_procedural {
                ui.label(
                    RichText::new(format!("Active seed: #{:08x}", p.seed))
                        .monospace()
                        .size(11.5)
                        .color(pal.text_muted),
                );
            } else {
                ui.label(
                    RichText::new("Fresh compilable Rust puzzles on demand")
                        .size(11.5)
                        .color(pal.text_muted),
                );
            }
        });
    });

    ui.add_space(pal.card_gap);

    state.refresh_filter_cache();
    let matching: Vec<(usize, &SandboxChallenge)> = state
        .filtered_indices
        .iter()
        .copied()
        .filter_map(|idx| {
            let ch = challenges.get(idx)?;
            if let Some(cat) = state.category_filter
                && ch.category != cat
            {
                return None;
            }
            Some((idx, ch))
        })
        .collect();

    // Mathematically exact split width so editor never pushes off-screen!
    let content_rect = ui.ctx().content_rect();
    let bottom_reserve = if content_rect.width() < 860.0 {
        76.0
    } else {
        24.0
    };
    let avail_to_screen_bottom =
        (content_rect.bottom() - ui.cursor().top() - bottom_reserve).max(200.0);
    let viewport_cap = (content_rect.height() - 120.0 - bottom_reserve).max(220.0);
    // Card padding (8*2) + "X puzzle(s) shown" label (~20) + spacing (4) + buffer (4)
    let list_chrome_h = 44.0;
    let desktop_list_h =
        (avail_to_screen_bottom.clamp(viewport_cap * 0.55, viewport_cap) - list_chrome_h)
            .max(180.0);
    let mobile_list_h = (content_rect.height() * 0.42).clamp(200.0, 420.0);

    let avail = ui.available_width();
    if avail >= 740.0 {
        let gap = if show_drag_handles { 14.0 } else { 12.0 };
        let max_list_w = (avail - 320.0).max(200.0);
        let list_w = layout.sandbox_list_width.clamp(180.0, max_list_w.min(520.0));
        let editor_w = (avail - list_w - gap).max(260.0);
        let mut dragged_dx = 0.0f32;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Pass the full target height (not 0.0!) so egui's nested ScrollArea doesn't
            // collapse down to its 64px min_scrolled_height!
            let list_col_h = desktop_list_h + list_chrome_h;
            ui.allocate_ui_with_layout(
                Vec2::new(list_w, list_col_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(list_w);
                    ui.set_min_width(list_w);
                    render_puzzle_list(
                        ui,
                        pal,
                        &matching,
                        state.selected_idx,
                        state.active_procedural.is_some(),
                        state.is_running,
                        profile,
                        desktop_list_h,
                        &mut action,
                    );
                },
            );

            if show_drag_handles {
                let (grip_rect, grip_resp) = ui.allocate_exact_size(
                    Vec2::new(gap, list_col_h.min(360.0)),
                    egui::Sense::drag(),
                );
                if grip_resp.hovered() || grip_resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                if grip_resp.dragged() {
                    dragged_dx = grip_resp.drag_delta().x;
                }
                let line_col = if grip_resp.dragged() || grip_resp.hovered() {
                    pal.orange
                } else {
                    pal.orange.linear_multiply(0.45)
                };
                ui.painter().rect_filled(
                    egui::Rect::from_center_size(
                        grip_rect.center(),
                        Vec2::new(3.0, grip_rect.height().min(96.0)),
                    ),
                    CornerRadius::same(2),
                    line_col,
                );
                grip_resp.on_hover_text(format!(
                    "Drag to resize puzzle list ({:.0} px)",
                    layout.sandbox_list_width
                ));
            } else {
                ui.add_space(gap);
            }

            ui.allocate_ui_with_layout(
                Vec2::new(editor_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(editor_w);
                    ui.set_min_width(editor_w);
                    render_editor_pane(
                        ui,
                        pal,
                        challenges,
                        state,
                        profile,
                        layout,
                        show_drag_handles,
                        &mut action,
                    );
                },
            );
        });
        if dragged_dx.abs() > 0.0 {
            layout.sandbox_list_width =
                (layout.sandbox_list_width + dragged_dx).clamp(180.0, max_list_w.min(520.0));
        }
    } else {
        render_puzzle_list(
            ui,
            pal,
            &matching,
            state.selected_idx,
            state.active_procedural.is_some(),
            state.is_running,
            profile,
            mobile_list_h,
            &mut action,
        );
        ui.add_space(pal.card_gap);
        render_editor_pane(
            ui,
            pal,
            challenges,
            state,
            profile,
            layout,
            show_drag_handles,
            &mut action,
        );
    }

    action
}

fn render_puzzle_list(
    ui: &mut Ui,
    pal: &Palette,
    matching: &[(usize, &SandboxChallenge)],
    selected_idx: usize,
    procedural_active: bool,
    is_running: bool,
    profile: &UserProfile,
    max_h: f32,
    action: &mut Option<SandboxAction>,
) {
    let frame = egui::Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(pal.border_width, pal.border))
        .corner_radius(pal.radius())
        .inner_margin(Margin::same(8));
    bounded_frame(ui, frame, |ui| {
        ui.label(
            RichText::new(format!("{} puzzle(s) shown", matching.len()))
                .size(11.5)
                .color(pal.text_muted),
        );
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("sb_puzzle_scroll")
            .max_height(max_h)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .show(ui, |ui| {
                let row_outer = (ui.available_width() - 8.0).max(120.0);
                ui.set_max_width(row_outer);
                if matching.is_empty() {
                    ui.label(
                        RichText::new("No puzzles match your filter.")
                            .italics()
                            .color(pal.text_muted),
                    );
                }
                for &(idx, ch) in matching {
                    let solved = profile.sandbox_solved.contains(ch.id);
                    let selected = !procedural_active && idx == selected_idx;
                    let demo_locked = cfg!(feature = "demo") && idx >= DEMO_SANDBOX_COUNT;
                    let row_id = ui.make_persistent_id(("sb_puzzle_row", ch.id));
                    let hovered = !is_running
                        && ui
                            .ctx()
                            .read_response(row_id)
                            .is_some_and(|r| r.hovered());
                    let bg = if selected {
                        pal.orange.linear_multiply(0.22)
                    } else if hovered {
                        pal.surface_alt
                    } else if solved {
                        pal.green.linear_multiply(0.1)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let border = if selected {
                        pal.orange
                    } else if hovered {
                        pal.blue
                    } else if solved {
                        pal.green
                    } else {
                        pal.border.linear_multiply(0.5)
                    };
                    let row_frame = egui::Frame::new()
                        .fill(bg)
                        .stroke(Stroke::new(if selected || hovered { 1.6 } else { 1.0 }, border))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(Margin::symmetric(8, 6));
                    let inner = bounded_frame(ui, row_frame, |ui| {
                        let fg = if demo_locked || (is_running && !selected) {
                            pal.text_muted
                        } else if selected {
                            pal.orange
                        } else {
                            pal.text
                        };
                        ui.horizontal_wrapped(|ui| {
                            let mark = if demo_locked {
                                "FULL"
                            } else if solved {
                                "[OK]"
                            } else {
                                "[  ]"
                            };
                            ui.label(
                                RichText::new(mark)
                                    .monospace()
                                    .size(10.5)
                                    .color(if demo_locked {
                                        pal.blue
                                    } else if solved {
                                        pal.green
                                    } else {
                                        pal.text_muted
                                    }),
                            );
                            ui.label(
                                RichText::new(ch.title)
                                    .strong()
                                    .size(12.5)
                                    .color(fg),
                            );
                        });
                        ui.label(
                            RichText::new(format!(
                                "{} • {} • +{} XP",
                                ch.category.label(),
                                ch.difficulty,
                                ch.xp_reward
                            ))
                            .size(10.5)
                            .color(pal.text_muted),
                        );
                    });
                    let resp = ui.interact(
                        inner.response.rect,
                        row_id,
                        if is_running {
                            egui::Sense::hover()
                        } else {
                            egui::Sense::click()
                        },
                    );
                    if !is_running && resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if !is_running && resp.clicked() {
                        *action = if demo_locked {
                            Some(SandboxAction::DemoUpsell)
                        } else {
                            Some(SandboxAction::Select(idx))
                        };
                    }
                    ui.add_space(4.0);
                }
            });
    });
}

fn render_editor_pane(
    ui: &mut Ui,
    pal: &Palette,
    challenges: &[SandboxChallenge],
    state: &mut SandboxState,
    profile: &UserProfile,
    layout: &mut LayoutConfig,
    show_drag_handles: bool,
    action: &mut Option<SandboxAction>,
) {
    let (
        cat_label,
        difficulty,
        source_label,
        source_color,
        xp_reward,
        is_solved,
        title,
        description,
        expected_out,
        solution_code,
    ): (
        &str,
        &str,
        String,
        Color32,
        u32,
        bool,
        String,
        String,
        String,
        String,
    ) = if let Some(p) = &state.active_procedural {
        (
            p.category.label(),
            p.difficulty,
            format!("Procedural #{:08x}", p.seed),
            pal.blue,
            p.xp_reward,
            state.session_solved_procedural.contains(&p.id),
            p.title.clone(),
            p.description.clone(),
            p.expected_output_contains.clone(),
            p.solution_code.clone(),
        )
    } else if let Some(ch) = challenges.get(state.selected_idx) {
        (
            ch.category.label(),
            ch.difficulty,
            ch.source_name.to_string(),
            rgb(ch.pillar.color_rgb()),
            ch.xp_reward,
            profile.sandbox_solved.contains(ch.id),
            ch.title.to_string(),
            ch.description.to_string(),
            ch.expected_output_contains.to_string(),
            ch.solution_code.to_string(),
        )
    } else {
        return;
    };

    bounded_frame(ui, card_frame(pal), |ui| {
        ui.horizontal_wrapped(|ui| {
            pill_badge(ui, cat_label, pal.blue, Color32::WHITE);
            pill_badge(
                ui,
                difficulty,
                pal.orange.linear_multiply(0.22),
                pal.orange,
            );
            pill_badge(ui, source_label, source_color, Color32::WHITE);
            pill_badge(
                ui,
                format!("+{xp_reward} XP"),
                pal.gold.linear_multiply(0.2),
                pal.gold,
            );
            if is_solved {
                pill_badge(ui, "SOLVED", pal.green, Color32::WHITE);
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(title).strong().size(pal.h(18.0)).color(pal.text));
        ui.label(
            RichText::new(description)
                .size(pal.body_font_size)
                .color(pal.text_muted),
        );
        let escaped_expected = expected_out.replace('\n', "\\n");
        ui.label(
            RichText::new(format!(
                "Expected output contains: \"{escaped_expected}\""
            ))
            .monospace()
            .size(12.0)
            .color(pal.blue),
        );
    });

    ui.add_space(8.0);

    let ed_frame = egui::Frame::new()
        .fill(pal.code_bg)
        .stroke(Stroke::new(pal.border_width, pal.border))
        .corner_radius(pal.radius())
        .inner_margin(Margin::same(10));
    bounded_frame(ui, ed_frame, |ui| {
        let ed_resp = ui.add_enabled(
            !state.is_running,
            egui::TextEdit::multiline(&mut state.code)
                .code_editor()
                .text_color(Color32::from_rgb(236, 243, 250))
                .font(egui::FontId::monospace(pal.code_font_size))
                .desired_width(f32::INFINITY)
                .desired_rows(layout.sandbox_editor_rows.clamp(6, 36)),
        );
        if ed_resp.has_focus()
            && !state.is_running
            && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter))
        {
            *action = Some(SandboxAction::Run);
        }
    });

    if show_drag_handles {
        let handle_w = ui.available_width().max(80.0);
        let (h_rect, h_resp) =
            ui.allocate_exact_size(Vec2::new(handle_w, 10.0), egui::Sense::drag());
        if h_resp.hovered() || h_resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if h_resp.dragged() {
            let row_px = (pal.code_font_size * 1.25).max(12.0);
            state.editor_drag_accum += h_resp.drag_delta().y;
            let drag_rows = (state.editor_drag_accum / row_px).trunc() as isize;
            if drag_rows != 0 {
                state.editor_drag_accum -= drag_rows as f32 * row_px;
                let next = (layout.sandbox_editor_rows as isize + drag_rows).clamp(6, 36);
                layout.sandbox_editor_rows = next as usize;
            }
        } else {
            state.editor_drag_accum = 0.0;
        }
        let col = if h_resp.dragged() || h_resp.hovered() {
            pal.orange
        } else {
            pal.orange.linear_multiply(0.45)
        };
        ui.painter().rect_filled(
            egui::Rect::from_center_size(h_rect.center(), Vec2::new(84.0, 3.0)),
            CornerRadius::same(2),
            col,
        );
        h_resp.on_hover_text(format!(
            "Drag to resize code editor ({} rows)",
            layout.sandbox_editor_rows
        ));
    }

    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        let run_label = if state.is_running {
            "RUNNING..."
        } else {
            "COMPILE & RUN"
        };
        if chunky_button(
            ui,
            run_label,
            pal.orange,
            pal.orange_dark,
            Color32::WHITE,
            Vec2::new(160.0, 38.0),
            !state.is_running,
        )
        .on_hover_text("Shortcut: Ctrl+Enter (Cmd+Enter on macOS)")
        .clicked()
        {
            *action = Some(SandboxAction::Run);
        }
        if ui
            .add_enabled(
                !state.is_running,
                egui::Button::new(RichText::new("Reset Code").strong().size(13.0))
                    .corner_radius(pal.radius()),
            )
            .clicked()
        {
            *action = Some(SandboxAction::Reset);
        }
        if ui
            .add(
                egui::Button::new(
                    RichText::new(if state.show_solution {
                        "Hide Solution"
                    } else {
                        "Show Solution"
                    })
                    .strong()
                    .size(13.0),
                )
                .corner_radius(pal.radius()),
            )
            .clicked()
        {
            *action = Some(SandboxAction::ToggleSolution);
        }
    });

    if state.show_solution {
        ui.add_space(8.0);
        ui.label(
            RichText::new("Reference Solution:")
                .strong()
                .size(12.5)
                .color(pal.blue),
        );
        code_block(ui, pal, &solution_code, pal.code_font_size);
    }

    if let Some(msg) = &state.passed_banner {
        ui.add_space(8.0);
        let pass_frame = egui::Frame::new()
            .fill(pal.green.linear_multiply(0.16))
            .stroke(Stroke::new(1.5, pal.green))
            .corner_radius(pal.radius())
            .inner_margin(Margin::symmetric(12, 8));
        bounded_frame(ui, pass_frame, |ui| {
            ui.label(RichText::new(msg).strong().size(14.0).color(pal.green));
        });
    }

    if let Some(res) = &state.last_result {
        ui.add_space(8.0);
        let output_matches = if state.active_procedural.is_some() {
            res.stdout.trim() == expected_out.trim()
        } else {
            res.stdout.contains(&expected_out)
        };
        let (border, status_text, status_color) =
            if res.compiled && res.exit_code == Some(0) && !res.timed_out && output_matches {
                (pal.green, "COMPILED & EXECUTED (EXIT 0)", pal.green)
            } else if res.compiled && res.exit_code == Some(0) && !res.timed_out {
                (pal.gold, "OUTPUT DID NOT MATCH EXPECTED", pal.gold)
            } else if res.timed_out {
                (pal.red, "TIMED OUT (5s LIMIT)", pal.red)
            } else if res.compiled {
                (pal.gold, "EXITED WITH NON-ZERO CODE", pal.gold)
            } else {
                (pal.red, "COMPILATION FAILED", pal.red)
            };
        let out_frame = egui::Frame::new()
            .fill(pal.code_bg)
            .stroke(Stroke::new(1.2, border))
            .corner_radius(pal.radius())
            .inner_margin(Margin::same(12));
        bounded_frame(ui, out_frame, |ui| {
            ui.label(RichText::new(status_text).strong().size(12.0).color(status_color));
            if !res.stdout.is_empty() {
                ui.add_space(5.0);
                ui.label(RichText::new("stdout:").size(11.5).color(pal.text_muted));
                egui::ScrollArea::horizontal()
                    .id_salt("sb_stdout_scroll")
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&res.stdout)
                                .monospace()
                                .color(Color32::from_rgb(236, 243, 250)),
                        );
                    });
            }
            if !res.stderr.trim().is_empty() {
                ui.add_space(5.0);
                ui.label(RichText::new("stderr / rustc:").size(11.5).color(pal.text_muted));
                egui::ScrollArea::horizontal()
                    .id_salt("sb_stderr_scroll")
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&res.stderr)
                                .monospace()
                                .size(12.0)
                                .color(if res.compiled && !res.timed_out {
                                    // Always use bright terminal amber on dark `code_bg`, even in Light Mode!
                                    Color32::from_rgb(245, 190, 96)
                                } else {
                                    Color32::from_rgb(255, 178, 170)
                                }),
                        );
                    });
            }
        });
    }
}

fn cat_chip(ui: &mut Ui, pal: &Palette, text: &str, active: bool, accent: Color32) -> bool {
    let bg = if active { accent } else { pal.surface_alt };
    let fg = if active { Color32::WHITE } else { pal.text_muted };
    let stroke = if active { accent } else { pal.border };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg).strong().size(11.5))
            .fill(bg)
            .stroke(Stroke::new(1.0, stroke))
            .corner_radius(CornerRadius::same(3)),
    )
    .clicked()
}
