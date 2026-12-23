// Tests for the brand colour and the colour schemes made from it (P1.2).
import 'dart:io';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

/// The documented colours: name, light and dark, from the table in the README.
Map<String, (Color, Color)> _documentedColours() {
  final readme = File('../branding/README.md');
  if (!readme.existsSync()) return {};
  final row = RegExp(r'^\| (.+?) \| `#(\w{6})` \| `#(\w{6})` \|$');
  return {
    for (final line in readme.readAsLinesSync())
      if (row.firstMatch(line) case final match?)
        match[1]!: (_colour(match[2]!), _colour(match[3]!)),
  };
}

Color _colour(String hex) => Color(0xFF000000 | int.parse(hex, radix: 16));

/// The contrast ratio of WCAG 2.2, from 1 to 21.
double _contrast(Color a, Color b) {
  final (first, second) = (a.computeLuminance(), b.computeLuminance());
  return (max(first, second) + 0.05) / (min(first, second) + 0.05);
}

void main() {
  const seed = Color(0xFF006465);
  final light = ColorScheme.fromSeed(seedColor: seed);
  final dark = ColorScheme.fromSeed(
    seedColor: seed,
    brightness: Brightness.dark,
  );

  test('the README shows the schemes made from the brand colour', () {
    expect(_documentedColours(), {
      'Seed': (seed, seed),
      'Primary': (light.primary, dark.primary),
      'On primary': (light.onPrimary, dark.onPrimary),
      'Surface': (light.surface, dark.surface),
      'On surface': (light.onSurface, dark.onSurface),
    });
  });

  for (final (background, text) in [
    ('Primary', 'On primary'),
    ('Surface', 'On surface'),
  ]) {
    test('$text is readable on ${background.toLowerCase()}', () {
      final colours = _documentedColours();
      final (lightBackground, darkBackground) = colours[background]!;
      final (lightText, darkText) = colours[text]!;

      expect(_contrast(lightBackground, lightText), greaterThanOrEqualTo(4.5));
      expect(_contrast(darkBackground, darkText), greaterThanOrEqualTo(4.5));
    });
  }
}
