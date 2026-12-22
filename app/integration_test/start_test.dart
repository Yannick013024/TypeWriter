// Starts the real app with the real Rust core (P1.1).
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:typewriter/app/typewriter_app.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the first launch shows the version from Rust', (tester) async {
    final dataBase = Directory.systemTemp.createTempSync('typewriter-e2e');
    addTearDown(() => dataBase.deleteSync(recursive: true));

    await tester.pumpWidget(
      TypeWriterApp(start: () => startCore(dataBase: dataBase.path)),
    );
    final deadline = DateTime.now().add(const Duration(seconds: 20));
    while (find.textContaining('Version').evaluate().isEmpty &&
        DateTime.now().isBefore(deadline)) {
      await tester.pump(const Duration(milliseconds: 50));
    }

    expect(find.text('Version 0.1.0'), findsOneWidget);
    final settings = File(
      '${dataBase.path}/io.github.Yannick013024.TypeWriter/settings.toml',
    );
    expect(settings.existsSync(), isTrue);
  });
}
