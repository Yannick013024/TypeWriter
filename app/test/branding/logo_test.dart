// Tests for the logo (P1.2).
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

final _logo = File('../branding/logo.svg');

void main() {
  test('the logo is a valid SVG', () {
    final folder = Directory.systemTemp.createTempSync('typewriter-logo');
    addTearDown(() => folder.deleteSync(recursive: true));
    _logo.copySync('${folder.path}/logo.svg');
    final page = File('${folder.path}/page.typ')
      ..writeAsStringSync('#image("logo.svg")');

    // Typst refuses an SVG that it can't draw
    final result = Process.runSync('typst', [
      'compile',
      page.path,
      '${folder.path}/page.pdf',
    ]);

    expect(result.exitCode, 0, reason: '${result.stderr}');
  });

  for (final name in ['logo.svg', 'logo-macos.svg']) {
    test('$name uses no fonts and nothing from outside the file', () {
      final svg = File('../branding/$name').readAsStringSync();

      for (final risk in ['<text', 'font', '<image', 'href', '@import']) {
        expect(svg, isNot(contains(risk)));
      }
      // url(#…) points to a part of the file itself
      expect(svg, isNot(contains(RegExp(r'url\((?!#)'))));
    });
  }
}
