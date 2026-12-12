# 20-20-20 Eye Breaks

A tiny app that reminds you every **20 minutes** to look at something
**20 feet (~6 m) away** for **20 seconds**. One Flutter codebase for Android,
iOS, web, Windows, macOS and Linux.

Tap **Start reminders** once. The app shows a countdown to the next break, and
when a break comes it shows a 20-second "look far away" countdown on screen.

## How reminders work on each platform

| Platform | Keeps reminding when the app is closed? |
|---|---|
| Android, iPhone/iPad, macOS | ✅ Yes. The phone/OS schedules a repeating notification. |
| Web (any browser), Windows, Linux | ⚠️ Only while the app/tab is open (minimised is fine). |

Browsers and Windows/Linux have no way to schedule repeating local
notifications, so there the app sends them itself while it is running.

## Getting the apps

Every push to GitHub runs **Actions → Build apps**. Open the latest run and
download from the **Artifacts** section:

- **android-apk**: unzip it, copy `app-release.apk` to the phone, open it and
  allow "install from unknown sources".
- **windows**: unzip and run `twenty2020.exe` (keep the other files next to it).
- **linux**: unzip and run `./twenty2020`.
- **web**: static files; host them anywhere (GitHub Pages, Netlify, etc.).
  Notifications on web need HTTPS (or `localhost`).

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

All the app code is in `lib/main.dart`.
