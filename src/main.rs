#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod config;
mod hotkeys;
mod i18n;
mod mascot;
mod popup;
mod scheduler;
mod theme;
mod tray;

use app::MochiBreakApp;
use mascot::generate_window_icon;
use std::sync::Arc;

fn setup_cyrillic_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\calibri.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ];

    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "system_ui".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system_ui".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("system_ui".to_owned());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let icon = Arc::new(generate_window_icon());
    let initial_lang = config::AppConfig::load().language;

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(i18n::t(initial_lang).window_title)
            .with_inner_size([840.0, 680.0])
            .with_min_inner_size([680.0, 560.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "MochiBreak",
        native_options,
        Box::new(|cc| {
            setup_cyrillic_fonts(&cc.egui_ctx);
            Ok(Box::new(MochiBreakApp::new(cc)))
        }),
    )
}
