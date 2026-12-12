import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// 20-20-20 rule: every 20 minutes, look ~20 feet (6 m) away for 20 seconds.
const Duration kInterval = Duration(minutes: 20);
const Duration kBreak = Duration(seconds: 20);

const String kTitle = '👀 Eye break!';
const String kBody = 'Look at something far away (6+ m / 20 ft) for 20 seconds.';
const int kNotificationId = 2020;
const String kPrefStartedAt = 'startedAtMs';

final FlutterLocalNotificationsPlugin notifications =
    FlutterLocalNotificationsPlugin();

/// Android, iOS and macOS can schedule a repeating notification with the OS,
/// so reminders keep coming even when the app is closed. Web, Windows and
/// Linux can't, so there the app fires reminders itself while it is open.
bool get osCanRepeat =>
    !kIsWeb &&
    (defaultTargetPlatform == TargetPlatform.android ||
        defaultTargetPlatform == TargetPlatform.iOS ||
        defaultTargetPlatform == TargetPlatform.macOS);

const NotificationDetails kDetails = NotificationDetails(
  android: AndroidNotificationDetails(
    'eye_breaks',
    'Eye breaks',
    channelDescription: '20-20-20 reminders every 20 minutes',
    importance: Importance.high,
    priority: Priority.high,
  ),
  iOS: DarwinNotificationDetails(
    presentAlert: true,
    presentBanner: true,
    presentSound: true,
  ),
  macOS: DarwinNotificationDetails(
    presentAlert: true,
    presentBanner: true,
    presentSound: true,
  ),
);

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await notifications.initialize(
      settings: const InitializationSettings(
        android: AndroidInitializationSettings('@mipmap/ic_launcher'),
        // Ask for permission when "Start" is tapped, not at launch.
        iOS: DarwinInitializationSettings(
          requestAlertPermission: false,
          requestBadgePermission: false,
          requestSoundPermission: false,
        ),
        macOS: DarwinInitializationSettings(
          requestAlertPermission: false,
          requestBadgePermission: false,
          requestSoundPermission: false,
        ),
        linux: LinuxInitializationSettings(defaultActionName: 'Open'),
        windows: WindowsInitializationSettings(
          appName: '20-20-20',
          appUserModelId: 'com.twenty2020.app',
          guid: '23d1b5d6-64fb-4db4-ae56-a6e81ce5dd51',
        ),
        web: WebInitializationSettings(),
      ),
    );
  } catch (e) {
    debugPrint('Notifications unavailable: $e');
  }
  runApp(const EyeApp());
}

Future<bool> requestPermission() async {
  try {
    if (kIsWeb) {
      return await notifications
              .resolvePlatformSpecificImplementation<
                WebFlutterLocalNotificationsPlugin
              >()
              ?.requestNotificationsPermission() ??
          false;
    }
    switch (defaultTargetPlatform) {
      case TargetPlatform.android:
        return await notifications
                .resolvePlatformSpecificImplementation<
                  AndroidFlutterLocalNotificationsPlugin
                >()
                ?.requestNotificationsPermission() ??
            false;
      case TargetPlatform.iOS:
        return await notifications
                .resolvePlatformSpecificImplementation<
                  IOSFlutterLocalNotificationsPlugin
                >()
                ?.requestPermissions(alert: true, sound: true) ??
            false;
      case TargetPlatform.macOS:
        return await notifications
                .resolvePlatformSpecificImplementation<
                  MacOSFlutterLocalNotificationsPlugin
                >()
                ?.requestPermissions(alert: true, sound: true) ??
            false;
      default:
        return true; // Windows / Linux don't ask.
    }
  } catch (e) {
    debugPrint('Permission request failed: $e');
    return false;
  }
}

Future<void> showNow() async {
  try {
    await notifications.show(
      id: kNotificationId,
      title: kTitle,
      body: kBody,
      notificationDetails: kDetails,
    );
  } catch (e) {
    debugPrint('Could not show notification: $e');
  }
}

class EyeApp extends StatelessWidget {
  const EyeApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: '20-20-20',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(colorSchemeSeed: Colors.teal),
      darkTheme: ThemeData(
        colorSchemeSeed: Colors.teal,
        brightness: Brightness.dark,
      ),
      home: const HomePage(),
    );
  }
}

class HomePage extends StatefulWidget {
  const HomePage({super.key});

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  SharedPreferences? _prefs;
  DateTime? _startedAt; // null = stopped
  Timer? _ticker;
  int _lastCycle = 0; // how many 20-minute marks we've already handled
  DateTime? _breakUntil; // set while the 20-second "look away" is showing
  String? _warning;

