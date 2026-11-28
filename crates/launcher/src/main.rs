// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod artwork;
mod demo;
mod gamepad;

use chrono::{Local, Utc};
use emu_core::{CoreError, Game, LaunchConfig};
use library::{scan_folders, LibraryDb};
use settings::{default_data_dir, AppSettings};
use slint::{Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

slint::include_modules!();

thread_local! {
    static ARTWORK_CACHE: RefCell<HashMap<String, (Image, Image)>> = RefCell::new(HashMap::new());
}

struct AppState {
    data_dir: PathBuf,
    settings_path: PathBuf,
    settings: AppSettings,
    db: LibraryDb,
    using_demo: bool,
    games: Vec<Game>,
    notifications: Vec<(String, String, String)>,
    filter_console: String,
    sort_by: String,
    search_query: String,
}

impl AppState {
    fn reload_games(&mut self) {
        let demo_enabled = std::env::var("UNIEMU_DEMO").as_deref() == Ok("1");
        match self.db.list_games() {
            Ok(real) if !real.is_empty() => {
                self.using_demo = false;
                self.games = real;
            }
            _ if demo_enabled => {
                self.using_demo = true;
                self.games = demo::demo_games();
            }
            _ => {
                self.using_demo = false;
                self.games = Vec::new();
            }
        }
    }

    fn push_notification(&mut self, title: impl Into<String>, detail: impl Into<String>) {
        let time = Local::now().format("%-I:%M %p").to_string();
        self.notifications.insert(0, (title.into(), detail.into(), time));
        self.notifications.truncate(12);
    }

    fn artwork_for(&self, game: &Game) -> (Image, Image) {
        let covers_dir = self.data_dir.join("covers");
        let key = format!(
            "{}::{}::{}",
            game.id,
            game.title,
            game.cover_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
        ARTWORK_CACHE.with(|cache| {
            if let Some(cached) = cache.borrow().get(&key) {
                return cached.clone();
            }
            let imgs = artwork::load_or_generate_cover_and_bg(
                game.cover_path.as_deref(),
                Some(&game.rom_path),
                Some(&covers_dir),
                &game.id,
                &game.title,
            );
            cache.borrow_mut().insert(key, imgs.clone());
            imgs
        })
    }

    fn to_game_item(&self, game: &Game) -> GameItem {
        let (cover, bg_cover) = self.artwork_for(game);
        let emu_cfg = self
            .settings
            .emulators
            .iter()
            .find(|e| e.consoles.contains(&game.console));
        let emulator_name = emu_cfg.map(|e| e.name.clone()).unwrap_or_default();
        let emulator_installed = emu_cfg
            .and_then(|e| e.executable.as_ref())
            .is_some_and(|p| p.is_file());

        GameItem {
            id: game.id.clone().into(),
            title: game.title.clone().into(),
            console: game.console.display_name().into(),
            console_id: game.console.short_id().into(),
            cover,
            bg_cover,
            last_played_text: format_last_played(game.last_played).into(),
            playtime_text: format_playtime(game.total_playtime_secs).into(),
            has_last_played: game.last_played.is_some(),
            emulator_name: emulator_name.into(),
            emulator_installed,
            compatibility: game.compatibility.display_name().into(),
            file_info: format_file_info(&game.rom_path).into(),
            is_favorite: game.is_favorite,
            launch_args: game.launch_args.clone().unwrap_or_default().into(),
            rom_path: game.rom_path.to_string_lossy().into_owned().into(),
        }
    }

    fn filtered_items(&self, console_filter: &str, sort: &str, query: &str) -> Vec<GameItem> {
        let q = query.trim().to_ascii_lowercase();
        let mut list: Vec<Game> = self
            .games
            .iter()
            .filter(|g| console_filter == "all" || g.console.short_id() == console_filter)
            .filter(|g| q.is_empty() || g.title.to_ascii_lowercase().contains(&q))
            .cloned()
            .collect();

        match sort {
            "az" => list.sort_by_key(|a| a.title.to_lowercase()),
            "playtime" => list.sort_by_key(|a| std::cmp::Reverse(a.total_playtime_secs)),
            _ => list.sort_by(|a, b| {
                b.last_played
                    .unwrap_or(0)
                    .cmp(&a.last_played.unwrap_or(0))
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            }),
        }

        list.iter().map(|g| self.to_game_item(g)).collect()
    }
}

fn set_crossfade_backdrop(win: &MainWindow, img: Image) {
    if win.get_bg_use_b() {
        win.set_bg_image_a(img);
        win.set_bg_use_b(false);
    } else {
        win.set_bg_image_b(img);
        win.set_bg_use_b(true);
    }
}

fn sync_ui_from_state(win: &MainWindow, state: &AppState) {
    let home_items: Vec<GameItem> = state
        .games
        .iter()
        .take(7)
        .map(|g| state.to_game_item(g))
        .collect();

    let selected = (win.get_home_selected_index() as usize).min(home_items.len().saturating_sub(1));
    if let Some(first) = home_items.get(selected) {
        set_crossfade_backdrop(win, first.bg_cover.clone());
    }
    win.set_home_games(ModelRc::new(VecModel::from(home_items)));

    let lib_items = state.filtered_items(&state.filter_console, &state.sort_by, &state.search_query);
    win.set_library_games(ModelRc::new(VecModel::from(lib_items)));

    let has_emu = state
        .settings
        .emulators
        .iter()
        .any(|e| e.executable.as_ref().is_some_and(|p| p.is_file()));
    win.set_has_emulator_configured(has_emu);
    win.set_has_folder_configured(!state.settings.game_folders.is_empty());

    let emu_items: Vec<EmulatorItem> = state
        .settings
        .emulators
        .iter()
        .map(|e| {
            let installed = e.executable.as_ref().is_some_and(|p| p.is_file());
            let consoles = e
                .consoles
                .iter()
                .map(|c| c.display_name())
                .collect::<Vec<_>>()
                .join(" / ");
            EmulatorItem {
                id: e.id.clone().into(),
                name: e.name.clone().into(),
                consoles: consoles.into(),
                exe_path: e
                    .executable
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default()
                    .into(),
                installed,
                default_args: e.default_args.join(" ").into(),
            }
        })
        .collect();
    win.set_emulators(ModelRc::new(VecModel::from(emu_items)));

    let folders: Vec<SharedString> = state
        .settings
        .game_folders
        .iter()
        .map(|p| p.to_string_lossy().into_owned().into())
        .collect();
    win.set_game_folders(ModelRc::new(VecModel::from(folders)));

    let notifs: Vec<NotificationItem> = state
        .notifications
        .iter()
        .map(|(t, d, tm)| NotificationItem {
            title: t.clone().into(),
            detail: d.clone().into(),
            time: tm.clone().into(),
        })
        .collect();
    win.set_notifications(ModelRc::new(VecModel::from(notifs)));

    win.set_swap_confirm_cancel(state.settings.controller.swap_confirm_cancel);
    win.set_fullscreen_on_launch(state.settings.fullscreen_on_launch);
}

fn show_toast(win: &MainWindow, msg: &str) {
    win.set_toast_message(msg.into());
    let weak = win.as_weak();
    Timer::single_shot(Duration::from_secs(3), move || {
        if let Some(w) = weak.upgrade() {
            w.set_toast_message("".into());
        }
    });
}

fn format_clock() -> String {
    Local::now().format("%-I:%M %p").to_string()
}

fn format_last_played(ts: Option<i64>) -> String {
    let Some(t) = ts else {
        return "Never played".to_string();
    };
    let diff = (Utc::now().timestamp() - t).max(0);
    if diff < 60 {
        "Last played just now".to_string()
    } else if diff < 3600 {
        format!("Last played {}m ago", diff / 60)
    } else if diff < 86400 {
        format!("Last played {}h ago", diff / 3600)
    } else {
        format!("Last played {}d ago", diff / 86400)
    }
}

fn format_playtime(secs: u64) -> String {
    if secs < 60 {
        "0h total".to_string()
    } else if secs < 3600 {
        format!("{}m total", secs / 60)
    } else {
        format!("{}h total", secs / 3600)
    }
}

fn format_file_info(path: &std::path::Path) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_uppercase())
        .unwrap_or_default();
    if let Ok(meta) = std::fs::metadata(path) {
        let bytes = meta.len() as f64;
        let size_str = if bytes >= 1024.0 * 1024.0 * 1024.0 {
            format!("{:.1} GB", bytes / (1024.0 * 1024.0 * 1024.0))
        } else if bytes >= 1024.0 * 1024.0 {
            format!("{:.0} MB", bytes / (1024.0 * 1024.0))
        } else {
            format!("{:.0} KB", (bytes / 1024.0).max(1.0))
        };
        if ext.is_empty() {
            size_str
        } else {
            format!("{ext} · {size_str}")
        }
    } else {
        ext
    }
}

