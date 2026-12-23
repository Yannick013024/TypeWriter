// Tests for the first window (P1.1).
import 'package:flutter_test/flutter_test.dart';
import 'package:typewriter/app/typewriter_app.dart';
import 'package:typewriter/src/rust/api/platform.dart';

void main() {
  testWidgets('shows the app name with the version of the core', (
    tester,
  ) async {
    await tester.pumpWidget(
      TypeWriterApp(start: () async => const AppStart(version: '1.2.3')),
    );
    await tester.pump();

    expect(find.text('TypeWriter'), findsOneWidget);
    expect(find.text('Version 1.2.3'), findsOneWidget);
  });

  testWidgets('shows a readable error when the core fails', (tester) async {
    await tester.pumpWidget(
      TypeWriterApp(start: () async => throw Exception('library not found')),
    );
    await tester.pump();

    expect(find.textContaining('TypeWriter could not start'), findsOneWidget);
    expect(find.textContaining('library not found'), findsOneWidget);
  });

  testWidgets('shows a problem with the settings', (tester) async {
    const start = AppStart(version: '1.2.3', settingsProblem: 'disk is full');
    await tester.pumpWidget(TypeWriterApp(start: () async => start));
    await tester.pump();

    expect(find.text('Version 1.2.3'), findsOneWidget);
    expect(find.textContaining('disk is full'), findsOneWidget);
  });
}
