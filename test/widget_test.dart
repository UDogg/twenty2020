import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:twenty2020/main.dart';

void main() {
  testWidgets('shows start button when stopped', (tester) async {
    SharedPreferences.setMockInitialValues({});
    await tester.pumpWidget(const EyeApp());
    await tester.pump();
    expect(find.text('Start reminders'), findsOneWidget);
    expect(find.text('Reminders are off'), findsOneWidget);
  });

  testWidgets('resumes countdown from saved start time', (tester) async {
    final started = DateTime.now().subtract(const Duration(minutes: 5));
    SharedPreferences.setMockInitialValues(
        {kPrefStartedAt: started.millisecondsSinceEpoch});
    await tester.pumpWidget(const EyeApp());
    await tester.pump();
    expect(find.text('Stop reminders'), findsOneWidget);
    expect(find.textContaining(RegExp(r'^1[45]:\d\d$')), findsOneWidget);
  });
}
