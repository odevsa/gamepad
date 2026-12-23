//! Gamepad: composition root. Wires infra adapters into the shell and opens the
//! window. See CLAUDE.md and docs/architecture/overview.md.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod views;

use gamepad_core::AppState;
use gamepad_core::settings::SettingsRepository;
use gamepad_infra::backend::BackendConfig;
use gamepad_infra::{JsonSettingsRepository, os, paths, spawn_backend};
use gamepad_ui::assets::Assets;
use gpui::{
    App, Bounds, WindowBounds, WindowDecorations, WindowOptions, point, prelude::*, px, size,
};
use std::sync::Arc;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    // Infra: settings, user override files, input thread.
    let repository = Arc::new(JsonSettingsRepository::in_config_dir());
    let settings = repository.load();
    let config_dir = paths::config_dir();
    let backend_config = BackendConfig {
        user_sdl_mappings: config_dir
            .as_deref()
            .and_then(paths::read_user_sdl_mappings),
        user_layouts: config_dir.as_deref().and_then(paths::read_user_layouts),
    };
    let (backend, events) = spawn_backend(backend_config);
    let services = app::Services {
        settings: repository,
        backend,
        os_locale: os::locale(),
    };
    let state = AppState::new(settings);

    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(e) = cx.text_system().add_fonts(gamepad_ui::assets::fonts()) {
                log::warn!("cannot load embedded fonts: {e}");
            }
            app::bind_keys(cx);
            app::register_actions(cx);
            let bounds = Bounds::centered(None, size(px(1180.), px(760.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(800.), px(560.))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Gamepad".into()),
                    // Spec 012: the app draws the title bar; macOS keeps its buttons.
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.), px(13.))),
                }),
                app_owns_titlebar_drag: true,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("io.github.odevsa.gamepad".into()),
                // Keep full frame rate while testing a pad with the window unfocused (NFR-PERF-01).
                inactive_frame_interval: None,
                focus: true,
                ..Default::default()
            };
            cx.open_window(options, move |window, cx| {
                app::new_shell(state, services, events, window, cx)
            })
            .detach_and_log_err(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}
