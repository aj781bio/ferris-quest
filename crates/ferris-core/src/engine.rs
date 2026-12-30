use crate::achievements::evaluate_achievements;
use crate::model::{
    AnswerFeedback, Exercise, ExerciseKind, Lesson, LessonProgress, LessonSummary, RankInfo,
    SHOP_ITEMS, ShopItemKind, Track, UserAnswer, UserProfile,
};
use std::time::{SystemTime, UNIX_EPOCH};

/// Hearts regenerate every 20 minutes (1200 seconds) when below max.
pub const HEART_REGEN_SECS: u64 = 1200;

/// Returns current Unix timestamp in seconds.
pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Returns current day index since Unix epoch.
pub fn current_day(epoch_secs: u64) -> u64 {
    epoch_secs / 86_400
}

/// Computes level, rank title, and XP bar progress.
pub fn rank_info(xp: u32) -> RankInfo {
    let mut level: u32 = 1;
    let mut remaining = xp;
    let mut needed: u32 = 100;
    while remaining >= needed {
        remaining -= needed;
        level = level.saturating_add(1);
        needed = 100u32.saturating_add(level.saturating_sub(1).saturating_mul(35));
    }

    let title = match level {
        1 => "Crab Hatchling",
        2 => "Syntax Scout",
        3 => "Cargo Cadet",
        4..=5 => "Borrow Checker Apprentice",
        6..=7 => "Trait Tactician",
        8..=9 => "Lifetime Whisperer",
        10..=12 => "Concurrency Captain",
        13..=16 => "Unsafe Alchemist",
        _ => "Rustacean Grandmaster",
    };

    RankInfo {
        level,
        title,
        xp_into_level: remaining,
        xp_for_next_level: needed,
    }
}

/// Regenerates hearts based on elapsed wall time. Handles clock rollback safely.
pub fn regen_hearts(profile: &mut UserProfile, now_secs: u64) -> bool {
    if profile.hearts >= profile.max_hearts {
        profile.last_heart_regen_epoch = now_secs;
        return false;
    }
    if profile.last_heart_regen_epoch == 0 || now_secs < profile.last_heart_regen_epoch {
        profile.last_heart_regen_epoch = now_secs;
        return false;
    }
    let elapsed = now_secs.saturating_sub(profile.last_heart_regen_epoch);
    let gained_u64 = elapsed / HEART_REGEN_SECS;
    if gained_u64 == 0 {
        return false;
    }
    let missing = (profile.max_hearts - profile.hearts) as u64;
    let gained = gained_u64.min(missing) as u32;
    profile.hearts = profile.hearts.saturating_add(gained).min(profile.max_hearts);
    if profile.hearts >= profile.max_hearts {
        profile.last_heart_regen_epoch = now_secs;
    } else {
        profile.last_heart_regen_epoch = profile
            .last_heart_regen_epoch
            .saturating_add(gained as u64 * HEART_REGEN_SECS);
    }
    true
}

/// Seconds until the next heart regenerates, or `None` if hearts are full.
pub fn secs_until_next_heart(profile: &UserProfile, now_secs: u64) -> Option<u64> {
    if profile.hearts >= profile.max_hearts {
        return None;
    }
    if profile.last_heart_regen_epoch == 0 || now_secs < profile.last_heart_regen_epoch {
        return Some(HEART_REGEN_SECS);
    }
    let elapsed = now_secs.saturating_sub(profile.last_heart_regen_epoch);
    Some(HEART_REGEN_SECS.saturating_sub(elapsed % HEART_REGEN_SECS))
}

/// Updates streak counters and resets daily XP on a new day.
pub fn refresh_daily_state(profile: &mut UserProfile, now_secs: u64) {
    let today = current_day(now_secs);
    if profile.last_active_day == 0 {
        profile.daily_xp = 0;
        return;
    }
    if profile.last_active_day > today {
        return;
    }
    let gap = today - profile.last_active_day;
    if gap >= 1 {
        profile.daily_xp = 0;
    }
    if gap == 2 && profile.streak_days > 0 && profile.streak_freezes > 0 {
        // Streak Freeze automatically saves a single missed day on an active streak!
        profile.streak_freezes -= 1;
        profile.last_active_day = today.saturating_sub(1);
    } else if gap >= 2 {
        profile.streak_days = 0;
    }
}

