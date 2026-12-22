import 'package:material_ui/material_ui.dart';
import 'package:typewriter/src/rust/api/platform.dart' as core;
import 'package:typewriter/src/rust/frb_generated.dart';

/// Loads the Rust core and starts it.
///
/// [dataBase] replaces the system's folder for app data, for tests.
Future<core.AppStart> startCore({String? dataBase}) async {
  await RustLib.init();
  return core.startApp(dataBase: dataBase);
}

class TypeWriterApp extends StatefulWidget {
  const TypeWriterApp({this.start = startCore, super.key});

  /// Starts the core. Tests replace it to imitate a failure.
  final Future<core.AppStart> Function() start;

  @override
  State<TypeWriterApp> createState() => _TypeWriterAppState();
}

class _TypeWriterAppState extends State<TypeWriterApp> {
  @override
  Widget build(BuildContext context) => const MaterialApp(home: Scaffold());
}
