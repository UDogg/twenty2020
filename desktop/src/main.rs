// 20-20-20 eye break reminders: a tiny system-tray app for Windows and Linux.
// Every 20 minutes: "look far away" notification, then "done" after 20 seconds.
#![windows_subsystem = "windows"] // no console window on Windows

use std::time::{Duration, Instant};

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

const INTERVAL: Duration = Duration::from_secs(20 * 60);
const BREAK: Duration = Duration::from_secs(20);

/// Windows shows this ID's registered name as the notification's sender
/// (without it, notifications say "Windows PowerShell").
#[cfg(windows)]
const APP_ID: &str = "Twenty2020.EyeBreaks";

/// Registers the app's name for Windows notifications under the current user
/// (HKCU\Software\Classes\AppUserModelId). No admin rights needed.
#[cfg(windows)]
fn register_app_id() {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let path = format!(r"Software\Classes\AppUserModelId\{APP_ID}");
    if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(path) {
        let _ = key.set_value("DisplayName", &"20-20-20");
    }
}

fn notify(title: &'static str, body: &'static str) {
    // Off the UI thread so a slow notification service never freezes the tray.
    std::thread::spawn(move || {
        let mut n = notify_rust::Notification::new();
        n.appname("20-20-20").summary(title).body(body);
        #[cfg(windows)]
        n.app_id(APP_ID);
        let _ = n.show();
    });
}

/// Teal circle with two eyes, drawn in code so no image files are needed.
fn icon() -> Icon {
    const N: i32 = 32;
    let mut px = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2) <= 1.0
            };
            let rgba = if inside(10.5, 16.0, 2.2, 2.2) || inside(22.5, 16.0, 2.2, 2.2) {
                [20, 30, 30, 255] // pupils
            } else if inside(10.0, 16.0, 4.5, 5.5) || inside(22.0, 16.0, 4.5, 5.5) {
                [255, 255, 255, 255] // eye whites
            } else if inside(16.0, 16.0, 15.5, 15.5) {
                [0, 121, 107, 255] // teal background
            } else {
                [0, 0, 0, 0]
            };
            px.extend_from_slice(&rgba);
        }
    }
    Icon::from_rgba(px, N as u32, N as u32).expect("valid icon")
}

fn main() {
    #[cfg(windows)]
    register_app_id();

    let event_loop = EventLoopBuilder::<()>::with_user_event().build();
    // Wake the loop once a second (timer-based waits don't fire reliably with
    // no window open on Linux).
    let proxy = event_loop.create_proxy();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if proxy.send_event(()).is_err() {
            break;
        }
    });

    let status = MenuItem::new("Next break in 20 min", false, None);
    let pause = MenuItem::new("Pause", true, None);
    let test = MenuItem::new("Send a test notification", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::new();
    menu.append_items(&[
        &status,
        &PredefinedMenuItem::separator(),
        &pause,
        &test,
        &PredefinedMenuItem::separator(),
        &quit,
    ])
    .expect("menu");

    let mut tray = None;
    let mut next_break = Instant::now() + INTERVAL;
    let mut break_ends: Option<Instant> = None;
    let mut paused = false;
    let mut last_label = String::new();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Event::NewEvents(StartCause::Init) = event {
            // The tray must be created once the event loop is running (needed on Linux).
            tray = Some(
                TrayIconBuilder::new()
                    .with_menu(Box::new(menu.clone()))
                    .with_tooltip("20-20-20 eye breaks")
                    .with_icon(icon())
                    .build()
                    .expect("tray icon"),
            );
        }

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit.id() {
                tray.take();
                *control_flow = ControlFlow::Exit;
                return;
            } else if ev.id == test.id() {
                notify("👀 Eye break!", "This is a test. Reminders come every 20 minutes.");
            } else if ev.id == pause.id() {
                paused = !paused;
                pause.set_text(if paused { "Resume" } else { "Pause" });
                // Resuming starts a fresh 20 minutes.
                next_break = Instant::now() + INTERVAL;
                break_ends = None;
            }
        }

        let now = Instant::now();
        if !paused {
            if now >= next_break {
                notify("👀 Eye break!", "Look at something far away (6+ m / 20 ft) for 20 seconds.");
                // If the computer was asleep, start counting again from now.
                next_break = now + INTERVAL;
                break_ends = Some(now + BREAK);
            }
            if break_ends.is_some_and(|t| now >= t) {
                break_ends = None;
                notify("✅ Done", "Nice! Next break in 20 minutes.");
            }
        }

        let label = if paused {
            "Paused".to_string()
        } else {
            // Whole minutes, so the menu isn't redrawn every second.
            let mins = next_break.saturating_duration_since(now).as_secs().div_ceil(60);
            format!("Next break in {mins} min")
        };
        if label != last_label {
            status.set_text(&label);
            if let Some(t) = &tray {
                let _ = t.set_tooltip(Some(format!("20-20-20 · {label}")));
            }
            last_label = label;
        }
    });
}