  bool get _running => _startedAt != null;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final prefs = await SharedPreferences.getInstance();
    final ms = prefs.getInt(kPrefStartedAt);
    setState(() {
      _prefs = prefs;
      if (ms != null) {
        _startedAt = DateTime.fromMillisecondsSinceEpoch(ms);
        _lastCycle = _cyclesSoFar();
      }
    });
    _ticker = Timer.periodic(const Duration(seconds: 1), (_) => _tick());
  }

  int _cyclesSoFar() =>
      DateTime.now().difference(_startedAt!).inSeconds ~/ kInterval.inSeconds;

  void _tick() {
    if (_running) {
      final cycle = _cyclesSoFar();
      if (cycle > _lastCycle) {
        _lastCycle = cycle;
        // Web/desktop: the app is the scheduler. Mobile/macOS: the OS already
        // sent the notification, so we only show the in-app countdown.
        if (!osCanRepeat) showNow();
        _breakUntil = DateTime.now().add(kBreak);
      }
    }
    if (_breakUntil != null && DateTime.now().isAfter(_breakUntil!)) {
      _breakUntil = null;
    }
    if (mounted) setState(() {});
  }

  Future<void> _start() async {
    final granted = await requestPermission();
    final now = DateTime.now();
    if (osCanRepeat) {
      try {
        await notifications.cancelAll();
        await notifications.periodicallyShowWithDuration(
          id: kNotificationId,
          title: kTitle,
          body: kBody,
          repeatDurationInterval: kInterval,
          notificationDetails: kDetails,
          androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
        );
      } catch (e) {
        setState(() => _warning = 'Could not schedule reminders: $e');
        return;
      }
    }
    await _prefs?.setInt(kPrefStartedAt, now.millisecondsSinceEpoch);
    setState(() {
      _startedAt = now;
      _lastCycle = 0;
      _warning = granted
          ? null
          : 'Notifications are blocked. Allow them in your settings, '
                'or reminders will only show inside the app.';
    });
  }

  Future<void> _stop() async {
    try {
      await notifications.cancelAll();
    } catch (_) {}
    await _prefs?.remove(kPrefStartedAt);
    setState(() {
      _startedAt = null;
      _breakUntil = null;
    });
  }

  @override
  void dispose() {
    _ticker?.cancel();
    super.dispose();
  }

  String _fmt(Duration d) {
    final m = d.inMinutes.toString().padLeft(2, '0');
    final s = (d.inSeconds % 60).toString().padLeft(2, '0');
    return '$m:$s';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    if (_prefs == null) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }

    // Big "look away" screen during the 20-second break.
    if (_breakUntil != null) {
      final left = _breakUntil!.difference(DateTime.now()).inSeconds + 1;
      return Scaffold(
        backgroundColor: theme.colorScheme.primaryContainer,
        body: SafeArea(
          child: Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Text('👀', style: TextStyle(fontSize: 72)),
                const SizedBox(height: 16),
                Text(
                  'Look far away',
                  style: theme.textTheme.headlineMedium,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 8),
                Text('$left', style: theme.textTheme.displayLarge),
                const SizedBox(height: 24),
                TextButton(
                  onPressed: () => setState(() => _breakUntil = null),
                  child: const Text('Done'),
                ),
              ],
            ),
          ),
        ),
      );
    }

    Duration? untilNext;
    if (_running) {
      final elapsed = DateTime.now().difference(_startedAt!).inSeconds;
      untilNext = Duration(
        seconds: kInterval.inSeconds - (elapsed % kInterval.inSeconds),
      );
    }

    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(24),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 420),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text('20 · 20 · 20', style: theme.textTheme.headlineLarge),
                  const SizedBox(height: 8),
                  Text(
                    'Every 20 minutes, look at something 20 ft (6 m) away '
                    'for 20 seconds.',
                    style: theme.textTheme.bodyLarge,
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 40),
                  Text(
                    _running ? 'Next break in' : 'Reminders are off',
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 8),
                  Text(
                    untilNext == null ? '--:--' : _fmt(untilNext),
                    style: theme.textTheme.displayLarge?.copyWith(
                      fontFeatures: const [FontFeature.tabularFigures()],
                    ),
                  ),
                  const SizedBox(height: 32),
                  SizedBox(
                    width: double.infinity,
                    height: 56,
                    child: _running
                        ? OutlinedButton.icon(
                            onPressed: _stop,
                            icon: const Icon(Icons.stop),
                            label: const Text('Stop reminders'),
                          )
                        : FilledButton.icon(
                            onPressed: _start,
                            icon: const Icon(Icons.play_arrow),
                            label: const Text('Start reminders'),
                          ),
                  ),
                  const SizedBox(height: 12),
                  TextButton(
                    onPressed: () async {
                      await requestPermission();
                      await showNow();
                    },
                    child: const Text('Send a test notification'),
                  ),
                  if (_warning != null) ...[
                    const SizedBox(height: 12),
                    Text(
                      _warning!,
                      style: TextStyle(color: theme.colorScheme.error),
                      textAlign: TextAlign.center,
                    ),
                  ],
                  const SizedBox(height: 24),
                  Text(
                    osCanRepeat
                        ? 'Reminders keep coming even when this app is closed.'
                        : 'Keep this ${kIsWeb ? 'tab' : 'window'} open '
                              '(minimised is fine) to get reminders.',
                    style: theme.textTheme.bodySmall,
                    textAlign: TextAlign.center,
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
