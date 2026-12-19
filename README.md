# 20-20-20 Eye Breaks

A tiny app that reminds you every **20 minutes** to look at something
**20 feet (~6 m) away** for **20 seconds**.

| Folder | What | Platforms | Size |
|---|---|---|---|
| `lib/` | Flutter app | Android, iPhone, macOS | ~20 MB APK |
| `webapp/` | Plain HTML/JS web app (installable) | Any browser | ~60 KB |
| `desktop/` | Rust system-tray app | Windows, Linux | ~1–2 MB |

## How reminders work

- **Android / iPhone / macOS**: tap **Start reminders** once. The OS repeats
  the notification, so it keeps working when the app is closed.
- **Windows / Linux tray app**: runs in the system tray and starts counting as
  soon as it opens. At 20 minutes the timer **stops and waits for you**: the
  tray icon turns red and an alert stays on screen until you click it (sent
  again every 5 minutes if you dismiss it). Click the alert, its **Start
  20-second break** button, the tray menu item, or (Windows) the tray icon to
  start the break; you get "done" 20 seconds later, and the next 20 minutes
  count from your click. Right-click the tray icon for **Pause**, **Test**,
  **Quit**.
- **Web**: works while the tab (or installed web app) is open, even in the
  background. The tab title shows the countdown (`⏱ 14:32 · 20-20-20`). At 20
  minutes the timer **stops and waits for you**: the tab title flashes
  `👀 BREAK TIME!`, the tab icon turns red, a chime plays, and the notification
  stays on screen until clicked (re-sent every 5 minutes if you're away).
  Clicking the notification or the button starts the 20-second break, and the
  next 20 minutes count from that click.

## Getting the apps

Download from the latest release (no GitHub account needed):
**https://github.com/UDogg/twenty2020/releases/latest**. A new release is
published automatically on every push to `main`.

- **twenty2020-android.apk**: open it on the phone, allow "install unknown
  apps". On OnePlus/Xiaomi/Samsung etc. also set **Settings → Apps → 20-20-20
  → Battery → Unrestricted** so reminders aren't stopped.
- **twenty2020-windows.exe**: run it (SmartScreen: More info → Run anyway). To
  start it with Windows, press Win+R, type `shell:startup`, and put a shortcut
  to the exe in that folder.
- **twenty2020-linux**: `chmod +x twenty2020-linux`, run it. Needs the GTK 3
  and AppIndicator libraries (already on Ubuntu/Mint). On GNOME without
  AppIndicator support, install the "AppIndicator" extension to see the icon.
  To autostart, add it in your desktop's "Startup Applications".

### Web app
Pushing to `main` publishes `webapp/` to GitHub Pages at
`https://udogg.github.io/twenty2020/`. One-time setup: repo **Settings →
Pages → Source: GitHub Actions**. In Chrome/Edge use "Install app" in the
address bar to get it in its own window. To try it locally:

```bash
cd webapp && python3 -m http.server 8000
```

### iPhone (free, no paid developer account)
Needs a Mac. Apps installed with a free Apple ID stop opening after **7 days**,
so repeat steps 4–5 weekly (or use AltStore/SideStore to auto-refresh).

1. On the Mac install Xcode (Mac App Store), then `brew install --cask flutter`
   and `brew install cocoapods`.
2. Clone this repo, run `flutter pub get`, then `open ios/Runner.xcworkspace`.
3. In Xcode: Runner → Signing & Capabilities → Team → add your Apple ID
   ("Personal Team"). If Xcode complains about the bundle ID, change it to
   something unique like `com.yourname.twenty2020`.
4. Plug the iPhone in, tap "Trust". Turn on Settings → Privacy & Security →
   Developer Mode (it appears after the phone has been connected to Xcode; the
   phone restarts).
5. `flutter run --release` (must be **release**: debug builds won't open
   without the Mac attached).
6. First time only, on the iPhone: Settings → General → VPN & Device
   Management → your Apple ID → Trust. Open the app, tap Start, allow
   notifications.

## Android tips
- On first start, allow notifications when asked.
- Phones from Xiaomi, Oppo, Vivo, OnePlus, Samsung etc. may kill background
  alarms. If reminders stop, go to **Settings → Apps → 20-20-20 → Battery**
  and choose **Unrestricted / No restrictions**.
- Reminders keep coming after a reboot.

## Development

```bash
flutter pub get
flutter run            # pick a device
flutter test
```

Phone app: `lib/main.dart`. Web app: `webapp/index.html`. Tray app:
`desktop/src/main.rs` (`cd desktop && cargo run`).