/// Records qualifying learning activity toward today's streak.
pub fn mark_active_today(profile: &mut UserProfile, now_secs: u64) {
    let today = current_day(now_secs);
    // Ignore clock rollbacks where last_active_day is already today or in the future.
    if profile.last_active_day >= today {
        return;
    }
    if profile.last_active_day == 0 {
        profile.streak_days = 1;
    } else {
        let gap = today - profile.last_active_day;
        if gap == 1 {
            profile.streak_days = profile.streak_days.saturating_add(1);
        } else if gap == 2 && profile.streak_days > 0 && profile.streak_freezes > 0 {
            profile.streak_freezes -= 1;
            profile.streak_days = profile.streak_days.saturating_add(1);
        } else {
            profile.streak_days = 1;
        }
    }
    profile.longest_streak = profile.longest_streak.max(profile.streak_days);
    profile.last_active_day = today;
}

/// Every lesson is always open so learners can explore freely across all tiers.
pub fn is_lesson_unlocked(_tracks: &[Track], _profile: &UserProfile, _lesson_id: &str) -> bool {
    true
}

/// Checks a user's answer against an exercise safely without panicking on bad indices.
pub fn check_answer(exercise: &Exercise, answer: &UserAnswer) -> (bool, String) {
    match (&exercise.kind, answer) {
        (
            ExerciseKind::MultipleChoice {
                options,
                correct_index,
                ..
            },
            UserAnswer::Choice(idx),
        )
        | (
            ExerciseKind::ErrorDiagnosis {
                options,
                correct_index,
                ..
            },
            UserAnswer::Choice(idx),
        ) => {
            let expected = options
                .get(*correct_index)
                .copied()
                .unwrap_or("<missing option>")
                .to_string();
            let ok = *idx == *correct_index && *correct_index < options.len();
            (ok, expected)
        }
        (ExerciseKind::FillBlank { answers, .. }, UserAnswer::Text(text)) => {
            let norm_user = normalize_code_token(text);
            let ok = !norm_user.is_empty()
                && answers
                    .iter()
                    .any(|expected| normalize_code_token(expected) == norm_user);
            let expected = answers.first().copied().unwrap_or("").to_string();
            (ok, expected)
        }
        (ExerciseKind::CodeType { accepted, .. }, UserAnswer::Text(text)) => {
            let norm_user = normalize_typed_code(text);
            let ok = !norm_user.is_empty()
                && accepted
                    .iter()
                    .any(|expected| normalize_typed_code(expected) == norm_user);
            let expected = accepted.first().copied().unwrap_or("").to_string();
            (ok, expected)
        }
        (
            ExerciseKind::TokenOrder {
                tokens,
                correct_order,
                join_with,
                ..
            },
            UserAnswer::Order(order),
        ) => {
            let ok = order.as_slice() == *correct_order;
            let expected = correct_order
                .iter()
                .filter_map(|&i| tokens.get(i).copied())
                .collect::<Vec<_>>()
                .join(join_with);
            (ok, expected)
        }
        (
            ExerciseKind::SpotTheLine {
                lines,
                correct_line,
                compiler_note,
            },
            UserAnswer::Line(line),
        ) => {
            let ok = *line == *correct_line && *correct_line < lines.len();
            let expected = match lines.get(*correct_line) {
                Some(txt) => format!(
                    "Line {}: {} ({})",
                    correct_line + 1,
                    txt.trim(),
                    compiler_note
                ),
                None => format!("Line {} ({})", correct_line + 1, compiler_note),
            };
            (ok, expected)
        }
        (ExerciseKind::TrueFalse { answer: truth, .. }, UserAnswer::Bool(user_bool)) => {
            let ok = *user_bool == *truth;
            (ok, if *truth { "True" } else { "False" }.to_string())
        }
        _ => (false, "Invalid answer format".to_string()),
    }
}

