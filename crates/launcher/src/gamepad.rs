// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use crate::MainWindow;
use gilrs::{Axis, Button, EventType, Gilrs};
use slint::Weak;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

/// Spawns a background thread that polls `gilrs` for gamepad connections and navigation input.
pub fn spawn_gamepad_thread(
    ui_weak: Weak<MainWindow>,
    swap_confirm_cancel: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let Ok(mut gilrs) = Gilrs::new() else {
            return;
        };

        let mut last_connected: Option<String> = None;
        let mut last_stick_dir = (0i8, 0i8);
        let mut last_stick_move = Instant::now();

        loop {
            while let Some(event) = gilrs.next_event() {
                let swap = swap_confirm_cancel.load(Ordering::Relaxed);
                match event.event {
                    EventType::ButtonPressed(btn, _) => {
                        let ui = ui_weak.clone();
                        let _ = slint::invoke_from_event_loop(move || {
                            let Some(win) = ui.upgrade() else { return };
                            match btn {
                                Button::DPadLeft => win.invoke_nav_left(),
                                Button::DPadRight => win.invoke_nav_right(),
                                Button::DPadUp => win.invoke_nav_up(),
                                Button::DPadDown => win.invoke_nav_down(),
                                Button::South => {
                                    if swap {
                                        win.invoke_nav_back();
                                    } else {
                                        win.invoke_nav_accept();
                                    }
                                }
                                Button::East => {
                                    if swap {
                                        win.invoke_nav_accept();
                                    } else {
                                        win.invoke_nav_back();
                                    }
                                }
                                Button::Start | Button::Select => win.invoke_nav_options(),
                                _ => {}
                            }
                        });
                    }
                    EventType::AxisChanged(Axis::LeftStickX | Axis::LeftStickY, _, _) => {
                        let gp = gilrs.gamepad(event.id);
                        let x = gp.value(Axis::LeftStickX);
                        let y = gp.value(Axis::LeftStickY);
                        let dx = if x < -0.55 { -1 } else if x > 0.55 { 1 } else { 0 };
                        let dy = if y > 0.55 { -1 } else if y < -0.55 { 1 } else { 0 };

                        if (dx != 0 || dy != 0)
                            && ((dx, dy) != last_stick_dir
                                || last_stick_move.elapsed() > Duration::from_millis(220))
                        {
                            last_stick_move = Instant::now();
                            let ui = ui_weak.clone();
                            let _ = slint::invoke_from_event_loop(move || {
                                let Some(win) = ui.upgrade() else { return };
                                if dx < 0 {
                                    win.invoke_nav_left();
                                } else if dx > 0 {
                                    win.invoke_nav_right();
                                }
                                if dy < 0 {
                                    win.invoke_nav_up();
                                } else if dy > 0 {
                                    win.invoke_nav_down();
                                }
                            });
                        }
                        last_stick_dir = (dx, dy);
                    }
                    _ => {}
                }
            }

            // Live controller connection status check
            let connected_name = gilrs
                .gamepads()
                .find(|(_, gp)| gp.is_connected())
                .map(|(_, gp)| gp.name().to_string());

            if connected_name != last_connected {
                last_connected = connected_name.clone();
                let ui = ui_weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(win) = ui.upgrade() else { return };
                    match connected_name {
                        Some(name) => {
                            win.set_controller_connected(true);
                            win.set_controller_name(name.into());
                        }
                        None => {
                            win.set_controller_connected(false);
                            win.set_controller_name("No Controller".into());
                        }
                    }
                });
            }

            std::thread::sleep(Duration::from_millis(16));
        }
    });
}
