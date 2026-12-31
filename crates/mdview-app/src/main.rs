//! MD View entry point.

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use crisol::egui;
mod app;
mod app_icon;
mod cli;
mod close_flow;
mod commands;
mod conflict;
mod crisol_chrome;
mod crisol_content;
mod crisol_menu;
mod crisol_menu_rows;
mod crisol_menus;
mod crisol_search;
mod crisol_settings;
mod crisol_shell;
mod crisol_status;
mod crisol_title_bar;
mod document_ops;
mod editor_pane;
mod file_ops;
mod grid_view;
mod history;
mod image_view;
mod install;
mod lightbox;
mod links;
mod load_job;
mod logging;
mod math_flow;
mod media_runtime;
mod menu_keyboard;
mod mode_switch;
mod navigation;
mod outline;
mod palette_flow;
mod palette_view;
mod pdf_export;
mod perf;
mod pixel_snap;
mod reading;
mod renderer;
mod search;
mod search_worker;
mod settings;
mod sidebar;
mod single_instance;
mod split;
mod split_sync;
mod tabs;
mod ui_shell;
mod update_ui;
mod updater;
mod viewers;
mod workspace_flow;
mod workspace_ops;
mod zoom_raster;

use std::sync::{Arc, Mutex};

use cli::CliAction;
use single_instance::Acquired;

fn main() -> crisol::eframe::Result {
    logging::init();
    log::info!(
        "startup version={} args={:?} log={:?}",
        env!("CARGO_PKG_VERSION"),
        std::env::args().skip(1).collect::<Vec<_>>(),
        logging::active_log_path()
    );

    let action = match cli::parse(std::env::args().skip(1)) {
        Ok(action) => action,
        Err(error) => {
            eprintln!("error: {error}\n\n{}", cli::HELP);
            std::process::exit(2);
        }
    };

    match &action {
        CliAction::Help => {
            print!("{}", cli::HELP);
            return Ok(());
        }
        CliAction::Version => {
            println!("mdview {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        CliAction::Run { .. } => {}
    }

    let wake_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let primary = if let CliAction::Run { paths } = &action {
        let wake_slot = wake_slot.clone();
        let wake = move || {
            if let Ok(slot) = wake_slot.lock()
                && let Some(ctx) = slot.as_ref()
            {
                ctx.request_repaint();
            }
        };
        match single_instance::acquire(paths, wake) {
            Ok(Acquired::Primary(primary)) => Some(primary),
            Ok(Acquired::Forwarded) => return Ok(()),
            Err(error) => {
                log::warn!("single-instance coordination unavailable: {error}");
                None
            }
        }
    } else {
        None
    };

    // Files opened from Finder arrive as an Apple Event, not in argv (no-op elsewhere).
    {
        let wake_slot = wake_slot.clone();
        mdview_macos::install_open_documents(move || {
            if let Ok(slot) = wake_slot.lock()
                && let Some(ctx) = slot.as_ref()
            {
                ctx.request_repaint();
            }
        });
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([980.0, 720.0])
        .with_min_inner_size([640.0, 420.0])
        .with_decorations(false)
        .with_app_id("mdview")
        .with_title("MD View");
    if let Some(icon) = app_icon::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = || crisol::eframe::NativeOptions {
        viewport: viewport.clone(),
        ..Default::default()
    };

    renderer::run(
        options,
        renderer::Launch {
            action,
            primary,
            wake: wake_slot,
        },
    )
}