/// Collapses runs of whitespace without allocating an intermediate `Vec`.
fn normalize_code_token(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for word in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// Normalizes typed Rust snippets:
/// - trims outer whitespace and strips at most one trailing `;` (never when empty or all `;`)
/// - collapses runs of whitespace outside string literals (preserving spaces inside quotes)
/// - ignores harmless spaces around punctuation without merging split multi-char operators
///   like `= =`, `- >`, `= >`, `: :`
fn normalize_typed_code(s: &str) -> String {
    let mut t = s.trim();
    if let Some(stripped) = t.strip_suffix(';') {
        let stripped_trim = stripped.trim_end();
        if !stripped_trim.is_empty() && !stripped_trim.chars().all(|c| c == ';') {
            t = stripped_trim;
        }
    }
    let is_tight_punct = |c: char| {
        matches!(
            c,
            '=' | ':' | ',' | '(' | ')' | '{' | '}' | '[' | ']' | '<' | '>' | '+' | '-' | '*' | '%'
        )
    };
    let is_op_pair = |a: char, b: char| {
        matches!(
            (a, b),
            ('=', '=')
                | ('=', '>')
                | ('-', '>')
                | (':', ':')
                | ('<', '=')
                | ('>', '=')
                | ('<', '<')
                | ('>', '>')
                | ('+', '=')
                | ('-', '=')
                | ('*', '=')
                | ('%', '=')
        )
    };
    let mut out = String::with_capacity(t.len());
    let mut pending_space = false;
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut prev_char: Option<char> = None;

    let chars: Vec<char> = t.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        let in_quotes = in_double || in_single;
        if in_quotes {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if in_double && ch == '"' {
                in_double = false;
            } else if in_single && ch == '\'' {
                in_single = false;
            }
            prev_char = Some(ch);
            i += 1;
            continue;
        }

        if ch.is_whitespace() {
            pending_space = !out.is_empty();
            i += 1;
            continue;
        }
        if pending_space {
            let keep_space = match prev_char {
                Some(p) if is_op_pair(p, ch) => true,
                Some(p) => !is_tight_punct(p) && !is_tight_punct(ch),
                None => false,
            };
            if keep_space {
                out.push(' ');
            }
            pending_space = false;
        }
        if ch == '"' {
            in_double = true;
            escaped = false;
        } else if ch == '\'' {
            // Detect single-quoted char literals (`'a'`, `'"'`, `'\''`) vs lifetimes (`'a`, `'static`).
            let is_char_lit = (i + 2 < chars.len() && chars[i + 1] != '\\' && chars[i + 2] == '\'')
                || (i + 3 < chars.len() && chars[i + 1] == '\\' && chars[i + 3] == '\'');
            if is_char_lit {
                in_single = true;
                escaped = false;
            }
        }
        out.push(ch);
        prev_char = Some(ch);
        i += 1;
    }
    out
}

/// Attempts to purchase a shop item using Gems. Returns a friendly status message.
pub fn buy_shop_item(profile: &mut UserProfile, kind: ShopItemKind) -> Result<String, String> {
    let item = SHOP_ITEMS
        .iter()
        .find(|i| i.kind == kind)
        .ok_or_else(|| "Item not found".to_string())?;
    if profile.gems < item.cost {
        return Err(format!(
            "Need {} more Gems to buy {}.",
            item.cost - profile.gems,
            item.name
        ));
    }
    match kind {
        ShopItemKind::HeartRefill => {
            if profile.hearts >= profile.max_hearts {
                return Err("Your hearts are already full!".to_string());
            }
            profile.gems -= item.cost;
            profile.hearts = profile.max_hearts;
            Ok(format!(
                "Hearts refilled to {}/{}! Happy coding!",
                profile.max_hearts, profile.max_hearts
            ))
        }
        ShopItemKind::StreakFreeze => {
            if profile.streak_freezes >= 3 {
                return Err("You already hold the maximum of 3 Streak Freezes.".to_string());
            }
            profile.gems -= item.cost;
            profile.streak_freezes = profile.streak_freezes.saturating_add(1);
            Ok("Streak Freeze equipped! Your streak is protected.".to_string())
        }
        ShopItemKind::DoubleXpPotion => {
            if profile.double_xp_lessons_remaining >= 100 {
                return Err("You already hold the maximum 2x XP boost stack!".to_string());
            }
            profile.gems -= item.cost;
            profile.double_xp_lessons_remaining =
                profile.double_xp_lessons_remaining.saturating_add(2).min(100);
            Ok("2x XP Boost activated for your next 2 lessons!".to_string())
        }
    }
}

