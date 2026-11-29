use crate::MainWindow;
use gilrs::{Axis, Button, EventType, Gilrs};
use slint::Weak;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavDir {
    Left,
    Right,
    Up,
    Down,
}

/// Spawns a background polling thread for `gilrs` gamepad input and connection status.
pub fn spawn_gamepad_listener(
    window_weak: Weak<MainWindow>,
    enabled: Arc<AtomicBool>,
    deadzone: f32,
) {
    thread::spawn(move || {
        let Ok(mut gilrs) = Gilrs::new() else {
            return;
        };

        let mut last_connected: Option<(bool, String)> = None;
        let mut last_axis_dir: Option<NavDir> = None;
        let mut last_axis_fire = Instant::now();

        loop {
            while let Some(event) = gilrs.next_event() {
                if !enabled.load(Ordering::Relaxed) {
                    continue;
                }

                match event.event {
                    EventType::ButtonPressed(button, _) => {
                        let weak = window_weak.clone();
                        let _ = slint::invoke_from_event_loop(move || {
                            let Some(win) = weak.upgrade() else { return };
                            match button {
                                Button::DPadLeft => win.invoke_nav_left(),
                                Button::DPadRight => win.invoke_nav_right(),
                                Button::DPadUp => win.invoke_nav_up(),
                                Button::DPadDown => win.invoke_nav_down(),
                                Button::South => win.invoke_nav_accept(),
                                Button::East => win.invoke_nav_back(),
                                Button::Start | Button::Mode => win.invoke_nav_options(),
                                _ => {}
                            }
                        });
                    }
                    EventType::AxisChanged(axis, value, _) => {
                        let dir = match axis {
                            Axis::LeftStickX if value < -deadzone => Some(NavDir::Left),
                            Axis::LeftStickX if value > deadzone => Some(NavDir::Right),
                            Axis::LeftStickY if value > deadzone => Some(NavDir::Up),
                            Axis::LeftStickY if value < -deadzone => Some(NavDir::Down),
                            Axis::LeftStickX | Axis::LeftStickY => None,
                            _ => continue,
                        };

                        let should_fire = match dir {
                            Some(d) => {
                                last_axis_dir != Some(d)
                                    || last_axis_fire.elapsed() >= Duration::from_millis(180)
                            }
                            None => false,
                        };

                        if let Some(d) = dir {
                            if should_fire {
                                last_axis_dir = Some(d);
                                last_axis_fire = Instant::now();
                                let weak = window_weak.clone();
                                let _ = slint::invoke_from_event_loop(move || {
                                    let Some(win) = weak.upgrade() else { return };
                                    match d {
                                        NavDir::Left => win.invoke_nav_left(),
                                        NavDir::Right => win.invoke_nav_right(),
                                        NavDir::Up => win.invoke_nav_up(),
                                        NavDir::Down => win.invoke_nav_down(),
                                    }
                                });
                            }
                        } else {
                            last_axis_dir = None;
                        }
                    }
                    _ => {}
                }
            }

            // Update live controller / keyboard status
            let gilrs_active = gilrs
                .gamepads()
                .find(|(_, gp)| gp.is_connected())
                .map(|(_, gp)| gp.name().to_string());

            let status = if let Some(name) = gilrs_active {
                (true, name)
            } else if let Some(hid_name) = detect_windows_hid_controller() {
                (true, hid_name)
            } else {
                (true, "PC Keyboard".to_string())
            };

            if last_connected.as_ref() != Some(&status) {
                last_connected = Some(status.clone());
                let weak = window_weak.clone();
                let (connected, name) = status;
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_controller_connected(connected);
                        win.set_controller_name(name.into());
                    }
                });
            }

            thread::sleep(Duration::from_millis(16));
        }
    });
}

#[cfg(target_os = "windows")]
fn detect_windows_hid_controller() -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::sync::Mutex;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    static CACHE: Mutex<Option<(Instant, Option<String>)>> = Mutex::new(None);
    if let Ok(guard) = CACHE.lock() {
        if let Some((ts, cached)) = &*guard {
            if ts.elapsed() < Duration::from_secs(3) {
                return cached.clone();
            }
        }
    }

    let ps = "$devs = Get-PnpDevice -Class HIDClass -Status OK -ErrorAction SilentlyContinue; \
              $ds5 = $devs | Where-Object { $_.InstanceId -match 'VID_054C&PID_(0CE6|0DF2)' } | Select-Object -First 1; \
              if ($ds5) { Write-Output 'PS5 DualSense Controller'; exit 0 }; \
              $ds4 = $devs | Where-Object { $_.InstanceId -match 'VID_054C&PID_(05C4|09CC)' } | Select-Object -First 1; \
              if ($ds4) { Write-Output 'PS4 DualShock 4'; exit 0 }; \
              $pad = $devs | Where-Object { $_.FriendlyName -match 'game controller|gamepad|joystick' } | Select-Object -First 1; \
              if ($pad) { Write-Output $pad.FriendlyName }";

    let detected = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .and_then(|out| {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            (!s.is_empty()).then_some(s)
        });

    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((Instant::now(), detected.clone()));
    }
    detected
}

#[cfg(not(target_os = "windows"))]
fn detect_windows_hid_controller() -> Option<String> {
    None
}
