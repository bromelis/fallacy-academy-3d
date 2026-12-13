mod curriculum;
mod game;
mod grades_1_to_4;
mod grades_5_to_8;
mod grades_9_to_12;
mod math3d;
mod scene3d;
mod ui;

use egui::ViewportBuilder;
use ui::FallacyApp;

pub const APP_ID: &str = "io.github.fallacyclassroom.FallacyClassroom";

fn main() -> eframe::Result<()> {
    let icon = build_window_icon();

    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Fallacy Academy 3D — Grades 1–12 Logic Classroom")
            .with_app_id(APP_ID)
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([960.0, 660.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Fallacy Academy 3D",
        native_options,
        Box::new(|cc| Ok(Box::new(FallacyApp::new(cc)))),
    )
}

/// Procedurally generates a crisp 64x64 RGBA icon (green chalkboard with wooden frame + gold emblem).
fn build_window_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let fx = x as f32 - 31.5;
            let fy = y as f32 - 31.5;

            let in_outer = x >= 4 && x < 60 && y >= 6 && y < 58;
            let in_slate = x >= 10 && x < 54 && y >= 12 && y < 52;
            let dist_center = (fx * fx + fy * fy).sqrt();

            let color = if dist_center < 11.5 {
                [250, 204, 21, 255]
            } else if dist_center < 14.0 && in_slate {
                [245, 158, 11, 255]
            } else if in_slate {
                [31, 78, 58, 255]
            } else if in_outer {
                [156, 102, 54, 255]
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
