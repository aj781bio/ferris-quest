//! Domain models for FerrisQuest.
//!
//! All types in `ferris-core` are UI-agnostic and serializable so they can
//! power the desktop `eframe` executable today, a WASM GitHub Pages build, or
//! native Android/iOS frontends (via UniFFI, Slint, or egui mobile) tomorrow.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The five curriculum pillars: an accessible Absolute Basics tier followed by
/// all four pillars from https://rust-lang.org/learn/.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pillar {
    /// Zero-experience friendly introduction to programming concepts & Rust
    AbsoluteBasics,
    /// "Get started with Rust" — The Book, Rust by Example, Rustlings
    GetStarted,
    /// "Read the core documentation" — std, Edition Guide, Cargo, rustdoc, rustc, Error Index
    CoreDocs,
    /// "Build your skills in an application domain" — CLI Book, Embedded Book
    Domains,
    /// "Master Rust" — The Reference, The Rustonomicon, The Unstable Book
    MasterRust,
}

impl Pillar {
    pub const ALL: [Pillar; 5] = [
        Pillar::AbsoluteBasics,
        Pillar::GetStarted,
        Pillar::CoreDocs,
        Pillar::Domains,
        Pillar::MasterRust,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Pillar::AbsoluteBasics => "Start From 0.5 (Python -> Rust)",
            Pillar::GetStarted => "Get Started with Rust",
            Pillar::CoreDocs => "Core Documentation",
            Pillar::Domains => "Application Domains",
            Pillar::MasterRust => "Master Rust",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Pillar::AbsoluteBasics => "Know GCSE / A-Level Python? Bridge straight into Rust's mindset",
            Pillar::GetStarted => "The Book, Rust by Example, and Rustlings",
            Pillar::CoreDocs => "std, Editions, Cargo, rustdoc, rustc & Error Index",
            Pillar::Domains => "Command Line apps & Embedded microcontrollers",
            Pillar::MasterRust => "The Reference, The Rustonomicon & The Unstable Book",
        }
    }

    /// Cohesive orange & blue engineering accent palette.
    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            Pillar::AbsoluteBasics => [56, 168, 224], // bright sky-steel blue
            Pillar::GetStarted => [240, 108, 28],     // signature Rust orange
            Pillar::CoreDocs => [43, 127, 217],       // cobalt blue
            Pillar::Domains => [226, 140, 26],        // warm amber-orange
            Pillar::MasterRust => [28, 92, 168],      // deep sapphire blue
        }
    }

    pub fn dark_rgb(self) -> [u8; 3] {
        match self {
            Pillar::AbsoluteBasics => [30, 118, 168],
            Pillar::GetStarted => [186, 74, 10],
            Pillar::CoreDocs => [26, 88, 158],
            Pillar::Domains => [170, 96, 8],
            Pillar::MasterRust => [18, 60, 116],
        }
    }

    pub fn badge_label(self) -> &'static str {
        match self {
            Pillar::AbsoluteBasics => "TIER 0.5",
            Pillar::GetStarted => "TIER 1",
            Pillar::CoreDocs => "TIER 2",
            Pillar::Domains => "TIER 3",
            Pillar::MasterRust => "TIER 4",
        }
    }
}

/// A thematic learning track mapping directly to a resource on rust-lang.org/learn.
#[derive(Debug, Clone)]
pub struct Track {
    pub id: &'static str,
    pub pillar: Pillar,
    pub title: &'static str,
    pub short_title: &'static str,
    pub icon: &'static str,
    pub source_name: &'static str,
    pub source_url: &'static str,
    pub description: &'static str,
    pub guidebook: Guidebook,
    pub lessons: Vec<Lesson>,
}

/// Concise cheat-sheet / reference guide attached to every track.
#[derive(Debug, Clone)]
pub struct Guidebook {
    pub summary: &'static str,
    pub key_points: &'static [&'static str],
    pub example_code: &'static str,
    pub rustup_tip: &'static str,
}

/// A single playable level/lesson on the Duolingo-style skill path.
#[derive(Debug, Clone)]
pub struct Lesson {
    pub id: &'static str,
    pub track_id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub concept_note: &'static str,
    pub concept_code: Option<&'static str>,
    pub xp_reward: u32,
    pub gem_reward: u32,
    pub exercises: Vec<Exercise>,
}

