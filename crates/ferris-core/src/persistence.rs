//! Safe, atomic JSON save/load persistence for `UserProfile`.

use crate::model::UserProfile;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Resolves the platform-appropriate save file path.
pub fn default_save_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(|p| PathBuf::from(p).join("FerrisQuest").join("save.json"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|p| {
            PathBuf::from(p)
                .join("Library")
                .join("Application Support")
                .join("FerrisQuest")
                .join("save.json")
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            Some(PathBuf::from(xdg).join("ferris-quest").join("save.json"))
        } else {
            std::env::var_os("HOME").map(|p| {
                PathBuf::from(p)
                    .join(".local")
                    .join("share")
                    .join("ferris-quest")
                    .join("save.json")
            })
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = OsString::from(path.as_os_str());
    os.push(suffix);
    PathBuf::from(os)
}

/// Clamps loaded profile fields so corrupt or hand-edited saves can't break gameplay.
fn sanitize_profile(mut p: UserProfile) -> UserProfile {
    if p.display_name.trim().is_empty() {
        p.display_name = "Ferris Apprentice".to_string();
    }
    if p.max_hearts == 0 {
        p.max_hearts = 5;
    }
    p.max_hearts = p.max_hearts.clamp(1, 20);
    p.hearts = p.hearts.min(p.max_hearts);
    p.streak_freezes = p.streak_freezes.min(3);
    p.double_xp_lessons_remaining = p.double_xp_lessons_remaining.min(100);
    if p.daily_goal_xp == 0 {
        p.daily_goal_xp = 50;
    }
    p.version = 1;
    p
}

/// Loads `UserProfile` from disk. If the primary file is corrupt or invalid UTF-8,
/// attempts recovery from `<path>.bak` *before* preserving the corrupt file to `<path>.corrupt`.
pub fn load_profile(path: Option<&Path>) -> UserProfile {
    let Some(path) = path else {
        return UserProfile::default();
    };
    let backup_path = append_suffix(path, ".bak");
    let raw_bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => {
            // Try backup if primary is missing/unreadable.
            if let Ok(bak_bytes) = std::fs::read(&backup_path)
                && let Ok(bak_str) = std::str::from_utf8(&bak_bytes)
                && let Ok(profile) = serde_json::from_str::<UserProfile>(bak_str)
            {
                return sanitize_profile(profile);
            }
            return UserProfile::default();
        }
    };
    if let Ok(raw) = std::str::from_utf8(&raw_bytes)
        && let Ok(profile) = serde_json::from_str::<UserProfile>(raw)
    {
        return sanitize_profile(profile);
    }
    // Primary is corrupt or invalid UTF-8: try restoring from `.bak` WITHOUT overwriting `.bak`!
    if let Ok(bak_bytes) = std::fs::read(&backup_path)
        && let Ok(bak_str) = std::str::from_utf8(&bak_bytes)
        && let Ok(profile) = serde_json::from_str::<UserProfile>(bak_str)
    {
        let _ = std::fs::copy(path, append_suffix(path, ".corrupt"));
        return sanitize_profile(profile);
    }
    if !raw_bytes.is_empty() {
        let _ = std::fs::copy(path, append_suffix(path, ".corrupt"));
    }
    UserProfile::default()
}

/// Atomically persists `UserProfile` as pretty-printed JSON (temp write + backup + rename).
pub fn save_profile(path: Option<&Path>, profile: &UserProfile) -> Result<(), String> {
    let Some(path) = path else {
        return Ok(());
    };
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create save folder: {e}"))?;
    }
    let json = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Could not serialize profile: {e}"))?;
    static SAVE_SEQ: AtomicU64 = AtomicU64::new(1);
    let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp = append_suffix(path, &format!(".tmp.{pid}.{seq}"));
    let bak = append_suffix(path, ".bak");
    std::fs::write(&tmp, json).map_err(|e| format!("Could not write temp save file: {e}"))?;
    // Rotate existing valid file to `.bak` only after tmp write succeeded.
    if path.exists() {
        let _ = std::fs::copy(path, &bak);
    }
    if std::fs::rename(&tmp, path).is_err() {
        // Fallback for filesystems where rename doesn't overwrite: keep `.bak` safe!
        let _ = std::fs::remove_file(path);
        if let Err(e) = std::fs::rename(&tmp, path) {
            // Restore backup so we never leave the user with zero save file.
            if bak.exists() {
                let _ = std::fs::copy(&bak, path);
            }
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("Could not finalize save file: {e}"));
        }
    }
    Ok(())
}
