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

            // Update live controller connected status
            let active = gilrs
                .gamepads()
                .find(|(_, gp)| gp.is_connected())
                .map(|(_, gp)| gp.name().to_string());
            let status = match active {
                Some(name) => (true, name),
                None => (false, "No Controller".to_string()),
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