/// Interactive exercise kinds covering Duolingo mechanics + Rust specifics.
#[derive(Debug, Clone)]
pub struct Exercise {
    pub id: &'static str,
    pub prompt: &'static str,
    pub kind: ExerciseKind,
    pub explanation: &'static str,
    pub hint: &'static str,
}

#[derive(Debug, Clone)]
pub enum ExerciseKind {
    /// Classic multiple choice with optional code snippet context.
    MultipleChoice {
        code: Option<&'static str>,
        options: &'static [&'static str],
        correct_index: usize,
    },
    /// Fill in the blank inside a code template (`___` marks the blank).
    /// Typing-first input with optional collapsible hint chips.
    FillBlank {
        template: &'static str,
        answers: &'static [&'static str],
        bank: &'static [&'static str],
    },
    /// Pure typing challenge: write a short Rust line, expression, or command from scratch.
    CodeType {
        context_code: Option<&'static str>,
        placeholder: &'static str,
        accepted: &'static [&'static str],
    },
    /// Arrange scrambled tokens/lines in order.
    TokenOrder {
        instruction: &'static str,
        tokens: &'static [&'static str],
        correct_order: &'static [usize],
        join_with: &'static str,
    },
    /// Click the exact line number (0-indexed) containing the bug or requested construct.
    SpotTheLine {
        lines: &'static [&'static str],
        correct_line: usize,
        compiler_note: &'static str,
    },
    /// Authentic rustc diagnostic message — pick the right diagnosis or fix.
    ErrorDiagnosis {
        error_code: &'static str,
        diagnostic: &'static str,
        options: &'static [&'static str],
        correct_index: usize,
    },
    /// Rapid-fire true/false conceptual check.
    TrueFalse {
        statement_code: Option<&'static str>,
        answer: bool,
    },
}

/// Category filter for browsing & searching Sandbox coding puzzles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SandboxCategory {
    Basics,
    Syntax,
    Ownership,
    Types,
    Iterators,
    Errors,
    Traits,
    Concurrency,
    Cli,
    Master,
}

impl SandboxCategory {
    pub const ALL: [SandboxCategory; 10] = [
        SandboxCategory::Basics,
        SandboxCategory::Syntax,
        SandboxCategory::Ownership,
        SandboxCategory::Types,
        SandboxCategory::Iterators,
        SandboxCategory::Errors,
        SandboxCategory::Traits,
        SandboxCategory::Concurrency,
        SandboxCategory::Cli,
        SandboxCategory::Master,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SandboxCategory::Basics => "Basics",
            SandboxCategory::Syntax => "Syntax & Flow",
            SandboxCategory::Ownership => "Ownership",
            SandboxCategory::Types => "Structs & Enums",
            SandboxCategory::Iterators => "Collections & Iterators",
            SandboxCategory::Errors => "Errors & Parsing",
            SandboxCategory::Traits => "Traits & Generics",
            SandboxCategory::Concurrency => "Concurrency",
            SandboxCategory::Cli => "CLI & Formatting",
            SandboxCategory::Master => "Master / Unsafe",
        }
    }
}

/// A real Rust coding challenge playable in the interactive Sandbox tab.
#[derive(Debug, Clone)]
pub struct SandboxChallenge {
    pub id: &'static str,
    pub title: &'static str,
    pub category: SandboxCategory,
    pub difficulty: &'static str,
    pub pillar: Pillar,
    pub source_name: &'static str,
    pub description: &'static str,
    pub starter_code: &'static str,
    pub solution_code: &'static str,
    pub expected_output_contains: &'static str,
    pub xp_reward: u32,
}

/// Shop items purchasable with earned Gems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopItemKind {
    HeartRefill,
    StreakFreeze,
    DoubleXpPotion,
}

#[derive(Debug, Clone)]
pub struct ShopItem {
    pub kind: ShopItemKind,
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub cost: u32,
}

