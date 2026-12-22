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
  late final Future<core.AppStart> _start = widget.start();

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'TypeWriter',
      home: Scaffold(
        body: Center(
          child: FutureBuilder(
            future: _start,
            builder: (context, snapshot) => Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  'TypeWriter',
                  style: Theme.of(context).textTheme.headlineLarge,
                ),
                if (snapshot.data case final start?)
                  Text('Version ${start.version}'),
                if (snapshot.data?.settingsProblem case final problem?)
                  _ErrorText('Your settings are not available: $problem'),
                if (snapshot.error case final error?)
                  _ErrorText('TypeWriter could not start: $error'),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _ErrorText extends StatelessWidget {
  const _ErrorText(this.message);

  final String message;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.all(16),
      child: SelectableText(
        message,
        textAlign: TextAlign.center,
        style: TextStyle(color: Theme.of(context).colorScheme.error),
      ),
    );
  }
}