fn open_url_in_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = default_data_dir();
    let settings_path = data_dir.join("settings.json");
    let db_path = data_dir.join("library.db");

    let settings = AppSettings::load_or_default(&settings_path).unwrap_or_default();
    let db = LibraryDb::open(&db_path)?;

    let mut initial = AppState {
        data_dir,
        settings_path,
        settings,
        db,
        using_demo: false,
        games: Vec::new(),
        notifications: Vec::new(),
        filter_console: "all".to_string(),
        sort_by: "recent".to_string(),
        search_query: String::new(),
    };
    initial.reload_games();

    let swap_flag = Arc::new(AtomicBool::new(initial.settings.controller.swap_confirm_cancel));
    let win_state = initial.settings.window.clone();
    let state = Arc::new(Mutex::new(initial));

    let win = MainWindow::new()?;
    // Restore saved window geometry
    if let (Some(w), Some(h)) = (win_state.width, win_state.height) {
        win.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
    }
    if let (Some(x), Some(y)) = (win_state.x, win_state.y) {
        win.window().set_position(slint::LogicalPosition::new(x as f32, y as f32));
    }
    if win_state.maximized {
        win.window().set_maximized(true);
    }

    win.set_clock_text(format_clock().into());
    if let Ok(guard) = state.lock() {
        sync_ui_from_state(&win, &guard);
    }

    let clock_timer = Rc::new(Timer::default());
    {
        let weak = win.as_weak();
        clock_timer.start(TimerMode::Repeated, Duration::from_secs(20), move || {
            if let Some(w) = weak.upgrade() {
                w.set_clock_text(format_clock().into());
            }
        });
    }

    gamepad::spawn_gamepad_thread(win.as_weak(), Arc::clone(&swap_flag));

    // Selection change cross-fades backdrop
    {
        let weak = win.as_weak();
        win.on_select_home_game(move |idx| {
            let Some(w) = weak.upgrade() else { return };
            let games = w.get_home_games();
            if idx >= 0 && (idx as usize) < games.row_count() {
                if let Some(item) = slint::Model::row_data(&games, idx as usize) {
                    set_crossfade_backdrop(&w, item.bg_cover);
                }
            }
        });
    }

    // F11 fullscreen toggle
    {
        let weak = win.as_weak();
        win.on_toggle_fullscreen(move || {
            if let Some(w) = weak.upgrade() {
                let fs = w.window().is_fullscreen();
                w.window().set_fullscreen(!fs);
            }
        });
    }

    {
        let weak = win.as_weak();
        win.on_navigate(move |screen| {
            if let Some(w) = weak.upgrade() {
                w.set_active_screen(screen);
            }
        });
    }
    {
        let weak = win.as_weak();
        win.on_open_library(move || {
            if let Some(w) = weak.upgrade() {
                w.set_active_screen(ActiveScreen::Library);
            }
        });
    }
    {
        let weak = win.as_weak();
        win.on_open_quick_settings(move || {
            if let Some(w) = weak.upgrade() {
                let open = w.get_quick_settings_open();
                w.set_quick_settings_open(!open);
            }
        });
    }
    {
        let weak = win.as_weak();
        win.on_show_toast(move |msg| {
            if let Some(w) = weak.upgrade() {
                show_toast(&w, &msg);
            }
        });
    }
    win.on_open_external_url(move |url| {
        open_url_in_browser(url.as_str());
    });

    // Cycle compatibility badge (Unknown -> Boots -> In-game -> Playable)
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_cycle_compatibility(move |id| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                if let Some(g) = guard.games.iter_mut().find(|g| g.id == id.as_str()) {
                    let next = g.compatibility.next();
                    g.compatibility = next;
                    if !guard.using_demo {
                        let _ = guard.db.set_compatibility(id.as_str(), next);
                        guard.reload_games();
                    }
                    sync_ui_from_state(&w, &guard);
                    show_toast(&w, &format!("Compatibility: {}", next.display_name()));
                }
            }
        });
    }

    // Play game
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_play_game_by_id(move |id| {
            let Some(w) = weak.upgrade() else { return };
            let id_str = id.to_string();
            let (game_opt, registry, using_demo, fullscreen) = {
                let Ok(guard) = state.lock() else { return };
                let g = guard.games.iter().find(|g| g.id == id_str).cloned();
                (
                    g,
                    guard.settings.build_registry(),
                    guard.using_demo,
                    guard.settings.fullscreen_on_launch,
                )
            };

            let Some(game) = game_opt else { return };
            if using_demo {
                show_toast(&w, &format!("Demo mode: '{}' is a preview item", game.title));
                return;
            }

            let Some(core) = registry.get_for_console(game.console) else {
                w.set_missing_emu_title("Emulator Not Configured".into());
                w.set_missing_emu_message(
                    format!("No emulator is configured for {}. Open Emulators to browse for one.", game.console).into(),
                );
                w.set_missing_emu_open(true);
                return;
            };

            let mut config = LaunchConfig::from_args_str(game.launch_args.as_deref());
            if fullscreen && !config.extra_args.iter().any(|a| a == "--fullscreen") {
                config.extra_args.push("--fullscreen".to_string());
            }

            match core.launch(&game, &config) {
                Ok(mut child) => {
                    show_toast(&w, &format!("Launching {} via {}...", game.title, core.name()));
                    if let Ok(mut guard) = state.lock() {
                        let _ = guard.db.record_launch(&game.id);
                        guard.reload_games();
                        sync_ui_from_state(&w, &guard);
                    }

                    let weak_bg = w.as_weak();
                    let state_bg = Arc::clone(&state);
                    let game_id = game.id.clone();
                    std::thread::spawn(move || {
                        let started = Instant::now();
                        let _ = child.wait();
                        let elapsed = started.elapsed().as_secs();
                        if elapsed > 0 {
                            if let Ok(guard) = state_bg.lock() {
                                let _ = guard.db.add_playtime(&game_id, elapsed);
                            }
                        }
                        let _ = slint::invoke_from_event_loop(move || {
                            let Some(w2) = weak_bg.upgrade() else { return };
                            if let Ok(mut guard) = state_bg.lock() {
                                guard.reload_games();
                                sync_ui_from_state(&w2, &guard);
                            }
                        });
                    });
                }
                Err(
                    CoreError::ExecutableNotConfigured { console }
                    | CoreError::EmulatorNotFound { console, .. },
                ) => {
                    if let Ok(mut guard) = state.lock() {
                        guard.push_notification(
                            "Emulator Missing",
                            format!("Set executable path for {console}"),
                        );
                        sync_ui_from_state(&w, &guard);
                    }
                    w.set_missing_emu_title("Emulator Not Found".into());
                    w.set_missing_emu_message(
                        format!(
                            "The emulator executable for {} is missing or not set. Please locate it in Emulators.",
                            console
                        )
                        .into(),
                    );
                    w.set_missing_emu_open(true);
                }
                Err(err) => {
                    show_toast(&w, &format!("Launch failed: {err}"));
                }
            }
        });
    }

    // Emulators & Folders
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_browse_emulator(move |emu_id| {
            let Some(w) = weak.upgrade() else { return };
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Select Emulator Executable")
                .pick_file()
            {
                if let Ok(mut guard) = state.lock() {
                    guard.settings.set_emulator_path(&emu_id, Some(path));
                    let _ = guard.settings.save(&guard.settings_path);
                    sync_ui_from_state(&w, &guard);
                    show_toast(&w, "Emulator path saved");
                }
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_clear_emulator(move |emu_id| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                guard.settings.set_emulator_path(&emu_id, None);
                let _ = guard.settings.save(&guard.settings_path);
                sync_ui_from_state(&w, &guard);
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_add_game_folder(move || {
            let Some(w) = weak.upgrade() else { return };
            if let Some(folder) = rfd::FileDialog::new()
                .set_title("Select Game Folder")
                .pick_folder()
            {
                if let Ok(mut guard) = state.lock() {
                    if !guard.settings.game_folders.contains(&folder) {
                        guard.settings.game_folders.push(folder);
                        let _ = guard.settings.save(&guard.settings_path);
                        sync_ui_from_state(&w, &guard);
                    }
                }
                w.invoke_scan_folders();
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_remove_game_folder(move |folder_str| {
            let Some(w) = weak.upgrade() else { return };
            let target = PathBuf::from(folder_str.as_str());
            if let Ok(mut guard) = state.lock() {
                guard.settings.game_folders.retain(|p| p != &target);
                let _ = guard.settings.save(&guard.settings_path);
                sync_ui_from_state(&w, &guard);
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_scan_folders(move || {
            let Some(w) = weak.upgrade() else { return };
            let folders = {
                let Ok(guard) = state.lock() else { return };
                guard.settings.game_folders.clone()
            };
            if folders.is_empty() {
                show_toast(&w, "Add a game folder first");
                return;
            }
            w.set_is_scanning(true);
            let weak_bg = w.as_weak();
            let state_bg = Arc::clone(&state);
            std::thread::spawn(move || {
                let scanned = scan_folders(&folders);
                let count = scanned.len();
                if let Ok(mut guard) = state_bg.lock() {
                    let _ = guard.db.upsert_scanned_games(&scanned);
                    guard.reload_games();
                    guard.push_notification(
                        "Library Scan Finished",
                        format!("Found {count} supported game file(s)"),
                    );
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(w2) = weak_bg.upgrade() else { return };
                    w2.set_is_scanning(false);
                    if let Ok(guard) = state_bg.lock() {
                        sync_ui_from_state(&w2, &guard);
                    }
                    show_toast(&w2, &format!("Scan complete: {count} game(s) found"));
                });
            });
        });
    }

    // Library & Search overlay
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_library_filter_changed(move |console, sort, query| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                guard.filter_console = console.to_string();
                guard.sort_by = sort.to_string();
                guard.search_query = query.to_string();
                let items = guard.filtered_items(&guard.filter_console, &guard.sort_by, &guard.search_query);
                w.set_library_games(ModelRc::new(VecModel::from(items)));
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_search_overlay_changed(move |query| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(guard) = state.lock() {
                let items = guard.filtered_items("all", "az", query.as_str());
                w.set_search_results(ModelRc::new(VecModel::from(items)));
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_clear_notifications(move || {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                guard.notifications.clear();
                sync_ui_from_state(&w, &guard);
            }
        });
    }

    // Game options
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_open_game_options(move |id| {
            let Some(w) = weak.upgrade() else { return };
            let Ok(guard) = state.lock() else { return };
            if let Some(g) = guard.games.iter().find(|g| g.id == id.as_str()) {
                w.set_options_game_id(g.id.clone().into());
                w.set_options_game_title(g.title.clone().into());
                w.set_options_game_console(g.console.display_name().into());
                w.set_options_is_favorite(g.is_favorite);
                w.set_options_launch_args(g.launch_args.clone().unwrap_or_default().into());
                w.set_options_open(true);
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_toggle_favorite(move |id| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                let next = !guard
                    .games
                    .iter()
                    .find(|g| g.id == id.as_str())
                    .map(|g| g.is_favorite)
                    .unwrap_or(false);
                if guard.using_demo {
                    if let Some(g) = guard.games.iter_mut().find(|g| g.id == id.as_str()) {
                        g.is_favorite = next;
                    }
                } else {
                    let _ = guard.db.set_favorite(id.as_str(), next);
                    guard.reload_games();
                }
                w.set_options_is_favorite(next);
                sync_ui_from_state(&w, &guard);
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_save_launch_args(move |id, args| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                if !guard.using_demo {
                    let _ = guard.db.set_launch_args(id.as_str(), Some(args.as_str()));
                    guard.reload_games();
                }
                sync_ui_from_state(&w, &guard);
                show_toast(&w, "Launch arguments saved");
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_change_cover(move |id| {
            let Some(w) = weak.upgrade() else { return };
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Select Cover Image")
                .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            {
                if let Ok(mut guard) = state.lock() {
                    if !guard.using_demo {
                        let _ = guard.db.set_cover_path(id.as_str(), Some(&path));
                        guard.reload_games();
                    } else if let Some(g) = guard.games.iter_mut().find(|g| g.id == id.as_str()) {
                        g.cover_path = Some(path);
                    }
                    sync_ui_from_state(&w, &guard);
                    show_toast(&w, "Cover art updated");
                }
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_remove_game(move |id| {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                if !guard.using_demo {
                    let _ = guard.db.remove_game(id.as_str());
                    guard.reload_games();
                } else {
                    guard.games.retain(|g| g.id != id.as_str());
                }
                w.set_options_open(false);
                w.set_home_selected_index(0);
                sync_ui_from_state(&w, &guard);
                show_toast(&w, "Game removed from library");
            }
        });
    }

    // Quick settings toggles
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        let swap_flag = Arc::clone(&swap_flag);
        win.on_toggle_swap_buttons(move || {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                let next = !guard.settings.controller.swap_confirm_cancel;
                guard.settings.controller.swap_confirm_cancel = next;
                swap_flag.store(next, Ordering::Relaxed);
                let _ = guard.settings.save(&guard.settings_path);
                sync_ui_from_state(&w, &guard);
            }
        });
    }
    {
        let weak = win.as_weak();
        let state = Arc::clone(&state);
        win.on_toggle_fullscreen_launch(move || {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(mut guard) = state.lock() {
                guard.settings.fullscreen_on_launch = !guard.settings.fullscreen_on_launch;
                let _ = guard.settings.save(&guard.settings_path);
                sync_ui_from_state(&w, &guard);
            }
        });
    }

    // Optional headless/automated screenshot mode: UNIEMU_SCREENSHOT=path.png UNIEMU_SCREEN=home|library|emulators|options
    if let Ok(shot_path) = std::env::var("UNIEMU_SCREENSHOT") {
        let w_px = std::env::var("UNIEMU_WIDTH")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1920.0);
        let h_px = std::env::var("UNIEMU_HEIGHT")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1080.0);
        win.window().set_size(slint::LogicalSize::new(w_px, h_px));

        match std::env::var("UNIEMU_SCREEN").as_deref() {
            Ok("library") => win.set_active_screen(ActiveScreen::Library),
            Ok("emulators") => win.set_active_screen(ActiveScreen::Emulators),
            Ok("options") => {
                let games = win.get_home_games();
                if let Some(first) = slint::Model::row_data(&games, 0) {
                    win.invoke_open_game_options(first.id);
                }
            }
            _ => {}
        }

        let weak_shot = win.as_weak();
        Timer::single_shot(Duration::from_millis(400), move || {
            if let Some(w) = weak_shot.upgrade() {
                if let Ok(buf) = w.window().take_snapshot() {
                    if let Some(img) = image::RgbaImage::from_raw(
                        buf.width(),
                        buf.height(),
                        buf.as_bytes().to_vec(),
                    ) {
                        let _ = img.save(&shot_path);
                    }
                }
            }
            let _ = slint::quit_event_loop();
        });
    }

    win.run()?;

    // Persist window geometry on exit
    if let Ok(mut guard) = state.lock() {
        let size = win.window().size().to_logical(win.window().scale_factor());
        let pos = win.window().position().to_logical(win.window().scale_factor());
        guard.settings.window.width = Some(size.width.max(960.0) as u32);
        guard.settings.window.height = Some(size.height.max(600.0) as u32);
        guard.settings.window.x = Some(pos.x as i32);
        guard.settings.window.y = Some(pos.y as i32);
        guard.settings.window.maximized = win.window().is_maximized();
        let _ = guard.settings.save(&guard.settings_path);
    }

    Ok(())
}
