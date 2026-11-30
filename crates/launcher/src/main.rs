#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod artwork;
mod cover_fetcher;
mod emu_downloader;
mod gamepad;
mod pkg_extractor;
mod sound;
mod sysdiag;
mod updater;

use chrono::{Local, Utc};
use emu_core::{CoreError, Game, LaunchConfig};
use library::LibraryDb;
use settings::{default_data_dir, AppSettings};
use slint::{Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

slint::include_modules!();

struct AppState {
    settings: AppSettings,
    settings_path: PathBuf,
    db_path: PathBuf,
    games: Vec<Game>,
    showing_demo: bool,
    pending_update_url: Option<String>,
    emu_updates: std::collections::HashMap<String, (bool, bool)>,
    active_emulator_pid: Option<u32>,
}

fn kill_process_tree(pid: u32) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = pid;
    }
}

fn set_crossfade_backdrop(win: &MainWindow, img: slint::Image) {
    let show_a = win.get_bg_show_a();
    if show_a {
        win.set_active_background_b(img);
        win.set_bg_show_a(false);
    } else {
        win.set_active_background_a(img);
        win.set_bg_show_a(true);
    }
}

fn format_clock_now() -> String {
    let raw = Local::now().format("%I:%M %p").to_string();
    raw.strip_prefix('0').unwrap_or(&raw).to_string()
}

fn format_last_played(ts: Option<i64>) -> String {
    let Some(ts) = ts else {
        return "Never played".to_string();
    };
    let diff = (Utc::now().timestamp() - ts).max(0);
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
    if secs == 0 {
        "0h total".to_string()
    } else if secs < 3600 {
        format!("{}m total", (secs / 60).max(1))
    } else {
        format!("{}h total", secs / 3600)
    }
}

fn game_to_item(game: &Game) -> GameItem {
    let rom_opt = (!game.rom_path.as_os_str().is_empty()).then_some(game.rom_path.as_path());
    let covers_dir = default_data_dir().join("covers");
    let (cover, bg_cover, has_cover) = artwork::load_or_generate_cover_and_bg(
        game.cover_path.as_deref(),
        rom_opt,
        Some(&covers_dir),
        &game.id,
        &game.title,
    );
    GameItem {
        id: game.id.clone().into(),
        title: game.title.clone().into(),
        console: game.console.display_name().into(),
        console_id: game.console.short_id().into(),
        cover,
        bg_cover,
        has_cover,
        last_played_text: format_last_played(game.last_played).into(),
        playtime_text: format_playtime(game.total_playtime_secs).into(),
        latest_update: game.latest_update.as_deref().unwrap_or("v1.0.0").into(),
        achievements_text: game
            .achievements_pct
            .map(|p| format!("{p}%"))
            .unwrap_or_else(|| "—".to_string())
            .into(),
        is_favorite: game.is_favorite,
        launch_args: game.launch_args.as_deref().unwrap_or("").into(),
        rom_path: game.rom_path.to_string_lossy().as_ref().into(),
    }
}

fn build_emulator_items(
    settings: &AppSettings,
    emu_updates: &std::collections::HashMap<String, (bool, bool)>,
) -> Vec<EmulatorItem> {
    settings
        .emulators
        .iter()
        .map(|emu| {
            let consoles = emu
                .consoles
                .iter()
                .map(|c| c.display_name())
                .collect::<Vec<_>>()
                .join(", ");
            let installed = emu
                .executable
                .as_ref()
                .is_some_and(|p| p.is_file());
            let exe_path = emu
                .executable
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let (update_available, is_latest) = emu_updates
                .get(&emu.id)
                .copied()
                .unwrap_or((false, false));
            EmulatorItem {
                id: emu.id.clone().into(),
                name: emu.name.clone().into(),
                consoles: consoles.into(),
                exe_path: exe_path.into(),
                installed,
                default_args: emu.default_args.join(" ").into(),
                is_experimental: emu.id == "kyty",
                can_download: emu_downloader::supports_download(&emu.id),
                update_available,
                is_latest,
            }
        })
        .collect()
}

fn filter_and_sort_games(
    games: &[Game],
    console_filter: &str,
    sort_mode: &str,
    search: &str,
) -> Vec<GameItem> {
    let query = search.trim().to_ascii_lowercase();
    let mut filtered: Vec<&Game> = games
        .iter()
        .filter(|g| {
            let console_ok = match console_filter {
                "all" | "" => true,
                "favorites" => g.is_favorite,
                id => g.console.short_id() == id,
            };
            let search_ok =
                query.is_empty() || g.title.to_ascii_lowercase().contains(&query);
            console_ok && search_ok
        })
        .collect();

    match sort_mode {
        "az" => filtered.sort_by_key(|a| a.title.to_lowercase()),
        "most_played" => filtered.sort_by_key(|a| std::cmp::Reverse(a.total_playtime_secs)),
        _ => filtered.sort_by(|a, b| {
            b.last_played
                .unwrap_or(0)
                .cmp(&a.last_played.unwrap_or(0))
                .then_with(|| b.is_favorite.cmp(&a.is_favorite))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        }),
    }

    filtered.into_iter().map(game_to_item).collect()
}

fn sync_ui_from_state(win: &MainWindow, state: &AppState) {
    let home_items: Vec<GameItem> = state.games.iter().take(12).map(game_to_item).collect();
    let selected_idx = win
        .get_home_selected_index()
        .clamp(0, home_items.len() as i32);
    win.set_home_selected_index(selected_idx);

    if let Some(item) = home_items.get(selected_idx as usize).or_else(|| home_items.first()) {
        set_crossfade_backdrop(win, item.bg_cover.clone());
    } else {
        set_crossfade_backdrop(win, slint::Image::default());
    }
    win.set_home_games(ModelRc::from(Rc::new(VecModel::from(home_items))));

    let c_filter = win.get_lib_console_filter().to_string();
    let s_mode = win.get_lib_sort_mode().to_string();
    let s_query = win.get_lib_search_query().to_string();
    let lib_items = filter_and_sort_games(&state.games, &c_filter, &s_mode, &s_query);
    win.set_library_games(ModelRc::from(Rc::new(VecModel::from(lib_items))));

    let emu_items = build_emulator_items(&state.settings, &state.emu_updates);
    win.set_emulators(ModelRc::from(Rc::new(VecModel::from(emu_items))));

    let folders: Vec<SharedString> = state
        .settings
        .game_folders
        .iter()
        .map(|p| p.to_string_lossy().as_ref().into())
        .collect();
    win.set_game_folders(ModelRc::from(Rc::new(VecModel::from(folders))));
}

