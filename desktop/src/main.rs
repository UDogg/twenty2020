// 20-20-20 eye break reminders: a tiny system-tray app for Windows and Linux.
// Every 20 minutes the timer stops and an alert stays on screen until you click it.
// Clicking starts a 20-second "look far away" break, and the next 20 minutes count
// from that click.
#![windows_subsystem = "windows"] // no console window on Windows

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use notify_rust::{Notification, Timeout, Urgency};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

const INTERVAL: Duration = Duration::from_secs(20 * 60);
const BREAK: Duration = Duration::from_secs(20);
/// While a break is overdue and the alert was dismissed, alert again this often.
const REALERT: Duration = Duration::from_secs(5 * 60);
/// Linux: every notification reuses this ID, so a new one replaces the last.
#[cfg(not(windows))]
const NOTIFICATION_ID: u32 = 2020;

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

enum AppEvent {
    Tick,
    StartBreak,
}

fn base(title: &str, body: &str) -> Notification {
    let mut n = Notification::new();
    n.appname("20-20-20").summary(title).body(body);
    #[cfg(windows)]
    n.app_id(APP_ID);
    #[cfg(not(windows))]
    n.id(NOTIFICATION_ID);
    n
}

/// A normal notification that goes away by itself.
fn notify(title: &'static str, body: &'static str) {
    // Off the UI thread so a slow notification service never freezes the tray.
    std::thread::spawn(move || {
        let _ = base(title, body).show();
    });
}

/// The break alert: stays on screen until clicked or dismissed. Clicking it (or its
/// button) starts the break. `open` is true while it is on screen.
fn alert(proxy: EventLoopProxy<AppEvent>, open: Arc<AtomicBool>) {
    open.store(true, Ordering::SeqCst);
    std::thread::spawn(move || {
        let mut n = base(
            "👀 Time for an eye break!",
            "Timer stopped. Click to start your 20-second break.",
        );
        // Critical = stays until you act on it (a "reminder" toast on Windows,
        // which also needs a button to stay up).
        n.urgency(Urgency::Critical)
            .timeout(Timeout::Never)
            .action("start", "Start 20-second break");
        #[cfg(not(windows))]
        n.action("default", "Start 20-second break");
        let clicked = match n.show() {
            #[cfg(windows)]
            Ok(handle) => {
                let mut clicked = false;
                let _ = handle.wait_for_response(|r: &notify_rust::NotificationResponse| {
                    clicked = !matches!(r, notify_rust::NotificationResponse::Closed(_));
                });
                clicked
            }
            #[cfg(not(windows))]
            Ok(handle) => {
                let mut clicked = false;
                handle.wait_for_action(|action| clicked = action != "__closed");
                clicked
            }
            Err(_) => false,
        };
        if clicked {
            // The main loop marks the alert closed when it starts the break, so
            // it never sees "dismissed, still waiting" in between and alerts again.
            let _ = proxy.send_event(AppEvent::StartBreak);
        } else {
            open.store(false, Ordering::SeqCst);
        }
    });
}

/// Circle with two eyes, drawn in code so no image files are needed.
/// Teal normally, orange-red when a break is due.
fn icon(alert: bool) -> Icon {
    const N: i32 = 32;
    let bg = if alert { [216, 67, 21, 255] } else { [0, 121, 107, 255] };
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
                bg
            } else {
                [0, 0, 0, 0]
            };
            px.extend_from_slice(&rgba);
        }
    }
    Icon::from_rgba(px, N as u32, N as u32).expect("valid icon")
}

fn mins(d: Duration) -> u64 {
    d.as_secs() / 60
}