/// Active interactive lesson or practice session.
#[derive(Debug, Clone)]
pub struct LessonSession {
    pub lesson_id: String,
    pub lesson_title: String,
    pub is_practice: bool,
    pub base_xp_reward: u32,
    pub gem_reward: u32,
    pub concept_note: Option<String>,
    pub concept_code: Option<String>,
    pub show_concept_intro: bool,
    pub exercises: Vec<Exercise>,
    pub current_index: usize,
    pub first_try_correct: usize,
    pub attempted_count: usize,
    pub combo: u32,
    pub max_combo: u32,
    pub last_feedback: Option<AnswerFeedback>,
    pub summary: Option<LessonSummary>,
    pub out_of_hearts: bool,
}

impl LessonSession {
    pub fn from_lesson(lesson: &Lesson) -> Self {
        Self {
            lesson_id: lesson.id.to_string(),
            lesson_title: lesson.title.to_string(),
            is_practice: false,
            base_xp_reward: lesson.xp_reward,
            gem_reward: lesson.gem_reward,
            concept_note: Some(lesson.concept_note.to_string()),
            concept_code: lesson.concept_code.map(str::to_string),
            show_concept_intro: true,
            exercises: lesson.exercises.clone(),
            current_index: 0,
            first_try_correct: 0,
            attempted_count: 0,
            combo: 0,
            max_combo: 0,
            last_feedback: None,
            summary: None,
            out_of_hearts: false,
        }
    }

    pub fn from_practice(title: impl Into<String>, exercises: Vec<Exercise>) -> Self {
        let count = exercises.len() as u32;
        Self {
            lesson_id: "practice".to_string(),
            lesson_title: title.into(),
            is_practice: true,
            base_xp_reward: count.saturating_mul(8).max(15),
            gem_reward: count.saturating_mul(3).max(8),
            concept_note: None,
            concept_code: None,
            show_concept_intro: false,
            exercises,
            current_index: 0,
            first_try_correct: 0,
            attempted_count: 0,
            combo: 0,
            max_combo: 0,
            last_feedback: None,
            summary: None,
            out_of_hearts: false,
        }
    }

    pub fn current_exercise(&self) -> Option<&Exercise> {
        self.exercises.get(self.current_index)
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.exercises.is_empty() {
            return 1.0;
        }
        let done = self.current_index + usize::from(self.last_feedback.is_some());
        (done as f32 / self.exercises.len() as f32).clamp(0.0, 1.0)
    }

    /// Submits an answer for the current exercise, updates stats and missed queue.
    /// Mistakes never lock the user out — every lesson stays open and stress-free.
    pub fn submit_answer(
        &mut self,
        profile: &mut UserProfile,
        answer: &UserAnswer,
        _now_secs: u64,
    ) -> Option<AnswerFeedback> {
        if self.last_feedback.is_some() || self.summary.is_some() {
            return None;
        }
        let ex = self.exercises.get(self.current_index)?;
        let (is_correct, expected_summary) = check_answer(ex, answer);
        self.attempted_count = self.attempted_count.saturating_add(1);
        profile.total_exercises_answered = profile.total_exercises_answered.saturating_add(1);

        let xp_gained;

        if is_correct {
            self.first_try_correct += 1;
            self.combo = self.combo.saturating_add(1);
            self.max_combo = self.max_combo.max(self.combo);
            profile.total_correct_answers = profile.total_correct_answers.saturating_add(1);
            profile.missed_exercise_ids.remove(ex.id);
            xp_gained = 5 + self.combo.min(5);
        } else {
            self.combo = 0;
            xp_gained = 0;
            profile.missed_exercise_ids.insert(ex.id.to_string());
        }

        let fb = AnswerFeedback {
            is_correct,
            expected_summary,
            explanation: ex.explanation.to_string(),
            xp_gained,
            combo_after: self.combo,
            lost_heart: false,
        };
        self.last_feedback = Some(fb.clone());
        Some(fb)
    }

