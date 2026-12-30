use crate::model::{Achievement, Pillar, Track, UserProfile};

pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement {
        id: "first-lesson",
        title: "Hello, Ferris!",
        icon: "🦀",
        description: "Complete your very first lesson.",
        gem_bonus: 15,
    },
    Achievement {
        id: "perfect-lesson",
        title: "Zero Warnings",
        icon: "✨",
        description: "Finish a lesson with 100% accuracy.",
        gem_bonus: 20,
    },
    Achievement {
        id: "five-lessons",
        title: "Borrow Checker Pal",
        icon: "🤝",
        description: "Complete 5 unique lessons.",
        gem_bonus: 25,
    },
    Achievement {
        id: "fifteen-lessons",
        title: "Cargo Captain",
        icon: "📦",
        description: "Complete 15 unique lessons.",
        gem_bonus: 40,
    },
    Achievement {
        id: "streak-3",
        title: "Heating Up",
        icon: "🔥",
        description: "Reach a 3-day learning streak.",
        gem_bonus: 25,
    },
    Achievement {
        id: "streak-7",
        title: "Unstoppable Rustacean",
        icon: "🌋",
        description: "Reach a 7-day learning streak.",
        gem_bonus: 50,
    },
    Achievement {
        id: "xp-500",
        title: "XP Sprinter",
        icon: "⚡",
        description: "Earn 500 total XP.",
        gem_bonus: 30,
    },
    Achievement {
        id: "xp-1500",
        title: "Lifetime Legend",
        icon: "👑",
        description: "Earn 1,500 total XP.",
        gem_bonus: 60,
    },
    Achievement {
        id: "pillar-basics",
        title: "Python Bridge",
        icon: "🧭",
        description: "Complete every lesson in Start From 0.5 (Python -> Rust).",
        gem_bonus: 45,
    },
    Achievement {
        id: "pillar-start",
        title: "Bookworm",
        icon: "📘",
        description: "Complete every lesson in Get Started with Rust.",
        gem_bonus: 60,
    },
    Achievement {
        id: "pillar-docs",
        title: "Docs Master",
        icon: "📚",
        description: "Complete every lesson in Core Documentation.",
        gem_bonus: 60,
    },
    Achievement {
        id: "pillar-domains",
        title: "Full-Stack Silicon",
        icon: "🔌",
        description: "Complete both the CLI Book and Embedded Book tracks.",
        gem_bonus: 50,
    },
    Achievement {
        id: "pillar-master",
        title: "'nomicon Sorcerer",
        icon: "🔮",
        description: "Complete every lesson in Master Rust.",
        gem_bonus: 80,
    },
    Achievement {
        id: "sandbox-first",
        title: "Shipped Code",
        icon: "🚀",
        description: "Compile and pass your first live Sandbox challenge.",
        gem_bonus: 25,
    },
    Achievement {
        id: "sandbox-all",
        title: "Compiler Whisperer",
        icon: "🏅",
        description: "Solve every live Sandbox puzzle.",
        gem_bonus: 150,
    },
];

fn pillar_complete(profile: &UserProfile, tracks: &[Track], pillar: Pillar) -> bool {
    let mut any = false;
    for track in tracks.iter().filter(|t| t.pillar == pillar) {
        for lesson in &track.lessons {
            any = true;
            if !profile.completed_lessons.contains_key(lesson.id) {
                return false;
            }
        }
    }
    any
}

/// Evaluates all achievements, awards newly unlocked ones (+ gem bonuses), and returns their titles.
pub fn evaluate_achievements(
    profile: &mut UserProfile,
    tracks: &[Track],
    total_sandbox: usize,
) -> Vec<&'static str> {
    let completed = profile.completed_lessons.len();
    let mut unlocked = Vec::new();

    for ach in ACHIEVEMENTS {
        if profile.achievements.contains(ach.id) {
            continue;
        }
        let earned = match ach.id {
            "first-lesson" => completed >= 1,
            "perfect-lesson" => profile.perfect_lessons >= 1,
            "five-lessons" => completed >= 5,
            "fifteen-lessons" => completed >= 15,
            "streak-3" => profile.streak_days >= 3,
            "streak-7" => profile.streak_days >= 7,
            "xp-500" => profile.xp >= 500,
            "xp-1500" => profile.xp >= 1500,
            "pillar-basics" => pillar_complete(profile, tracks, Pillar::AbsoluteBasics),
            "pillar-start" => pillar_complete(profile, tracks, Pillar::GetStarted),
            "pillar-docs" => pillar_complete(profile, tracks, Pillar::CoreDocs),
            "pillar-domains" => pillar_complete(profile, tracks, Pillar::Domains),
            "pillar-master" => pillar_complete(profile, tracks, Pillar::MasterRust),
            "sandbox-first" => !profile.sandbox_solved.is_empty(),
            "sandbox-all" => total_sandbox > 0 && profile.sandbox_solved.len() >= total_sandbox,
            _ => false,
        };

        if earned {
            profile.achievements.insert(ach.id.to_string());
            profile.gems = profile.gems.saturating_add(ach.gem_bonus);
            unlocked.push(ach.title);
        }
    }

    unlocked
}