fn main() {
    #[cfg(windows)]
    register_app_id();

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    // Wake the loop once a second (timer-based waits don't fire reliably with
    // no window open on Linux).
    let ticker = event_loop.create_proxy();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if ticker.send_event(AppEvent::Tick).is_err() {
            break;
        }
    });
    let proxy = event_loop.create_proxy();

    let status = MenuItem::new("Next break in 20 min", false, None);
    let since = MenuItem::new("Started just now", false, None);
    let start_break = MenuItem::new("Start 20-second break", false, None);
    let pause = MenuItem::new("Pause", true, None);
    let test = MenuItem::new("Send a test notification", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::new();
    menu.append_items(&[
        &status,
        &since,
        &start_break,
        &PredefinedMenuItem::separator(),
        &pause,
        &test,
        &PredefinedMenuItem::separator(),
        &quit,
    ])
    .expect("menu");

    let mut tray = None;
    let mut cycle_start = Instant::now(); // start, or your last click
    let mut waiting_since: Option<Instant> = None; // set when 20 minutes are up
    let mut last_alert = Instant::now();
    let mut break_ends: Option<Instant> = None;
    let mut paused = false;
    let alert_open = Arc::new(AtomicBool::new(false));
    let mut shown = (String::new(), String::new(), false);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let now = Instant::now();
        let mut begin_break = false;

        match event {
            Event::NewEvents(StartCause::Init) => {
                // The tray must be created once the event loop is running (needed on Linux).
                tray = Some(
                    TrayIconBuilder::new()
                        .with_menu(Box::new(menu.clone()))
                        .with_menu_on_left_click(false)
                        .with_tooltip("20-20-20 eye breaks")
                        .with_icon(icon(false))
                        .build()
                        .expect("tray icon"),
                );
            }
            Event::UserEvent(AppEvent::StartBreak) => {
                alert_open.store(false, Ordering::SeqCst);
                begin_break = true;
            }
            _ => {}
        }

        // Left-clicking the tray icon starts the break when one is due (Windows;
        // Linux tray icons only have the menu).
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                begin_break = true;
            }
        }

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit.id() {
                tray.take();
                *control_flow = ControlFlow::Exit;
                return;
            } else if ev.id == test.id() {
                notify("👀 Test", "Notifications are working.");
            } else if ev.id == start_break.id() {
                begin_break = true;
            } else if ev.id == pause.id() {
                paused = !paused;
                pause.set_text(if paused { "Resume" } else { "Pause" });
                // Resuming starts a fresh 20 minutes.
                cycle_start = now;
                waiting_since = None;
                break_ends = None;
            }
        }

        if begin_break && waiting_since.is_some() && !paused {
            waiting_since = None;
            cycle_start = now;
            break_ends = Some(now + BREAK);
            notify("👀 Look far away…", "20 seconds. I'll tell you when it's done.");
        }

        if !paused {
            if waiting_since.is_none() && now.duration_since(cycle_start) >= INTERVAL {
                // Stop the timer until you click.
                waiting_since = Some(now);
                last_alert = now;
                alert(proxy.clone(), alert_open.clone());
            }
            if waiting_since.is_some()
                && !alert_open.load(Ordering::SeqCst)
                && now.duration_since(last_alert) >= REALERT
            {
                last_alert = now;
                alert(proxy.clone(), alert_open.clone());
            }
            if break_ends.is_some_and(|t| now >= t) {
                break_ends = None;
                notify("✅ Done", "Nice! Next break in 20 minutes.");
            }
        }

        // Update the menu and tray only when something visible changed.
        let waiting = waiting_since.is_some() && !paused;
        let (label, sub) = if paused {
            ("Paused".to_string(), String::new())
        } else if let Some(w) = waiting_since {
            (
                "⏸ Break time! Timer stopped".to_string(),
                format!("Waiting {} min", mins(now.duration_since(w))),
            )
        } else {
            let left = INTERVAL.saturating_sub(now.duration_since(cycle_start));
            (
                format!("Next break in {} min", left.as_secs().div_ceil(60)),
                format!("Last break {} min ago", mins(now.duration_since(cycle_start))),
            )
        };
        if (&label, &sub, waiting) != (&shown.0, &shown.1, shown.2) {
            status.set_text(&label);
            since.set_text(if sub.is_empty() { " " } else { &sub });
            start_break.set_enabled(waiting);
            if let Some(t) = &tray {
                let tip = if waiting {
                    "20-20-20 · BREAK TIME! Click to start".to_string()
                } else {
                    format!("20-20-20 · {label}")
                };
                let _ = t.set_tooltip(Some(tip));
                if waiting != shown.2 {
                    let _ = t.set_icon(Some(icon(waiting)));
                }
            }
            shown = (label, sub, waiting);
        }
    });
}
