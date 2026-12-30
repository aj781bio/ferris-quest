#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod confetti;
#[cfg(feature = "editor")]
mod editor;
mod theme;
mod views;

use app::FerrisQuestApp;
use std::sync::Arc;

/// Procedurally generates a crisp 32x32 Ferris-orange crab window icon.
fn build_app_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32 - 15.5) / 15.5;
            let fy = (y as f32 - 16.5) / 15.5;
            let idx = (y * size + x) * 4;

            let in_shell = (fx / 0.78).powi(2) + (fy / 0.54).powi(2) <= 1.0;
            let in_l_claw = ((fx + 0.78) / 0.24).powi(2) + ((fy + 0.35) / 0.24).powi(2) <= 1.0;
            let in_r_claw = ((fx - 0.78) / 0.24).powi(2) + ((fy + 0.35) / 0.24).powi(2) <= 1.0;
            let in_l_eye = ((fx + 0.28) / 0.14).powi(2) + ((fy + 0.12) / 0.16).powi(2) <= 1.0;
            let in_r_eye = ((fx - 0.28) / 0.14).powi(2) + ((fy + 0.12) / 0.16).powi(2) <= 1.0;
            let in_l_pupil = ((fx + 0.28) / 0.07).powi(2) + ((fy + 0.10) / 0.09).powi(2) <= 1.0;
            let in_r_pupil = ((fx - 0.28) / 0.07).powi(2) + ((fy + 0.10) / 0.09).powi(2) <= 1.0;

            let color = if in_l_pupil || in_r_pupil {
                [24, 28, 34, 255]
            } else if in_l_eye || in_r_eye {
                [255, 255, 255, 255]
            } else if in_shell || in_l_claw || in_r_claw {
                [247, 108, 28, 255]
            } else {
                [0, 0, 0, 0]
            };
            rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let title = if cfg!(feature = "demo") {
        "FerrisQuest Demo — Interactive Rust Mastery"
    } else {
        "FerrisQuest — Interactive Rust Mastery"
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([420.0, 620.0])
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "FerrisQuest",
        options,
        Box::new(|_cc| Ok(Box::new(FerrisQuestApp::new()))),
    )
}