    /// Advances to the next exercise or finalizes the lesson and computes rewards.
    pub fn advance(
        &mut self,
        profile: &mut UserProfile,
        tracks: &[Track],
        total_sandbox: usize,
        now_secs: u64,
    ) -> Option<LessonSummary> {
        if self.summary.is_some() {
            return self.summary.clone();
        }
        if self.exercises.is_empty() || self.last_feedback.is_none() {
            self.last_feedback = None;
            return None;
        }
        self.last_feedback = None;
        self.current_index += 1;
        if self.current_index < self.exercises.len() {
            return None;
        }

        let prev_level = rank_info(profile.xp).level;
        let total = self.exercises.len();
        let accuracy_pct = ((self.first_try_correct * 100) / total) as u8;
        let is_perfect = self.first_try_correct == total;

        let base_xp = self.base_xp_reward;
        let combo_bonus_xp = self.max_combo.saturating_mul(3);
        let perfect_bonus_xp = if is_perfect { 15 } else { 0 };
        let subtotal = base_xp
            .saturating_add(combo_bonus_xp)
            .saturating_add(perfect_bonus_xp);
        let boost_bonus_xp = if profile.double_xp_lessons_remaining > 0 {
            profile.double_xp_lessons_remaining -= 1;
            subtotal
        } else {
            0
        };
        let total_xp = subtotal.saturating_add(boost_bonus_xp);
        let gems_earned = self.gem_reward.saturating_add(if is_perfect { 5 } else { 0 });

        profile.xp = profile.xp.saturating_add(total_xp);
        refresh_daily_state(profile, now_secs);
        profile.daily_xp = profile.daily_xp.saturating_add(total_xp);
        profile.gems = profile.gems.saturating_add(gems_earned);
        if is_perfect {
            profile.perfect_lessons = profile.perfect_lessons.saturating_add(1);
        }
        mark_active_today(profile, now_secs);

        // Practice refills 1 heart if below max.
        if self.is_practice && profile.hearts < profile.max_hearts {
            profile.hearts = profile.hearts.saturating_add(1).min(profile.max_hearts);
        }

        let crowns_earned = if is_perfect {
            3
        } else if accuracy_pct >= 80 {
            2
        } else {
            1
        };

        if !self.is_practice {
            let entry = profile
                .completed_lessons
                .entry(self.lesson_id.clone())
                .or_insert(LessonProgress {
                    completions: 0,
                    best_accuracy_pct: 0,
                    crowns: 0,
                });
            entry.completions = entry.completions.saturating_add(1);
            entry.best_accuracy_pct = entry.best_accuracy_pct.max(accuracy_pct);
            entry.crowns = entry.crowns.max(crowns_earned);
        }

        let new_level = rank_info(profile.xp).level;
        let leveled_up_to = if new_level > prev_level {
            Some(new_level)
        } else {
            None
        };

        let new_achievements = evaluate_achievements(profile, tracks, total_sandbox);

        let summary = LessonSummary {
            lesson_title: self.lesson_title.clone(),
            is_practice: self.is_practice,
            base_xp,
            combo_bonus_xp,
            perfect_bonus_xp,
            boost_bonus_xp,
            total_xp,
            gems_earned,
            accuracy_pct,
            crowns_earned,
            leveled_up_to,
            new_achievements,
        };
        self.summary = Some(summary.clone());
        Some(summary)
    }
}

/// Builds a shuffled practice batch using partial Fisher-Yates (cloning only the returned items).
pub fn build_practice_batch(
    tracks: &[Track],
    profile: &UserProfile,
    filter_error_only: bool,
    only_missed: bool,
    limit: usize,
    seed: u64,
) -> Vec<Exercise> {
    if limit == 0 {
        return Vec::new();
    }
    let mut pool: Vec<&Exercise> = Vec::new();
    for track in tracks {
        for lesson in &track.lessons {
            for ex in &lesson.exercises {
                if only_missed && !profile.missed_exercise_ids.contains(ex.id) {
                    continue;
                }
                if filter_error_only
                    && !matches!(
                        ex.kind,
                        ExerciseKind::ErrorDiagnosis { .. } | ExerciseKind::SpotTheLine { .. }
                    )
                {
                    continue;
                }
                pool.push(ex);
            }
        }
    }
    let k = limit.min(pool.len());
    let mut s = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    for i in 0..k {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = i + (s as usize) % (pool.len() - i);
        pool.swap(i, j);
    }
    pool.into_iter().take(k).cloned().collect()
}