pub const SHOP_ITEMS: &[ShopItem] = &[
    ShopItem {
        kind: ShopItemKind::HeartRefill,
        name: "Full Heart Refill",
        icon: "♥",
        description: "Restore all 5 hearts immediately so you can keep learning without waiting.",
        cost: 35,
    },
    ShopItem {
        kind: ShopItemKind::StreakFreeze,
        name: "Streak Freeze",
        icon: "❄",
        description: "Protects your daily streak for one missed day automatically.",
        cost: 50,
    },
    ShopItem {
        kind: ShopItemKind::DoubleXpPotion,
        name: "2x XP Boost",
        icon: "⚡",
        description: "Doubles all XP earned for your next 2 completed lessons.",
        cost: 40,
    },
];

/// Unlockable Duolingo-style achievement badge.
#[derive(Debug, Clone)]
pub struct Achievement {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub gem_bonus: u32,
}

/// Progress saved for a single completed lesson.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LessonProgress {
    pub completions: u32,
    pub best_accuracy_pct: u8,
    pub crowns: u8, // 0..=3 (1 = complete, 2 = >=80%, 3 = 100% perfect!)
}

/// Persistent user save data stored as JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub version: u32,
    pub display_name: String,
    pub xp: u32,
    pub gems: u32,
    pub hearts: u32,
    pub max_hearts: u32,
    pub last_heart_regen_epoch: u64,
    pub streak_days: u32,
    pub longest_streak: u32,
    pub last_active_day: u64, // days since Unix epoch
    pub streak_freezes: u32,
    pub double_xp_lessons_remaining: u32,
    pub daily_xp: u32,
    pub daily_goal_xp: u32,
    pub total_exercises_answered: u32,
    pub total_correct_answers: u32,
    pub perfect_lessons: u32,
    pub sandbox_solved: BTreeSet<String>,
    pub procedural_solved: u32,
    pub completed_lessons: BTreeMap<String, LessonProgress>,
    pub missed_exercise_ids: BTreeSet<String>,
    pub achievements: BTreeSet<String>,
    pub dark_mode: bool,
    pub unlock_all_tracks: bool,
    pub seen_intro: bool,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            version: 1,
            display_name: "Ferris Apprentice".to_string(),
            xp: 0,
            gems: 60,
            hearts: 5,
            max_hearts: 5,
            last_heart_regen_epoch: 0,
            streak_days: 0,
            longest_streak: 0,
            last_active_day: 0,
            streak_freezes: 0,
            double_xp_lessons_remaining: 0,
            daily_xp: 0,
            daily_goal_xp: 50,
            total_exercises_answered: 0,
            total_correct_answers: 0,
            perfect_lessons: 0,
            sandbox_solved: BTreeSet::new(),
            procedural_solved: 0,
            completed_lessons: BTreeMap::new(),
            missed_exercise_ids: BTreeSet::new(),
            achievements: BTreeSet::new(),
            dark_mode: true,
            unlock_all_tracks: true,
            seen_intro: false,
        }
    }
}

/// Rank milestone derived from user level.
#[derive(Debug, Clone, Copy)]
pub struct RankInfo {
    pub level: u32,
    pub title: &'static str,
    pub xp_into_level: u32,
    pub xp_for_next_level: u32,
}

/// Result returned after checking a single exercise answer.
#[derive(Debug, Clone)]
pub struct AnswerFeedback {
    pub is_correct: bool,
    pub expected_summary: String,
    pub explanation: String,
    pub xp_gained: u32,
    pub combo_after: u32,
    pub lost_heart: bool,
}

/// Summary shown on the celebratory Lesson Complete screen.
#[derive(Debug, Clone)]
pub struct LessonSummary {
    pub lesson_title: String,
    pub is_practice: bool,
    pub base_xp: u32,
    pub combo_bonus_xp: u32,
    pub perfect_bonus_xp: u32,
    pub boost_bonus_xp: u32,
    pub total_xp: u32,
    pub gems_earned: u32,
    pub accuracy_pct: u8,
    pub crowns_earned: u8,
    pub leveled_up_to: Option<u32>,
    pub new_achievements: Vec<&'static str>,
}

/// User submission for any `ExerciseKind`.
#[derive(Debug, Clone)]
pub enum UserAnswer {
    Choice(usize),
    Text(String),
    Order(Vec<usize>),
    Line(usize),
    Bool(bool),
}
