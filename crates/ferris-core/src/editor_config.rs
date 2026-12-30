//! Editable layout, typography, spacing, and content override configurations.
//! Used by the optional `--features editor` in-app inspector and automatically
//! applied when `ferris_layout.json` / `ferris_content_overrides.json` exist.

use crate::model::{Pillar, Track};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Customizable layout, box geometry, typography, tracking, and accent colors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutConfig {
    pub content_max_width: f32,
    pub sandbox_max_width: f32,
    pub sandbox_list_width: f32,
    pub sandbox_editor_rows: usize,
    pub show_drag_handles: bool,
    pub outer_padding: f32,
    pub card_padding: f32,
    pub card_gap: f32,
    pub corner_radius: u8,
    pub border_width: f32,
    pub body_font_size: f32,
    pub code_font_size: f32,
    pub heading_scale: f32,
    /// Uniform letter spacing (tracking) in points, applied to code & option text.
    pub letter_spacing: f32,
    pub roadmap_columns: usize,
    pub accent_orange: [u8; 3],
    pub accent_blue: [u8; 3],
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            content_max_width: 880.0,
            sandbox_max_width: 1040.0,
            sandbox_list_width: 264.0,
            sandbox_editor_rows: 12,
            show_drag_handles: true,
            outer_padding: 18.0,
            card_padding: 14.0,
            card_gap: 10.0,
            corner_radius: 4,
            border_width: 1.0,
            body_font_size: 14.0,
            code_font_size: 13.5,
            heading_scale: 1.0,
            letter_spacing: 0.0,
            roadmap_columns: 2,
            accent_orange: [240, 108, 28],
            accent_blue: [52, 148, 235],
        }
    }
}

