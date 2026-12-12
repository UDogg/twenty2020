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

### iPhone / iPad / Mac
Apple only allows installing apps built with Xcode on a Mac:

```bash
flutter run --release -d <your-iphone>
```

With a free Apple ID the app stops opening after 7 days and needs re-installing
from Xcode; a paid developer account ($99/yr) avoids that.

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