fn detect_shadps4_psvr_required() -> bool {
    let mut candidates = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(&appdata).join("shadPS4").join("log").join("shad_log.txt"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(&local)
                .join("UniEmu")
                .join("emulators")
                .join("shadps4")
                .join("user")
                .join("log")
                .join("shad_log.txt"),
        );
    }
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(path) {
            if text.contains("PSVR Required: true") {
                return true;
            }
        }
    }
    false
}

fn spawn_library_scan(
    state_arc: Arc<Mutex<AppState>>,
    window_weak: slint::Weak<MainWindow>,
    folders: Vec<PathBuf>,
    db_path: PathBuf,
    _demo_if_empty: bool,
) {
    let weak_start = window_weak.clone();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = weak_start.upgrade() {
            win.set_scanning(true);
        }
    });

    thread::spawn(move || {
        let scanned = library::scan_folders(&folders);
        let db_games = LibraryDb::open(&db_path).and_then(|db| {
            let _ = db.prune_invalid_entries();
            if !scanned.is_empty() {
                let _ = db.upsert_scanned_games(&scanned);
            }
            db.list_games()
        });

        let loaded_games = db_games.unwrap_or_default();
        let showing_demo = false;

        if let Ok(mut st) = state_arc.lock() {
            st.games = loaded_games;
            st.showing_demo = showing_demo;
        }

        let state_for_ui = state_arc.clone();
        let weak_for_covers = window_weak.clone();
        let state_for_covers = state_arc.clone();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = window_weak.upgrade() else { return };
            win.set_scanning(false);
            if let Ok(st) = state_for_ui.lock() {
                sync_ui_from_state(&win, &st);
            }
        });

        // Fetch cover art in the background for any real games still missing local/embedded covers.
        if !showing_demo {
            let games_snapshot = state_for_covers
                .lock()
                .map(|st| st.games.clone())
                .unwrap_or_default();
            let covers_dir = default_data_dir().join("covers");
            let mut fetched_any = false;
            for game in games_snapshot.iter().take(24) {
                let rom_opt = (!game.rom_path.as_os_str().is_empty()).then_some(game.rom_path.as_path());
                let already_has_local = artwork::resolve_cover_file(
                    game.cover_path.as_deref(),
                    rom_opt,
                    Some(&covers_dir),
                    &game.id,
                )
                .is_some();
                if !already_has_local
                    && !cover_fetcher::should_skip_online_lookup(&game.title, &game.rom_path)
                    && cover_fetcher::fetch_cover_for_game(
                        &game.title,
                        &game.rom_path,
                        &game.id,
                        &covers_dir,
                    )
                    .is_some()
                {
                    fetched_any = true;
                }
            }
            if fetched_any {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak_for_covers.upgrade() {
                        if let Ok(st) = state_for_covers.lock() {
                            sync_ui_from_state(&win, &st);
                        }
                    }
                });
            }
        }
    });
}

fn spawn_emulator_update_check(
    state_arc: Arc<Mutex<AppState>>,
    window_weak: slint::Weak<MainWindow>,
) {
    thread::spawn(move || {
        let installed_ids: Vec<String> = {
            let Ok(st) = state_arc.lock() else { return };
            st.settings
                .emulators
                .iter()
                .filter(|e| {
                    emu_downloader::supports_download(&e.id)
                        && e.executable.as_ref().is_some_and(|p| p.is_file())
                })
                .map(|e| e.id.clone())
                .collect()
        };
        if installed_ids.is_empty() {
            return;
        }
        let mut results = std::collections::HashMap::new();
        for id in installed_ids {
            let Some((repo, _)) = emu_downloader::release_source(&id) else {
                continue;
            };
            let installed_ver =
                emu_downloader::read_installed_version(&default_data_dir().join("emulators").join(&id));
            if let Some(latest_tag) = emu_downloader::fetch_latest_tag(repo) {
                let update_avail = installed_ver.as_deref() != Some(latest_tag.as_str());
                results.insert(id, (update_avail, !update_avail));
            }
        }
        if results.is_empty() {
            return;
        }
        if let Ok(mut st) = state_arc.lock() {
            st.emu_updates.extend(results);
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = window_weak.upgrade() {
                if let Ok(st) = state_arc.lock() {
                    sync_ui_from_state(&win, &st);
                }
            }
        });
    });
}

fn spawn_update_check(
    state_arc: Arc<Mutex<AppState>>,
    window_weak: slint::Weak<MainWindow>,
    user_initiated: bool,
) {
    if user_initiated {
        if let Some(win) = window_weak.upgrade() {
            win.set_update_busy(true);
            win.set_update_status("Checking GitHub Releases...".into());
        }
    }
    thread::spawn(move || {
        let res = updater::check_latest_release();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = window_weak.upgrade() else { return };
            win.set_update_busy(false);
            match res {
                Ok(Some(info)) => {
                    if let Ok(mut st) = state_arc.lock() {
                        st.pending_update_url = info.download_url.clone();
                    }
                    win.set_update_latest_tag(info.latest_tag.clone().into());
                    win.set_update_available(true);
                    win.set_update_status(
                        format!(
                            "UniEmu {} is available (you have v{}).",
                            info.latest_tag,
                            updater::APP_VERSION
                        )
                        .into(),
                    );
                    show_timed_toast(
                        window_weak,
                        format!("Update available: {}", info.latest_tag),
                    );
                }
                Ok(None) => {
                    win.set_update_available(false);
                    win.set_update_status(
                        format!("You're on the latest release (v{}).", updater::APP_VERSION).into(),
                    );
                    if user_initiated {
                        show_timed_toast(window_weak, "UniEmu is up to date".to_string());
                    }
                }
                Err(err) => {
                    win.set_update_status(
                        format!("Could not check updates ({err}).").into(),
                    );
                    if user_initiated {
                        show_timed_toast(window_weak, "Update check failed".to_string());
                    }
                }
            }
        });
    });
}