/// Editable overrides for any tier, track, guidebook, lesson, or exercise text box.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PillarOverride {
    pub badge_label: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackOverride {
    pub title: Option<String>,
    pub source_name: Option<String>,
    pub description: Option<String>,
    pub guidebook_summary: Option<String>,
    pub guidebook_tip: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LessonOverride {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub concept_note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExerciseOverride {
    pub prompt: Option<String>,
    pub hint: Option<String>,
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IntroSlideOverride {
    pub tag: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub bullets: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContentOverrides {
    pub pillars: BTreeMap<String, PillarOverride>,
    pub tracks: BTreeMap<String, TrackOverride>,
    pub lessons: BTreeMap<String, LessonOverride>,
    pub exercises: BTreeMap<String, ExerciseOverride>,
    pub intro_slides: BTreeMap<String, IntroSlideOverride>,
    pub intro_footer: Option<String>,
}

impl ContentOverrides {
    pub fn pillar_key(pillar: Pillar) -> &'static str {
        match pillar {
            Pillar::AbsoluteBasics => "tier-0.5",
            Pillar::GetStarted => "tier-1",
            Pillar::CoreDocs => "tier-2",
            Pillar::Domains => "tier-3",
            Pillar::MasterRust => "tier-4",
        }
    }

    pub fn pillar_badge<'a>(&'a self, pillar: Pillar) -> &'a str {
        self.pillars
            .get(Self::pillar_key(pillar))
            .and_then(|o| o.badge_label.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| pillar.badge_label())
    }

    pub fn pillar_title<'a>(&'a self, pillar: Pillar) -> &'a str {
        self.pillars
            .get(Self::pillar_key(pillar))
            .and_then(|o| o.title.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| pillar.title())
    }

    pub fn pillar_subtitle<'a>(&'a self, pillar: Pillar) -> &'a str {
        self.pillars
            .get(Self::pillar_key(pillar))
            .and_then(|o| o.subtitle.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| pillar.subtitle())
    }

    pub fn track_title<'a>(&'a self, track_id: &str, default: &'a str) -> &'a str {
        self.tracks
            .get(track_id)
            .and_then(|o| o.title.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn track_source_name<'a>(&'a self, track_id: &str, default: &'a str) -> &'a str {
        self.tracks
            .get(track_id)
            .and_then(|o| o.source_name.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn track_description<'a>(&'a self, track_id: &str, default: &'a str) -> &'a str {
        self.tracks
            .get(track_id)
            .and_then(|o| o.description.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn guidebook_summary<'a>(&'a self, track_id: &str, default: &'a str) -> &'a str {
        self.tracks
            .get(track_id)
            .and_then(|o| o.guidebook_summary.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn guidebook_tip<'a>(&'a self, track_id: &str, default: &'a str) -> &'a str {
        self.tracks
            .get(track_id)
            .and_then(|o| o.guidebook_tip.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }
    pub fn lesson_title<'a>(&'a self, lesson_id: &str, default: &'a str) -> &'a str {
        self.lessons
            .get(lesson_id)
            .and_then(|o| o.title.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn lesson_subtitle<'a>(&'a self, lesson_id: &str, default: &'a str) -> &'a str {
        self.lessons
            .get(lesson_id)
            .and_then(|o| o.subtitle.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn lesson_concept_note<'a>(&'a self, lesson_id: &str, default: &'a str) -> &'a str {
        self.lessons
            .get(lesson_id)
            .and_then(|o| o.concept_note.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn exercise_prompt<'a>(&'a self, ex_id: &str, default: &'a str) -> &'a str {
        self.exercises
            .get(ex_id)
            .and_then(|o| o.prompt.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn exercise_hint<'a>(&'a self, ex_id: &str, default: &'a str) -> &'a str {
        self.exercises
            .get(ex_id)
            .and_then(|o| o.hint.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn exercise_explanation<'a>(&'a self, ex_id: &str, default: &'a str) -> &'a str {
        self.exercises
            .get(ex_id)
            .and_then(|o| o.explanation.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn intro_slide_key(idx: usize) -> String {
        format!("slide-{}", idx + 1)
    }

    pub fn intro_tag<'a>(&'a self, idx: usize, default: &'a str) -> &'a str {
        let key = Self::intro_slide_key(idx);
        self.intro_slides
            .get(&key)
            .and_then(|o| o.tag.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn intro_title<'a>(&'a self, idx: usize, default: &'a str) -> &'a str {
        let key = Self::intro_slide_key(idx);
        self.intro_slides
            .get(&key)
            .and_then(|o| o.title.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn intro_body<'a>(&'a self, idx: usize, default: &'a str) -> &'a str {
        let key = Self::intro_slide_key(idx);
        self.intro_slides
            .get(&key)
            .and_then(|o| o.body.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    pub fn intro_bullets<'a>(&'a self, idx: usize) -> Option<&'a [String]> {
        let key = Self::intro_slide_key(idx);
        self.intro_slides
            .get(&key)
            .and_then(|o| o.bullets.as_deref())
    }

    pub fn intro_footer_text<'a>(&'a self, default: &'a str) -> &'a str {
        self.intro_footer
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
    }

    /// Ensures editable slots exist for a given lesson/exercise lookup.
    pub fn find_defaults<'a>(tracks: &'a [Track], lesson_id: &str) -> Option<(&'a str, &'a str, &'a str)> {
        for t in tracks {
            for l in &t.lessons {
                if l.id == lesson_id {
                    return Some((l.title, l.subtitle, l.concept_note));
                }
            }
        }
        None
    }
}

impl LayoutConfig {
    /// Clamps every numeric field to safe finite bounds matching the editor sliders.
    pub fn sanitize(mut self) -> Self {
        let def = Self::default();
        let clamp_f = |v: f32, lo: f32, hi: f32, fallback: f32| {
            if v.is_finite() { v.clamp(lo, hi) } else { fallback }
        };
        self.content_max_width = clamp_f(self.content_max_width, 520.0, 1400.0, def.content_max_width);
        self.sandbox_max_width = clamp_f(self.sandbox_max_width, 640.0, 1500.0, def.sandbox_max_width);
        self.sandbox_list_width = clamp_f(self.sandbox_list_width, 180.0, 520.0, def.sandbox_list_width);
        self.sandbox_editor_rows = self.sandbox_editor_rows.clamp(6, 36);
        self.outer_padding = clamp_f(self.outer_padding, 6.0, 40.0, def.outer_padding);
        self.card_padding = clamp_f(self.card_padding, 4.0, 32.0, def.card_padding);
        self.card_gap = clamp_f(self.card_gap, 2.0, 24.0, def.card_gap);
        self.corner_radius = self.corner_radius.min(20);
        self.border_width = clamp_f(self.border_width, 0.5, 3.0, def.border_width);
        self.body_font_size = clamp_f(self.body_font_size, 11.0, 22.0, def.body_font_size);
        self.code_font_size = clamp_f(self.code_font_size, 10.0, 22.0, def.code_font_size);
        self.heading_scale = clamp_f(self.heading_scale, 0.75, 1.5, def.heading_scale);
        self.letter_spacing = clamp_f(self.letter_spacing, -1.0, 6.0, def.letter_spacing);
        self.roadmap_columns = self.roadmap_columns.clamp(1, 3);
        self
    }
}

fn config_base_dir() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            return dir.to_path_buf();
        }
    }
    PathBuf::from(".")
}

pub fn default_layout_path() -> PathBuf {
    config_base_dir().join("ferris_layout.json")
}

pub fn default_overrides_path() -> PathBuf {
    config_base_dir().join("ferris_content_overrides.json")
}

fn write_json_atomic(path: &Path, json: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory {}: {e}", parent.display()))?;
    }
    let mut tmp_os = std::ffi::OsString::from(path.as_os_str());
    tmp_os.push(".tmp");
    let tmp = PathBuf::from(tmp_os);
    std::fs::write(&tmp, json).map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(path);
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Failed to finalize {}: {e}", path.display())
        })?;
    }
    Ok(())
}

pub fn try_load_layout(path: &Path) -> Result<Option<LayoutConfig>, String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Failed to read {}: {e}", path.display())),
    };
    serde_json::from_str::<LayoutConfig>(&raw)
        .map(|cfg| Some(cfg.sanitize()))
        .map_err(|e| format!("Invalid {}: {e}", path.display()))
}

pub fn load_layout(path: &Path) -> LayoutConfig {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return LayoutConfig::default();
    };
    serde_json::from_str::<LayoutConfig>(&raw)
        .map(LayoutConfig::sanitize)
        .unwrap_or_default()
}

pub fn save_layout(path: &Path, cfg: &LayoutConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&cfg.clone().sanitize())
        .map_err(|e| format!("Failed to serialize layout: {e}"))?;
    write_json_atomic(path, &json)
}

pub fn try_load_overrides(path: &Path) -> Result<Option<ContentOverrides>, String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Failed to read {}: {e}", path.display())),
    };
    serde_json::from_str(&raw)
        .map(Some)
        .map_err(|e| format!("Invalid {}: {e}", path.display()))
}

pub fn load_overrides(path: &Path) -> ContentOverrides {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return ContentOverrides::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_overrides(path: &Path, ov: &ContentOverrides) -> Result<(), String> {
    let json = serde_json::to_string_pretty(ov)
        .map_err(|e| format!("Failed to serialize content overrides: {e}"))?;
    write_json_atomic(path, &json)
}
