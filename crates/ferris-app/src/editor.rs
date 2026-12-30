//! Feature-gated live In-App Editor (`--features editor`, toggle with `F12`).
//! Edit box dimensions, spacing, corner radius, borders, colors, typography/tracking,
//! and Tier headers, Track titles/guidebooks, Lesson notes, and Exercise text live —
//! exporting `ferris_layout.json` and `ferris_content_overrides.json`.

use crate::theme::{Palette, bounded_frame, chunky_button, pill_badge};
use crate::views::intro::{DEFAULT_INTRO_FOOTER, SLIDES};
use egui::{Color32, Margin, RichText, Stroke, Ui, Vec2};
use ferris_core::editor_config::{
    ContentOverrides, ExerciseOverride, IntroSlideOverride, LayoutConfig, LessonOverride,
    PillarOverride, TrackOverride, default_layout_path, default_overrides_path, save_layout,
    save_overrides, try_load_layout, try_load_overrides,
};
use ferris_core::model::{Pillar, Track};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTab {
    Layout,
    Typography,
    Content,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSection {
    Intro,
    Tiers,
    Tracks,
    Lessons,
}

pub enum EditorAction {
    PreviewIntro(usize),
}

pub struct DevEditorState {
    pub open: bool,
    pub tab: EditorTab,
    pub content_section: ContentSection,
    pub selected_intro_idx: usize,
    pub intro_bullets_draft: Option<(usize, u64, String)>,
    pub reload_gen: u64,
    pub selected_pillar_idx: usize,
    pub selected_track_idx: usize,
    pub selected_lesson_idx: usize,
    pub selected_exercise_idx: usize,
    pub status: Option<(String, bool)>,
}

impl Default for DevEditorState {
    fn default() -> Self {
        Self {
            open: true,
            tab: EditorTab::Content,
            content_section: ContentSection::Intro,
            selected_intro_idx: 0,
            intro_bullets_draft: None,
            reload_gen: 0,
            selected_pillar_idx: 0,
            selected_track_idx: 0,
            selected_lesson_idx: 0,
            selected_exercise_idx: 0,
            status: None,
        }
    }
}

pub fn render_editor_panel(
    ui: &mut Ui,
    pal: &Palette,
    state: &mut DevEditorState,
    layout: &mut LayoutConfig,
    overrides: &mut ContentOverrides,
    tracks: &[Track],
) -> Option<EditorAction> {
    let mut editor_action = None;
    egui::Panel::right("dev_editor_panel")
        .resizable(true)
        .default_size(330.0)
        .frame(
            egui::Frame::new()
                .fill(pal.sidebar)
                .stroke(Stroke::new(1.5, pal.orange))
                .inner_margin(Margin::same(12)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                pill_badge(ui, "EDITOR", pal.orange, Color32::WHITE);
                ui.label(
                    RichText::new("Live Inspector (F12)")
                        .strong()
                        .size(14.0)
                        .color(pal.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("✕").clicked() {
                        state.open = false;
                    }
                });
            });
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.tab, EditorTab::Layout, "Layout");
                ui.selectable_value(&mut state.tab, EditorTab::Typography, "Type & Tracking");
                ui.selectable_value(&mut state.tab, EditorTab::Content, "Content");
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("dev_editor_scroll")
                .show(ui, |ui| {
                    match state.tab {
                        EditorTab::Layout => {
                            ui.label(RichText::new("Box Sizing & Placement").strong().color(pal.orange));
                            ui.checkbox(&mut layout.show_drag_handles, "Show drag-to-resize handles on canvas");
                            ui.add(egui::Slider::new(&mut layout.content_max_width, 520.0..=1400.0).text("Content max width"));
                            ui.add(egui::Slider::new(&mut layout.sandbox_max_width, 640.0..=1500.0).text("Sandbox max width"));
                            ui.add(egui::Slider::new(&mut layout.sandbox_list_width, 180.0..=520.0).text("Sandbox list width"));
                            ui.add(egui::Slider::new(&mut layout.sandbox_editor_rows, 6..=36).text("Sandbox editor rows"));
                            ui.add(egui::Slider::new(&mut layout.outer_padding, 6.0..=40.0).text("Outer margin"));
                            ui.add(egui::Slider::new(&mut layout.card_padding, 4.0..=32.0).text("Card padding"));
                            ui.add(egui::Slider::new(&mut layout.card_gap, 2.0..=24.0).text("Gap between boxes"));
                            ui.add(egui::Slider::new(&mut layout.roadmap_columns, 1..=3).text("Roadmap columns"));
                            ui.add_space(8.0);

                            ui.label(RichText::new("Shape & Borders").strong().color(pal.orange));
                            let mut r = layout.corner_radius as i32;
                            if ui.add(egui::Slider::new(&mut r, 0..=20).text("Corner radius")).changed() {
                                layout.corner_radius = r as u8;
                            }
                            ui.add(egui::Slider::new(&mut layout.border_width, 0.5..=3.0).text("Border width"));
                            ui.add_space(8.0);

                            ui.label(RichText::new("Accent Colors").strong().color(pal.orange));
                            ui.horizontal(|ui| {
                                ui.label("Primary Orange:");
                                ui.color_edit_button_srgb(&mut layout.accent_orange);
                            });
                            ui.horizontal(|ui| {
                                ui.label("Primary Blue:");
                                ui.color_edit_button_srgb(&mut layout.accent_blue);
                            });
                        }

                        EditorTab::Typography => {
                            ui.label(RichText::new("Font Scale & Tracking").strong().color(pal.blue));
                            ui.add(egui::Slider::new(&mut layout.body_font_size, 11.0..=22.0).text("Body size"));
                            ui.add(egui::Slider::new(&mut layout.code_font_size, 10.0..=22.0).text("Code size"));
                            ui.add(egui::Slider::new(&mut layout.heading_scale, 0.75..=1.5).text("Heading scale"));
                            ui.add(egui::Slider::new(&mut layout.letter_spacing, -1.0..=6.0).text("Letter spacing"));
                            ui.add_space(8.0);
                            let note_frame = egui::Frame::new()
                                .fill(pal.surface)
                                .stroke(Stroke::new(1.0, pal.border))
                                .corner_radius(pal.radius())
                                .inner_margin(Margin::same(8));
                            bounded_frame(ui, note_frame, |ui| {
                                ui.label(
                                    RichText::new(
                                        "Note: Uniform letter spacing (tracking), sizes, and scale apply live. \
                                        True per-pair glyph kerning (e.g. AV vs To) comes from the font's OpenType tables.",
                                    )
                                    .size(11.5)
                                    .color(pal.text_muted),
                                );
                            });
                        }

                        EditorTab::Content => {
                            ui.horizontal_wrapped(|ui| {
                                ui.selectable_value(&mut state.content_section, ContentSection::Intro, "Intro");
                                ui.selectable_value(&mut state.content_section, ContentSection::Tiers, "Tiers");
                                ui.selectable_value(&mut state.content_section, ContentSection::Tracks, "Tracks");
                                ui.selectable_value(&mut state.content_section, ContentSection::Lessons, "Lessons");
                            });
                            ui.add_space(6.0);

                            match state.content_section {
                                ContentSection::Intro => {
                                    state.selected_intro_idx = state.selected_intro_idx.min(SLIDES.len() - 1);
                                    let idx = state.selected_intro_idx;
                                    let slide = &SLIDES[idx];
                                    egui::ComboBox::from_label("Slide")
                                        .selected_text(format!("Slide {} — {}", idx + 1, slide.title))
                                        .show_ui(ui, |ui| {
                                            for (i, s) in SLIDES.iter().enumerate() {
                                                if ui
                                                    .selectable_value(
                                                        &mut state.selected_intro_idx,
                                                        i,
                                                        format!("Slide {} — {}", i + 1, s.title),
                                                    )
                                                    .changed()
                                                {
                                                    editor_action = Some(EditorAction::PreviewIntro(i));
                                                }
                                            }
                                        });

                                    let idx = state.selected_intro_idx;
                                    let slide = &SLIDES[idx];
                                    let key = ContentOverrides::intro_slide_key(idx);

                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("Editing {key}"))
                                                .strong()
                                                .color(pal.orange),
                                        );
                                        if ui.button("Preview This Slide").clicked() {
                                            editor_action = Some(EditorAction::PreviewIntro(idx));
                                        }
                                    });

                                    let mut tag = overrides
                                        .intro_slides
                                        .get(&key)
                                        .and_then(|e| e.tag.clone())
                                        .unwrap_or_else(|| slide.tag.to_string());
                                    ui.label("Tag Badge:");
                                    if ui.text_edit_singleline(&mut tag).changed() {
                                        overrides
                                            .intro_slides
                                            .entry(key.clone())
                                            .or_insert_with(IntroSlideOverride::default)
                                            .tag = Some(tag);
                                    }

                                    let mut title = overrides
                                        .intro_slides
                                        .get(&key)
                                        .and_then(|e| e.title.clone())
                                        .unwrap_or_else(|| slide.title.to_string());
                                    ui.label("Slide Title:");
                                    if ui.text_edit_singleline(&mut title).changed() {
                                        overrides
                                            .intro_slides
                                            .entry(key.clone())
                                            .or_insert_with(IntroSlideOverride::default)
                                            .title = Some(title);
                                    }

                                    let mut body = overrides
                                        .intro_slides
                                        .get(&key)
                                        .and_then(|e| e.body.clone())
                                        .unwrap_or_else(|| slide.body.to_string());
                                    ui.label("Body Text:");
                                    if ui
                                        .add(
                                            egui::TextEdit::multiline(&mut body)
                                                .desired_rows(4)
                                                .desired_width(f32::INFINITY),
                                        )
                                        .changed()
                                    {
                                        overrides
                                            .intro_slides
                                            .entry(key.clone())
                                            .or_insert_with(IntroSlideOverride::default)
                                            .body = Some(body);
                                    }

                                    // Keep raw draft buffer across frames so typing spaces & Enter never gets stripped!
                                    let needs_sync = match &state.intro_bullets_draft {
                                        Some((d_idx, d_gen, _)) => {
                                            *d_idx != idx || *d_gen != state.reload_gen
                                        }
                                        None => true,
                                    };
                                    if needs_sync {
                                        let seed = overrides
                                            .intro_slides
                                            .get(&key)
                                            .and_then(|e| e.bullets.as_ref())
                                            .map(|list| list.join("\n"))
                                            .unwrap_or_else(|| slide.bullets.join("\n"));
                                        state.intro_bullets_draft =
                                            Some((idx, state.reload_gen, seed));
                                    }
                                    let bullets_buf = &mut state
                                        .intro_bullets_draft
                                        .as_mut()
                                        .unwrap()
                                        .2;
                                    ui.label("Bullets (one per line):");
                                    if ui
                                        .add(
                                            egui::TextEdit::multiline(bullets_buf)
                                                .desired_rows(4)
                                                .desired_width(f32::INFINITY),
                                        )
                                        .changed()
                                    {
                                        let parsed: Vec<String> = bullets_buf
                                            .lines()
                                            .map(|l| l.trim().to_string())
                                            .filter(|l| !l.is_empty())
                                            .collect();
                                        overrides
                                            .intro_slides
                                            .entry(key.clone())
                                            .or_insert_with(IntroSlideOverride::default)
                                            .bullets = Some(parsed);
                                    }

                                    ui.add_space(6.0);
                                    if ui.button("Revert This Slide").clicked() {
                                        overrides.intro_slides.remove(&key);
                                        state.reload_gen = state.reload_gen.wrapping_add(1);
                                    }

                                    ui.add_space(10.0);
                                    ui.separator();
                                    let mut footer = overrides
                                        .intro_footer
                                        .clone()
                                        .unwrap_or_else(|| DEFAULT_INTRO_FOOTER.to_string());
                                    ui.label("Intro Footer Caption (all slides):");
                                    if ui
                                        .add(
                                            egui::TextEdit::multiline(&mut footer)
                                                .desired_rows(2)
                                                .desired_width(f32::INFINITY),
                                        )
                                        .changed()
                                    {
                                        overrides.intro_footer = Some(footer);
                                    }
                                    if ui.button("Revert Footer").clicked() {
                                        overrides.intro_footer = None;
                                    }
                                }

                                ContentSection::Tiers => {
                                    state.selected_pillar_idx = state.selected_pillar_idx.min(Pillar::ALL.len() - 1);
                                    let pillar = Pillar::ALL[state.selected_pillar_idx];
                                    egui::ComboBox::from_label("Tier")
                                        .selected_text(format!("{} — {}", pillar.badge_label(), pillar.title()))
                                        .show_ui(ui, |ui| {
                                            for (i, p) in Pillar::ALL.iter().enumerate() {
                                                ui.selectable_value(
                                                    &mut state.selected_pillar_idx,
                                                    i,
                                                    format!("{} — {}", p.badge_label(), p.title()),
                                                );
                                            }
                                        });
                                    let pillar = Pillar::ALL[state.selected_pillar_idx];
                                    let key = ContentOverrides::pillar_key(pillar);
                                    let existing = overrides.pillars.get(key);

                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("Editing {key}")).strong().color(pal.orange));

                                    let mut badge = existing
                                        .and_then(|e| e.badge_label.clone())
                                        .unwrap_or_else(|| pillar.badge_label().to_string());
                                    ui.label("Badge Label:");
                                    if ui.text_edit_singleline(&mut badge).changed() {
                                        overrides
                                            .pillars
                                            .entry(key.to_string())
                                            .or_insert_with(PillarOverride::default)
                                            .badge_label = Some(badge);
                                    }

                                    let mut title = overrides
                                        .pillars
                                        .get(key)
                                        .and_then(|e| e.title.clone())
                                        .unwrap_or_else(|| pillar.title().to_string());
                                    ui.label("Tier Title:");
                                    if ui.text_edit_singleline(&mut title).changed() {
                                        overrides
                                            .pillars
                                            .entry(key.to_string())
                                            .or_insert_with(PillarOverride::default)
                                            .title = Some(title);
                                    }

                                    let mut sub = overrides
                                        .pillars
                                        .get(key)
                                        .and_then(|e| e.subtitle.clone())
                                        .unwrap_or_else(|| pillar.subtitle().to_string());
                                    ui.label("Tier Subtitle:");
                                    if ui.add(egui::TextEdit::multiline(&mut sub).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                                        overrides
                                            .pillars
                                            .entry(key.to_string())
                                            .or_insert_with(PillarOverride::default)
                                            .subtitle = Some(sub);
                                    }

                                    ui.add_space(6.0);
                                    if ui.button("Revert This Tier").clicked() {
                                        overrides.pillars.remove(key);
                                    }
                                }

                                ContentSection::Tracks => {
                                    if tracks.is_empty() {
                                        return;
                                    }
                                    state.selected_track_idx = state.selected_track_idx.min(tracks.len() - 1);
                                    let track = &tracks[state.selected_track_idx];
                                    egui::ComboBox::from_label("Track")
                                        .selected_text(track.title)
                                        .show_ui(ui, |ui| {
                                            for (i, t) in tracks.iter().enumerate() {
                                                ui.selectable_value(&mut state.selected_track_idx, i, t.title);
                                            }
                                        });
                                    let track = &tracks[state.selected_track_idx];

                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("Track: {}", track.id)).strong().color(pal.orange));

                                    let mut title = overrides
                                        .tracks
                                        .get(track.id)
                                        .and_then(|e| e.title.clone())
                                        .unwrap_or_else(|| track.title.to_string());
                                    ui.label("Track Title:");
                                    if ui.text_edit_singleline(&mut title).changed() {
                                        overrides
                                            .tracks
                                            .entry(track.id.to_string())
                                            .or_insert_with(TrackOverride::default)
                                            .title = Some(title);
                                    }

                                    let mut src = overrides
                                        .tracks
                                        .get(track.id)
                                        .and_then(|e| e.source_name.clone())
                                        .unwrap_or_else(|| track.source_name.to_string());
                                    ui.label("Source Label:");
                                    if ui.text_edit_singleline(&mut src).changed() {
                                        overrides
                                            .tracks
                                            .entry(track.id.to_string())
                                            .or_insert_with(TrackOverride::default)
                                            .source_name = Some(src);
                                    }

                                    let mut desc = overrides
                                        .tracks
                                        .get(track.id)
                                        .and_then(|e| e.description.clone())
                                        .unwrap_or_else(|| track.description.to_string());
                                    ui.label("Description (Docs Hub):");
                                    if ui.add(egui::TextEdit::multiline(&mut desc).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                                        overrides
                                            .tracks
                                            .entry(track.id.to_string())
                                            .or_insert_with(TrackOverride::default)
                                            .description = Some(desc);
                                    }

                                    let mut gsum = overrides
                                        .tracks
                                        .get(track.id)
                                        .and_then(|e| e.guidebook_summary.clone())
                                        .unwrap_or_else(|| track.guidebook.summary.to_string());
                                    ui.label("Guidebook Summary:");
                                    if ui.add(egui::TextEdit::multiline(&mut gsum).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                                        overrides
                                            .tracks
                                            .entry(track.id.to_string())
                                            .or_insert_with(TrackOverride::default)
                                            .guidebook_summary = Some(gsum);
                                    }

                                    let mut gtip = overrides
                                        .tracks
                                        .get(track.id)
                                        .and_then(|e| e.guidebook_tip.clone())
                                        .unwrap_or_else(|| track.guidebook.rustup_tip.to_string());
                                    ui.label("Guidebook Tip:");
                                    if ui.text_edit_singleline(&mut gtip).changed() {
                                        overrides
                                            .tracks
                                            .entry(track.id.to_string())
                                            .or_insert_with(TrackOverride::default)
                                            .guidebook_tip = Some(gtip);
                                    }

                                    ui.add_space(6.0);
                                    if ui.button("Revert This Track").clicked() {
                                        overrides.tracks.remove(track.id);
                                    }
                                }

                                ContentSection::Lessons => {
                                    if tracks.is_empty() {
                                        return;
                                    }
                                    state.selected_track_idx = state.selected_track_idx.min(tracks.len() - 1);
                                    let track = &tracks[state.selected_track_idx];
                                    egui::ComboBox::from_label("Track")
                                        .selected_text(track.title)
                                        .show_ui(ui, |ui| {
                                            for (i, t) in tracks.iter().enumerate() {
                                                if ui.selectable_value(&mut state.selected_track_idx, i, t.title).changed() {
                                                    state.selected_lesson_idx = 0;
                                                    state.selected_exercise_idx = 0;
                                                }
                                            }
                                        });

                                    let track = &tracks[state.selected_track_idx];
                                    if track.lessons.is_empty() {
                                        return;
                                    }
                                    state.selected_lesson_idx = state.selected_lesson_idx.min(track.lessons.len() - 1);
                                    let lesson = &track.lessons[state.selected_lesson_idx];
                                    egui::ComboBox::from_label("Lesson")
                                        .selected_text(lesson.title)
                                        .show_ui(ui, |ui| {
                                            for (i, l) in track.lessons.iter().enumerate() {
                                                if ui.selectable_value(&mut state.selected_lesson_idx, i, l.title).changed() {
                                                    state.selected_exercise_idx = 0;
                                                }
                                            }
                                        });

                                    let lesson = &track.lessons[state.selected_lesson_idx];
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("Lesson: {}", lesson.id)).strong().color(pal.orange));

                                    let mut title = overrides
                                        .lessons
                                        .get(lesson.id)
                                        .and_then(|e| e.title.clone())
                                        .unwrap_or_else(|| lesson.title.to_string());
                                    ui.label("Title:");
                                    if ui.text_edit_singleline(&mut title).changed() {
                                        overrides
                                            .lessons
                                            .entry(lesson.id.to_string())
                                            .or_insert_with(LessonOverride::default)
                                            .title = Some(title);
                                    }
                                    let mut subtitle = overrides
                                        .lessons
                                        .get(lesson.id)
                                        .and_then(|e| e.subtitle.clone())
                                        .unwrap_or_else(|| lesson.subtitle.to_string());
                                    ui.label("Subtitle:");
                                    if ui.text_edit_singleline(&mut subtitle).changed() {
                                        overrides
                                            .lessons
                                            .entry(lesson.id.to_string())
                                            .or_insert_with(LessonOverride::default)
                                            .subtitle = Some(subtitle);
                                    }
                                    let mut concept = overrides
                                        .lessons
                                        .get(lesson.id)
                                        .and_then(|e| e.concept_note.clone())
                                        .unwrap_or_else(|| lesson.concept_note.to_string());
                                    ui.label("Concept Note:");
                                    if ui.add(egui::TextEdit::multiline(&mut concept).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                                        overrides
                                            .lessons
                                            .entry(lesson.id.to_string())
                                            .or_insert_with(LessonOverride::default)
                                            .concept_note = Some(concept);
                                    }

                                    if !lesson.exercises.is_empty() {
                                        ui.add_space(8.0);
                                        ui.separator();
                                        state.selected_exercise_idx = state.selected_exercise_idx.min(lesson.exercises.len() - 1);
                                        let ex = &lesson.exercises[state.selected_exercise_idx];
                                        egui::ComboBox::from_label("Exercise")
                                            .selected_text(ex.id)
                                            .show_ui(ui, |ui| {
                                                for (i, e) in lesson.exercises.iter().enumerate() {
                                                    ui.selectable_value(&mut state.selected_exercise_idx, i, e.id);
                                                }
                                            });
                                        let ex = &lesson.exercises[state.selected_exercise_idx];

                                        let mut prompt = overrides
                                            .exercises
                                            .get(ex.id)
                                            .and_then(|e| e.prompt.clone())
                                            .unwrap_or_else(|| ex.prompt.to_string());
                                        ui.label("Prompt:");
                                        if ui.add(egui::TextEdit::multiline(&mut prompt).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                                            overrides
                                                .exercises
                                                .entry(ex.id.to_string())
                                                .or_insert_with(ExerciseOverride::default)
                                                .prompt = Some(prompt);
                                        }
                                        let mut hint = overrides
                                            .exercises
                                            .get(ex.id)
                                            .and_then(|e| e.hint.clone())
                                            .unwrap_or_else(|| ex.hint.to_string());
                                        ui.label("Hint:");
                                        if ui.text_edit_singleline(&mut hint).changed() {
                                            overrides
                                                .exercises
                                                .entry(ex.id.to_string())
                                                .or_insert_with(ExerciseOverride::default)
                                                .hint = Some(hint);
                                        }
                                        let mut expl = overrides
                                            .exercises
                                            .get(ex.id)
                                            .and_then(|e| e.explanation.clone())
                                            .unwrap_or_else(|| ex.explanation.to_string());
                                        ui.label("Explanation:");
                                        if ui.add(egui::TextEdit::multiline(&mut expl).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                                            overrides
                                                .exercises
                                                .entry(ex.id.to_string())
                                                .or_insert_with(ExerciseOverride::default)
                                                .explanation = Some(expl);
                                        }
                                    }
                                }
                            }
                        }
                    }

                    ui.add_space(12.0);
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if chunky_button(
                            ui,
                            "SAVE JSON",
                            pal.orange,
                            pal.orange_dark,
                            Color32::WHITE,
                            Vec2::new(104.0, 32.0),
                            true,
                        )
                        .clicked()
                        {
                            let lp = default_layout_path();
                            let op = default_overrides_path();
                            let r1 = save_layout(&lp, layout);
                            let r2 = save_overrides(&op, overrides);
                            state.status = match (r1, r2) {
                                (Ok(()), Ok(())) => Some((
                                    format!("Saved:\n{}\n{}", lp.display(), op.display()),
                                    true,
                                )),
                                (Err(e), _) | (_, Err(e)) => Some((e, false)),
                            };
                        }
                        if ui.button("Reload").clicked() {
                            let lp = default_layout_path();
                            let op = default_overrides_path();
                            let mut notes = Vec::new();
                            let mut ok = true;
                            match try_load_layout(&lp) {
                                Ok(Some(cfg)) => {
                                    *layout = cfg;
                                    notes.push(format!("Loaded {}", lp.display()));
                                }
                                Ok(None) => {
                                    *layout = LayoutConfig::default();
                                    notes.push(format!("Missing {} (using defaults)", lp.display()));
                                }
                                Err(e) => {
                                    ok = false;
                                    notes.push(e);
                                }
                            }
                            match try_load_overrides(&op) {
                                Ok(Some(ov)) => {
                                    *overrides = ov;
                                    notes.push(format!("Loaded {}", op.display()));
                                }
                                Ok(None) => {
                                    *overrides = ContentOverrides::default();
                                    notes.push(format!("Missing {} (using defaults)", op.display()));
                                }
                                Err(e) => {
                                    ok = false;
                                    notes.push(e);
                                }
                            }
                            state.status = Some((notes.join("\n"), ok));
                            state.reload_gen = state.reload_gen.wrapping_add(1);
                        }
                        if ui.button("Reset All").clicked() {
                            *layout = LayoutConfig::default();
                            *overrides = ContentOverrides::default();
                            state.reload_gen = state.reload_gen.wrapping_add(1);
                            state.status = Some(("Reset to defaults (unsaved).".to_string(), true));
                        }
                    });
                    if let Some((msg, ok)) = &state.status {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(msg)
                                .size(11.5)
                                .color(if *ok { pal.green } else { pal.red }),
                        );
                    }
                });
        });
    editor_action
}