fn show_timed_toast(window_weak: slint::Weak<MainWindow>, msg: String) {
    if let Some(win) = window_weak.upgrade() {
        win.set_toast_message(msg.into());
        Timer::single_shot(Duration::from_secs(3), move || {
            if let Some(w) = window_weak.upgrade() {
                w.set_toast_message("".into());
            }
        });
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let data_dir = default_data_dir();
    emu_downloader::cleanup_broken_homebrew(&data_dir.join("homebrew"));
    let settings_path = data_dir.join("settings.json");
    let db_path = data_dir.join("library.sqlite");

    let app_settings = AppSettings::load_or_default(&settings_path).unwrap_or_default();
    let controller_enabled = Arc::new(AtomicBool::new(app_settings.controller.enabled));
    let deadzone = app_settings.controller.deadzone;
    let sound_player = sound::UiSoundPlayer::new(app_settings.ui_sounds);

    let state = Arc::new(Mutex::new(AppState {
        settings: app_settings.clone(),
        settings_path,
        db_path: db_path.clone(),
        games: Vec::new(),
        showing_demo: false,
        pending_update_url: None,
        emu_updates: std::collections::HashMap::new(),
        active_emulator_pid: None,
    }));

    let window = MainWindow::new()?;
    window.set_app_version(updater::APP_VERSION.into());
    window.set_ui_sounds_enabled(app_settings.ui_sounds);
    window.set_clock_text(format_clock_now().into());

    if let Ok(st) = state.lock() {
        sync_ui_from_state(&window, &st);
    }

    // Background scan on startup (loads real SQLite library + scans configured folders)
    spawn_library_scan(
        state.clone(),
        window.as_weak(),
        app_settings.game_folders.clone(),
        db_path,
        true,
    );

    // Start gilrs gamepad listener
    gamepad::spawn_gamepad_listener(window.as_weak(), controller_enabled, deadzone);

    // Collect CPU, RAM, GPU, and Vulkan diagnostics in the background
    {
        let weak = window.as_weak();
        thread::spawn(move || {
            let diag = sysdiag::SystemDiagnostics::collect();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    win.set_diag_cpu(diag.cpu_model.into());
                    win.set_diag_ram(diag.ram_label.into());
                    win.set_diag_ram_ok(diag.ram_ok);
                    win.set_diag_gpu(diag.gpu_name.into());
                    win.set_diag_vulkan(diag.vulkan_available);
                }
            });
        });
    }

    // Check GitHub Releases for a newer UniEmu version and installed emulator updates
    spawn_update_check(state.clone(), window.as_weak(), false);
    spawn_emulator_update_check(state.clone(), window.as_weak());

    // Home game selection updates blurred background with smooth crossfade
    {
        let weak = window.as_weak();
        let snd = sound_player.clone();
        window.on_select_home_game(move |idx| {
            let Some(win) = weak.upgrade() else { return };
            win.set_home_selected_index(idx);
            let games = win.get_home_games();
            if let Ok(i) = usize::try_from(idx) {
                if let Some(item) = games.row_data(i) {
                    set_crossfade_backdrop(&win, item.bg_cover);
                }
            }
            snd.play_move();
        });
    }

    // Procedural UI sound callbacks & toggle
    {
        let snd = sound_player.clone();
        window.on_play_sound_move(move || snd.play_move());
    }
    {
        let snd = sound_player.clone();
        window.on_play_sound_confirm(move || snd.play_confirm());
    }
    {
        let snd = sound_player.clone();
        window.on_play_sound_back(move || snd.play_back());
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        let snd = sound_player.clone();
        window.on_toggle_ui_sounds(move || {
            let Ok(mut st) = state_arc.lock() else { return };
            st.settings.ui_sounds = !st.settings.ui_sounds;
            let enabled = st.settings.ui_sounds;
            let _ = st.settings.save(&st.settings_path);
            snd.set_enabled(enabled);
            if enabled {
                snd.play_confirm();
            }
            if let Some(win) = weak.upgrade() {
                win.set_ui_sounds_enabled(enabled);
            }
            show_timed_toast(
                weak.clone(),
                if enabled {
                    "UI sound effects enabled".to_string()
                } else {
                    "UI sound effects muted".to_string()
                },
            );
        });
    }

    // Navigation callbacks
    {
        let weak = window.as_weak();
        window.on_navigate(move |screen| {
            if let Some(win) = weak.upgrade() {
                win.set_active_screen(screen);
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_open_library(move || {
            if let Some(win) = weak.upgrade() {
                win.set_active_screen(ActiveScreen::Library);
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_open_search(move || {
            if let Some(win) = weak.upgrade() {
                win.set_active_screen(ActiveScreen::Library);
            }
        });
    }
    {
        let weak = window.as_weak();
        let last_toggle = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let fs_state = Arc::new(AtomicBool::new(false));
        let was_maximized = Arc::new(AtomicBool::new(false));
        window.on_toggle_fullscreen(move || {
            if let Ok(mut last) = last_toggle.lock() {
                if last.elapsed() < Duration::from_millis(450) {
                    return;
                }
                *last = Instant::now();
            }
            if let Some(win) = weak.upgrade() {
                let target_fs = !fs_state.load(std::sync::atomic::Ordering::Relaxed);
                fs_state.store(target_fs, std::sync::atomic::Ordering::Relaxed);
                if target_fs {
                    let max_now = win.window().is_maximized();
                    was_maximized.store(max_now, std::sync::atomic::Ordering::Relaxed);
                    if max_now {
                        win.window().set_maximized(false);
                        let w_fs = weak.clone();
                        slint::Timer::single_shot(Duration::from_millis(60), move || {
                            if let Some(w) = w_fs.upgrade() {
                                w.window().set_fullscreen(true);
                            }
                        });
                    } else {
                        win.window().set_fullscreen(true);
                    }
                } else {
                    win.window().set_fullscreen(false);
                    if was_maximized.load(std::sync::atomic::Ordering::Relaxed) {
                        let w_max = weak.clone();
                        slint::Timer::single_shot(Duration::from_millis(60), move || {
                            if let Some(w) = w_max.upgrade() {
                                w.window().set_maximized(true);
                            }
                        });
                    }
                }
                show_timed_toast(
                    weak.clone(),
                    if target_fs {
                        "Fullscreen mode".to_string()
                    } else {
                        "Windowed mode".to_string()
                    },
                );
            }
        });
    }

    // Play game callback
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_play_game_by_id(move |id| {
            let id_str = id.to_string();
            let (game_opt, registry, db_path, showing_demo) = {
                let Ok(st) = state_arc.lock() else { return };
                (
                    st.games.iter().find(|g| g.id == id_str).cloned(),
                    st.settings.build_registry(),
                    st.db_path.clone(),
                    st.showing_demo,
                )
            };

            let Some(game) = game_opt else { return };

            if showing_demo || game.rom_path.as_os_str().is_empty() {
                if let Some(win) = weak.upgrade() {
                    win.set_error_can_extract_pkg(false);
                    win.set_error_dialog_title("Demo Game Entry".into());
                    win.set_error_dialog_message(
                        format!(
                            "\"{}\" is a demo preview. Add a game folder and configure your {} emulator in Emulators & Folders to launch real games.",
                            game.title, game.console
                        )
                        .into(),
                    );
                    win.set_error_dialog_open(true);
                }
                return;
            }

            if game.console == emu_core::Console::Ps4
                && game
                    .rom_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("pkg"))
            {
                if let Some(win) = weak.upgrade() {
                    win.set_pkg_extract_game_id(game.id.clone().into());
                    win.set_error_can_extract_pkg(true);
                    win.set_error_dialog_title("Unpacked PS4 Folder Required".into());
                    win.set_error_dialog_message(
                        "shadPS4 v0.21+ only boots unpacked PS4 game folders (eboot.bin / .elf), not raw .pkg files.\n\nClick \"Extract .pkg...\" below to unpack it with a passcode right inside UniEmu."
                            .into(),
                    );
                    win.set_error_dialog_open(true);
                }
                return;
            }

            let config = LaunchConfig::from_args_str(game.launch_args.as_deref());
            match registry.launch_game(&game, &config) {
                Ok(mut child) => {
                    let child_pid = child.id();
                    if let Ok(mut st) = state_arc.lock() {
                        st.active_emulator_pid = Some(child_pid);
                    }
                    if let Some(win) = weak.upgrade() {
                        win.set_game_running(true);
                    }
                    show_timed_toast(weak.clone(), format!("Launching {}...", game.title));
                    let state_bg = state_arc.clone();
                    let weak_bg = weak.clone();
                    let gid = game.id.clone();
                    let game_console = game.console;

                    thread::spawn(move || {
                        let started = Instant::now();
                        if let Ok(db) = LibraryDb::open(&db_path) {
                            let _ = db.record_launch(&gid);
                        }
                        let _ = child.wait();
                        let exit_status = child.try_wait().ok().flatten();
                        kill_process_tree(child_pid);
                        if let Ok(mut st) = state_bg.lock() {
                            if st.active_emulator_pid == Some(child_pid) {
                                st.active_emulator_pid = None;
                            }
                        }
                        let elapsed = started.elapsed().as_secs();
                        if let Ok(db) = LibraryDb::open(&db_path) {
                            if elapsed > 0 {
                                let _ = db.add_playtime(&gid, elapsed);
                            }
                            if let Ok(updated) = db.list_games() {
                                if let Ok(mut st) = state_bg.lock() {
                                    st.games = updated;
                                }
                            }
                        }
                        let crashed = elapsed < 4
                            && exit_status.is_some_and(|s| !s.success());
                        let psvr_required = crashed
                            && game_console == emu_core::Console::Ps4
                            && detect_shadps4_psvr_required();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = weak_bg.upgrade() {
                                win.set_game_running(false);
                                if let Ok(st) = state_bg.lock() {
                                    sync_ui_from_state(&win, &st);
                                }
                                if psvr_required {
                                    win.set_error_can_extract_pkg(false);
                                    win.set_error_dialog_title("PSVR Required".into());
                                    win.set_error_dialog_message(
                                        "This PS4 game requires PlayStation VR (PSVR Required: true), which shadPS4 does not support yet.\n\nTry a standard non-VR PS4 game or homebrew."
                                            .into(),
                                    );
                                    win.set_error_dialog_open(true);
                                } else if crashed {
                                    show_timed_toast(
                                        weak_bg.clone(),
                                        "Emulator exited with an error — check game format or emulator settings".to_string(),
                                    );
                                }
                            }
                        });
                    });
                }
                Err(err) => {
                    if let Some(win) = weak.upgrade() {
                        win.set_error_can_extract_pkg(false);
                        let title = match err {
                            CoreError::ExecutableNotConfigured { .. }
                            | CoreError::EmulatorNotFound { .. } => "Emulator Not Found",
                            _ => "Launch Error",
                        };
                        win.set_error_dialog_title(title.into());
                        win.set_error_dialog_message(err.to_string().into());
                        win.set_error_dialog_open(true);
                    }
                }
            }
        });
    }

    {
        let weak = window.as_weak();
        window.on_edit_shadps4_keys(move || {
            #[cfg(target_os = "windows")]
            {
                if let Ok(appdata) = std::env::var("APPDATA") {
                    let ini = PathBuf::from(appdata)
                        .join("shadPS4")
                        .join("input_config")
                        .join("default.ini");
                    if ini.is_file() {
                        let _ = std::process::Command::new("notepad").arg(&ini).spawn();
                        return;
                    }
                }
            }
            show_timed_toast(
                weak.clone(),
                "Launch shadPS4 once to generate input_config/default.ini".to_string(),
            );
        });
    }

    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_stop_running_game(move || {
            let pid_opt = state_arc
                .lock()
                .ok()
                .and_then(|mut st| st.active_emulator_pid.take());
            if let Some(pid) = pid_opt {
                kill_process_tree(pid);
            }
            if let Some(win) = weak.upgrade() {
                win.set_game_running(false);
            }
            show_timed_toast(weak.clone(), "Stopped running game".to_string());
        });
    }
    {
        let _weak = window.as_weak();
        let state_arc = state.clone();
        window.on_open_save_folder(move |id| {
            let id_str = id.to_string();
            let game_opt = state_arc
                .lock()
                .ok()
                .and_then(|st| st.games.iter().find(|g| g.id == id_str).cloned());
            let Some(game) = game_opt else { return };

            #[cfg(target_os = "windows")]
            {
                let mut target = game
                    .rom_path
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf();
                if game.console == emu_core::Console::Ps4 {
                    if let Ok(appdata) = std::env::var("APPDATA") {
                        let shad_home = PathBuf::from(appdata).join("shadPS4").join("home");
                        if shad_home.is_dir() {
                            target = shad_home;
                        }
                    }
                }
                let _ = std::process::Command::new("explorer").arg(&target).spawn();
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = (game, &_weak);
            }
        });
    }

    {
        let weak = window.as_weak();
        window.on_open_archive_extract(move || {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Select Game Archive (.rar, .7z, .zip)")
                .add_filter("Archives", &["rar", "7z", "zip"])
                .pick_file()
            else {
                return;
            };
            if let Some(win) = weak.upgrade() {
                win.set_archive_extract_path(path.to_string_lossy().as_ref().into());
                win.set_archive_extract_password("".into());
                win.set_archive_extract_status("".into());
                win.set_archive_extract_busy(false);
                win.set_archive_extract_open(true);
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_start_archive_extract(move |apath, pass| {
            let archive_path = PathBuf::from(apath.as_str());
            let pass_str = pass.to_string();
            if let Some(win) = weak.upgrade() {
                win.set_archive_extract_busy(true);
                win.set_archive_extract_status("Starting extraction...".into());
            }
            let weak_bg = weak.clone();
            let state_bg = state_arc.clone();
            thread::spawn(move || {
                let res = pkg_extractor::extract_archive_with_password(
                    &archive_path,
                    &pass_str,
                    |status| {
                        let w = weak_bg.clone();
                        let s = status.to_string();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w.upgrade() {
                                win.set_archive_extract_status(s.into());
                            }
                        });
                    },
                );
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(win) = weak_bg.upgrade() else { return };
                    win.set_archive_extract_busy(false);
                    match res {
                        Ok(out_dir) => {
                            win.set_archive_extract_open(false);
                            let (folders, db_path) = {
                                let Ok(mut st) = state_bg.lock() else { return };
                                if !st.settings.game_folders.contains(&out_dir)
                                    && archive_path
                                        .parent()
                                        .is_none_or(|p| !st.settings.game_folders.contains(&p.to_path_buf()))
                                {
                                    st.settings.game_folders.push(out_dir);
                                    let _ = st.settings.save(&st.settings_path);
                                }
                                (st.settings.game_folders.clone(), st.db_path.clone())
                            };
                            spawn_library_scan(state_bg, weak_bg.clone(), folders, db_path, false);
                            show_timed_toast(
                                weak_bg,
                                "Archive extracted! Scanning for games...".to_string(),
                            );
                        }
                        Err(err) => {
                            win.set_archive_extract_status(err.into());
                        }
                    }
                });
            });
        });
    }

    // Open / run PS4 .pkg passcode extractor
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_open_pkg_extract(move |id| {
            let id_str = id.to_string();
            let Ok(st) = state_arc.lock() else { return };
            if let Some(game) = st.games.iter().find(|g| g.id == id_str) {
                if let Some(win) = weak.upgrade() {
                    win.set_pkg_extract_game_id(game.id.clone().into());
                    win.set_pkg_extract_title(game.title.clone().into());
                    win.set_pkg_extract_path(game.rom_path.to_string_lossy().as_ref().into());
                    win.set_pkg_extract_passcode(pkg_extractor::DEFAULT_FPKG_PASSCODE.into());
                    win.set_pkg_extract_status("".into());
                    win.set_pkg_extract_busy(false);
                    win.set_pkg_extract_open(true);
                }
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_start_pkg_extract(move |id, passcode| {
            let id_str = id.to_string();
            let pass_str = passcode.to_string();
            let pkg_path = {
                let Ok(st) = state_arc.lock() else { return };
                let Some(game) = st.games.iter().find(|g| g.id == id_str) else {
                    return;
                };
                game.rom_path.clone()
            };

            let tools_dir = default_data_dir().join("tools");
            if let Some(win) = weak.upgrade() {
                win.set_pkg_extract_busy(true);
                win.set_pkg_extract_status("Preparing PkgTool...".into());
            }

            let weak_bg = weak.clone();
            let state_bg = state_arc.clone();
            thread::spawn(move || {
                let res = pkg_extractor::extract_pkg_with_passcode(
                    &pkg_path,
                    &pass_str,
                    &tools_dir,
                    |status| {
                        let w = weak_bg.clone();
                        let s = status.to_string();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w.upgrade() {
                                win.set_pkg_extract_status(s.into());
                            }
                        });
                    },
                );

                let _ = slint::invoke_from_event_loop(move || {
                    let Some(win) = weak_bg.upgrade() else { return };
                    win.set_pkg_extract_busy(false);
                    match res {
                        Ok(out_dir) => {
                            win.set_pkg_extract_open(false);
                            let (folders, db_path) = {
                                let Ok(mut st) = state_bg.lock() else { return };
                                if !st.settings.game_folders.contains(&out_dir)
                                    && pkg_path
                                        .parent()
                                        .is_none_or(|p| !st.settings.game_folders.contains(&p.to_path_buf()))
                                {
                                    st.settings.game_folders.push(out_dir);
                                    let _ = st.settings.save(&st.settings_path);
                                }
                                (st.settings.game_folders.clone(), st.db_path.clone())
                            };
                            spawn_library_scan(state_bg, weak_bg.clone(), folders, db_path, false);
                            show_timed_toast(
                                weak_bg,
                                "Extracted .pkg! Scanning unpacked game folder...".to_string(),
                            );
                        }
                        Err(err) => {
                            win.set_pkg_extract_status(err.into());
                        }
                    }
                });
            });
        });
    }

    // Open game options overlay
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_open_game_options(move |id| {
            let id_str = id.to_string();
            let Ok(st) = state_arc.lock() else { return };
            if let Some(game) = st.games.iter().find(|g| g.id == id_str) {
                if let Some(win) = weak.upgrade() {
                    let item = game_to_item(game);
                    win.set_options_args_draft(item.launch_args.clone());
                    win.set_options_game(item);
                    win.set_options_open(true);
                }
            }
        });
    }

    // Launch an emulator directly (without a game)
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_launch_emulator(move |emu_id| {
            let id_str = emu_id.to_string();
            let (emu_name, exe_opt) = {
                let Ok(st) = state_arc.lock() else { return };
                match st.settings.emulators.iter().find(|e| e.id == id_str) {
                    Some(e) => (e.name.clone(), e.executable.clone()),
                    None => return,
                }
            };
            let Some(exe) = exe_opt.filter(|p| p.is_file()) else {
                show_timed_toast(weak.clone(), format!("{emu_name} executable not found"));
                return;
            };
            let mut cmd = std::process::Command::new(&exe);
            if id_str == "shadps4" {
                cmd.arg("-b");
            }
            if let Some(parent) = exe.parent() {
                cmd.current_dir(parent);
            }
            match cmd.spawn() {
                Ok(_) => show_timed_toast(weak.clone(), format!("Opening {emu_name}...")),
                Err(err) => show_timed_toast(weak.clone(), format!("Failed to open {emu_name}: {err}")),
            }
        });
    }

    // Browse emulator executable
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_browse_emulator(move |emu_id| {
            let dialog = rfd::FileDialog::new().set_title("Select Emulator Executable");
            #[cfg(target_os = "windows")]
            let dialog = dialog.add_filter("Windows Executable", &["exe"]);
            let picked = dialog.pick_file();
            let Some(path) = picked else { return };

            #[cfg(target_os = "windows")]
            if !path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            {
                show_timed_toast(
                    weak.clone(),
                    "Please select the emulator .exe file (not a game .pkg/.iso)".to_string(),
                );
                return;
            }

            let Ok(mut st) = state_arc.lock() else { return };
            st.settings.set_emulator_path(emu_id.as_str(), Some(path));
            let _ = st.settings.save(&st.settings_path);
            if let Some(win) = weak.upgrade() {
                sync_ui_from_state(&win, &st);
            }
            show_timed_toast(weak.clone(), "Emulator path saved".to_string());
        });
    }

    // Save / Reset per-emulator default CLI arguments
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_download_emulator(move |emu_id| {
            let id_str = emu_id.to_string();
            let Some((repo, fallback_url)) = emu_downloader::release_source(&id_str) else {
                return;
            };
            let dest_dir = default_data_dir().join("emulators").join(&id_str);
            if let Some(win) = weak.upgrade() {
                win.set_downloading_emu_id(id_str.clone().into());
                win.set_download_progress(0);
                win.set_download_status("Fetching release...".into());
            }

            let weak_bg = weak.clone();
            let state_bg = state_arc.clone();
            thread::spawn(move || {
                let res = emu_downloader::download_and_extract_windows(&id_str, repo, &dest_dir, |pct, status| {
                    let w = weak_bg.clone();
                    let s = status.to_string();
                    let p = i32::from(pct);
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w.upgrade() {
                            win.set_download_progress(p);
                            win.set_download_status(s.into());
                        }
                    });
                });

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak_bg.upgrade() {
                        win.set_downloading_emu_id("".into());
                        win.set_download_progress(0);
                        win.set_download_status("".into());
                    }
                    match res {
                        Ok(exe_path) => {
                            if let Ok(mut st) = state_bg.lock() {
                                st.settings.set_emulator_path(&id_str, Some(exe_path));
                                st.emu_updates.insert(id_str.clone(), (false, true));
                                let _ = st.settings.save(&st.settings_path);
                                if let Some(win) = weak_bg.upgrade() {
                                    sync_ui_from_state(&win, &st);
                                }
                            }
                            show_timed_toast(weak_bg, "Emulator downloaded and ready".to_string());
                        }
                        Err(_) => {
                            emu_downloader::open_releases_page(fallback_url);
                            show_timed_toast(
                                weak_bg,
                                "Opened official releases page (auto-download unavailable)".to_string(),
                            );
                        }
                    }
                });
            });
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_save_emulator_args(move |emu_id, raw_args| {
            let Ok(mut st) = state_arc.lock() else { return };
            st.settings.set_emulator_args(emu_id.as_str(), raw_args.as_str());
            let _ = st.settings.save(&st.settings_path);
            if let Some(win) = weak.upgrade() {
                sync_ui_from_state(&win, &st);
            }
            show_timed_toast(weak.clone(), "Emulator launch args saved".to_string());
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_apply_emulator_preset(move |emu_id| {
            let Ok(mut st) = state_arc.lock() else { return };
            if st.settings.apply_emulator_preset(emu_id.as_str()) {
                let _ = st.settings.save(&st.settings_path);
                if let Some(win) = weak.upgrade() {
                    sync_ui_from_state(&win, &st);
                }
                show_timed_toast(weak.clone(), "Recommended preset applied".to_string());
            }
        });
    }

    // Add / Remove / Rescan game folders
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_add_game_folder(move || {
            let Some(folder) = rfd::FileDialog::new()
                .set_title("Select Game Folder")
                .pick_folder()
            else {
                return;
            };

            let (folders, db_path, demo_if_empty) = {
                let Ok(mut st) = state_arc.lock() else { return };
                if !st.settings.game_folders.contains(&folder) {
                    st.settings.game_folders.push(folder);
                }
                let _ = st.settings.save(&st.settings_path);
                if let Some(win) = weak.upgrade() {
                    sync_ui_from_state(&win, &st);
                }
                (
                    st.settings.game_folders.clone(),
                    st.db_path.clone(),
                    true,
                )
            };

            spawn_library_scan(state_arc.clone(), weak.clone(), folders, db_path, demo_if_empty);
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_remove_game_folder(move |folder_str| {
            let Ok(mut st) = state_arc.lock() else { return };
            let target = std::path::Path::new(folder_str.as_str());
            st.settings.game_folders.retain(|f| f != target);
            let _ = st.settings.save(&st.settings_path);
            if let Some(win) = weak.upgrade() {
                sync_ui_from_state(&win, &st);
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_rescan_folders(move || {
            let (folders, db_path, demo_if_empty) = {
                let Ok(st) = state_arc.lock() else { return };
                (
                    st.settings.game_folders.clone(),
                    st.db_path.clone(),
                    true,
                )
            };
            spawn_library_scan(state_arc.clone(), weak.clone(), folders, db_path, demo_if_empty);
        });
    }

    // Library filter / sort / search
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_library_filter_changed(move |console_f, sort_m, query| {
            let Ok(st) = state_arc.lock() else { return };
            if let Some(win) = weak.upgrade() {
                let items = filter_and_sort_games(
                    &st.games,
                    console_f.as_str(),
                    sort_m.as_str(),
                    query.as_str(),
                );
                win.set_library_games(ModelRc::from(Rc::new(VecModel::from(items))));
            }
        });
    }

    // Game options: Favorite, Launch Args, Change Cover, Remove
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_toggle_favorite(move |id| {
            let id_str = id.to_string();
            let Ok(mut st) = state_arc.lock() else { return };
            let db_path = st.db_path.clone();
            let showing_demo = st.showing_demo;
            if let Some(g) = st.games.iter_mut().find(|g| g.id == id_str) {
                g.is_favorite = !g.is_favorite;
                let fav = g.is_favorite;
                if !showing_demo {
                    if let Ok(db) = LibraryDb::open(&db_path) {
                        let _ = db.set_favorite(&id_str, fav);
                    }
                }
                let updated_item = game_to_item(g);
                if let Some(win) = weak.upgrade() {
                    win.set_options_game(updated_item);
                    sync_ui_from_state(&win, &st);
                }
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_refresh_cover(move |id| {
            let id_str = id.to_string();
            let covers_dir = default_data_dir().join("covers");
            artwork::clear_cached_cover(&covers_dir, &id_str);

            let Ok(mut st) = state_arc.lock() else { return };
            let db_path = st.db_path.clone();
            let showing_demo = st.showing_demo;
            if let Some(g) = st.games.iter_mut().find(|g| g.id == id_str) {
                g.cover_path = None;
                if !showing_demo {
                    if let Ok(db) = LibraryDb::open(&db_path) {
                        let _ = db.set_cover_path(&id_str, None);
                    }
                }
                let updated_item = game_to_item(g);
                if let Some(win) = weak.upgrade() {
                    win.set_options_game(updated_item);
                    sync_ui_from_state(&win, &st);
                }
            }
            show_timed_toast(weak.clone(), "Cached cover art cleared".to_string());
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_save_launch_args(move |id, args| {
            let id_str = id.to_string();
            let args_opt = (!args.trim().is_empty()).then(|| args.trim().to_string());
            let Ok(mut st) = state_arc.lock() else { return };
            let db_path = st.db_path.clone();
            let showing_demo = st.showing_demo;
            if let Some(g) = st.games.iter_mut().find(|g| g.id == id_str) {
                g.launch_args = args_opt.clone();
                if !showing_demo {
                    if let Ok(db) = LibraryDb::open(&db_path) {
                        let _ = db.set_launch_args(&id_str, args_opt.as_deref());
                    }
                }
                let updated_item = game_to_item(g);
                if let Some(win) = weak.upgrade() {
                    win.set_options_game(updated_item);
                    sync_ui_from_state(&win, &st);
                }
            }
            show_timed_toast(weak.clone(), "Launch arguments saved".to_string());
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_change_cover(move |id| {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Select Cover Image")
                .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            else {
                return;
            };

            let id_str = id.to_string();
            let Ok(mut st) = state_arc.lock() else { return };
            let db_path = st.db_path.clone();
            let showing_demo = st.showing_demo;
            if let Some(g) = st.games.iter_mut().find(|g| g.id == id_str) {
                g.cover_path = Some(path.clone());
                if !showing_demo {
                    if let Ok(db) = LibraryDb::open(&db_path) {
                        let _ = db.set_cover_path(&id_str, Some(&path));
                    }
                }
                let updated_item = game_to_item(g);
                if let Some(win) = weak.upgrade() {
                    win.set_options_game(updated_item);
                    sync_ui_from_state(&win, &st);
                }
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_refresh_cover(move |id| {
            let id_str = id.to_string();
            let covers_dir = default_data_dir().join("covers");
            artwork::clear_cached_cover(&covers_dir, &id_str);

            let Ok(mut st) = state_arc.lock() else { return };
            let db_path = st.db_path.clone();
            let showing_demo = st.showing_demo;
            if let Some(g) = st.games.iter_mut().find(|g| g.id == id_str) {
                g.cover_path = None;
                if !showing_demo {
                    if let Ok(db) = LibraryDb::open(&db_path) {
                        let _ = db.set_cover_path(&id_str, None);
                    }
                }
                let updated_item = game_to_item(g);
                if let Some(win) = weak.upgrade() {
                    win.set_options_game(updated_item);
                    sync_ui_from_state(&win, &st);
                }
            }
            show_timed_toast(weak.clone(), "Cached cover art cleared".to_string());
        });
    }
    {
        window.on_open_url(move |url| {
            updater::open_external_url(url.as_str());
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_check_for_updates(move || {
            spawn_update_check(state_arc.clone(), weak.clone(), true);
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_install_update(move || {
            let url_opt = state_arc
                .lock()
                .ok()
                .and_then(|st| st.pending_update_url.clone());
            let Some(url) = url_opt else {
                updater::open_external_url(updater::RELEASES_URL);
                return;
            };
            if let Some(win) = weak.upgrade() {
                win.set_update_busy(true);
                win.set_update_progress(0);
                win.set_update_status("Downloading UniEmu-Setup.exe (0%)...".into());
            }
            let weak_bg = weak.clone();
            thread::spawn(move || {
                let weak_prog = weak_bg.clone();
                let res = updater::download_and_launch_installer_with_progress(&url, |pct, msg| {
                    let w = weak_prog.clone();
                    let s = msg.to_string();
                    let p = i32::from(pct);
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w.upgrade() {
                            win.set_update_progress(p);
                            win.set_update_status(s.into());
                        }
                    });
                });
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak_bg.upgrade() {
                        win.set_update_busy(false);
                        win.set_update_progress(0);
                        match res {
                            Ok(_) => {
                                win.set_update_status("Installer launched!".into());
                                std::process::exit(0);
                            }
                            Err(_) => {
                                win.set_update_status(
                                    "Opened GitHub Releases page to download manually.".into(),
                                );
                                updater::open_external_url(updater::RELEASES_URL);
                            }
                        }
                    }
                });
            });
        });
    }
    {
        let weak = window.as_weak();
        window.on_open_data_folder(move || {
            let data_dir = default_data_dir();
            let _ = std::fs::create_dir_all(&data_dir);
            #[cfg(target_os = "windows")]
            let res = std::process::Command::new("explorer").arg(&data_dir).spawn();
            #[cfg(target_os = "macos")]
            let res = std::process::Command::new("open").arg(&data_dir).spawn();
            #[cfg(all(unix, not(target_os = "macos")))]
            let res = std::process::Command::new("xdg-open").arg(&data_dir).spawn();

            match res {
                Ok(_) => show_timed_toast(weak.clone(), "Opened app data folder".to_string()),
                Err(_) => show_timed_toast(weak.clone(), "Could not open app data folder".to_string()),
            }
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_reset_app_data(move || {
            let data_dir = default_data_dir();
            let _ = std::fs::remove_dir_all(&data_dir);
            let _ = std::fs::create_dir_all(&data_dir);

            let Ok(mut st) = state_arc.lock() else { return };
            st.settings = AppSettings::default();
            st.games.clear();
            st.showing_demo = false;
            let _ = st.settings.save(&st.settings_path);
            let _ = LibraryDb::open(&st.db_path);
            if let Some(win) = weak.upgrade() {
                sync_ui_from_state(&win, &st);
            }
            show_timed_toast(
                weak.clone(),
                "App data reset (your game folders were kept)".to_string(),
            );
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_clear_all_games(move || {
            let Ok(mut st) = state_arc.lock() else { return };
            if let Ok(db) = LibraryDb::open(&st.db_path) {
                let _ = db.clear_all_games();
            }
            st.games.clear();
            st.showing_demo = false;
            if let Some(win) = weak.upgrade() {
                sync_ui_from_state(&win, &st);
            }
            show_timed_toast(weak.clone(), "All games cleared from library".to_string());
        });
    }
    {
        let weak = window.as_weak();
        let state_arc = state.clone();
        window.on_remove_game(move |id| {
            let id_str = id.to_string();
            let Ok(mut st) = state_arc.lock() else { return };
            if !st.showing_demo {
                if let Ok(db) = LibraryDb::open(&st.db_path) {
                    let _ = db.remove_game(&id_str);
                    if let Ok(updated) = db.list_games() {
                        st.games = updated;
                    } else {
                        st.games.retain(|g| g.id != id_str);
                    }
                } else {
                    st.games.retain(|g| g.id != id_str);
                }
            } else {
                st.games.retain(|g| g.id != id_str);
            }
            if let Some(win) = weak.upgrade() {
                win.set_options_open(false);
                sync_ui_from_state(&win, &st);
            }
            show_timed_toast(weak.clone(), "Removed from library".to_string());
        });
    }

    {
        let weak = window.as_weak();
        window.on_show_toast(move |msg| {
            show_timed_toast(weak.clone(), msg.to_string());
        });
    }

    // Live clock timer (updates every 20 seconds)
    let clock_timer = Timer::default();
    let weak = window.as_weak();
    clock_timer.start(TimerMode::Repeated, Duration::from_secs(20), move || {
        if let Some(win) = weak.upgrade() {
            win.set_clock_text(format_clock_now().into());
        }
    });

    let res = window.run();
    if let Ok(mut st) = state.lock() {
        if let Some(pid) = st.active_emulator_pid.take() {
            kill_process_tree(pid);
        }
    }
    res
}
