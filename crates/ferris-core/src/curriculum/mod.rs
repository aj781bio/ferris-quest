//! Complete interactive curriculum covering every resource on https://rust-lang.org/learn/.

pub mod absolute_basics;
pub mod core_docs;
pub mod domains;
pub mod expansions;
pub mod get_started;
pub mod master_rust;
pub mod procedural;
pub mod sandbox;

use crate::model::{Exercise, Lesson, SandboxChallenge, Track};

/// Returns the entire ordered FerrisQuest curriculum across all five pillars.
pub fn build_curriculum() -> Vec<Track> {
    let mut tracks = Vec::with_capacity(20);
    tracks.extend(absolute_basics::tracks());
    tracks.extend(get_started::tracks());
    tracks.extend(core_docs::tracks());
    tracks.extend(domains::tracks());
    tracks.extend(master_rust::tracks());
    expansions::apply(&mut tracks);
    tracks
}

/// Returns all live runnable Rust coding challenges for the Sandbox.
pub fn sandbox_challenges() -> Vec<SandboxChallenge> {
    sandbox::challenges()
}

/// Looks up a lesson and its parent track by lesson ID.
pub fn find_lesson<'a>(tracks: &'a [Track], lesson_id: &str) -> Option<(&'a Track, &'a Lesson)> {
    for track in tracks {
        for lesson in &track.lessons {
            if lesson.id == lesson_id {
                return Some((track, lesson));
            }
        }
    }
    None
}

/// Looks up an exercise by ID across the entire curriculum.
pub fn find_exercise<'a>(tracks: &'a [Track], exercise_id: &str) -> Option<&'a Exercise> {
    for track in tracks {
        for lesson in &track.lessons {
            for ex in &lesson.exercises {
                if ex.id == exercise_id {
                    return Some(ex);
                }
            }
        }
    }
    None
}

/// Returns total lesson count across the curriculum.
pub fn total_lessons(tracks: &[Track]) -> usize {
    tracks.iter().map(|t| t.lessons.len()).sum()
}

/// Returns total exercise count across the curriculum.
pub fn total_exercises(tracks: &[Track]) -> usize {
    tracks
        .iter()
        .flat_map(|t| &t.lessons)
        .map(|l| l.exercises.len())
        .sum()
}
