// Tests for the icon files (P1.2).
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';
import 'dart:ui';

import 'package:flutter_test/flutter_test.dart';

const _appId = 'io.github.Yannick013024.TypeWriter';

/// The width and height in the header of a PNG, or null if it isn't one.
(int, int)? _pngSize(File file) {
  if (!file.existsSync()) return null;
  final bytes = file.readAsBytesSync();
  const signature = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
  for (final (index, byte) in signature.indexed) {
    if (bytes[index] != byte) return null;
  }
  final header = ByteData.sublistView(bytes);
  return (header.getUint32(16), header.getUint32(20));
}

/// The images in a macOS icon file: a type code and the bytes of each.
Map<String, Uint8List> _icnsImages(File file) {
  if (!file.existsSync()) return {};
  final bytes = file.readAsBytesSync();
  final data = ByteData.sublistView(bytes);
  final images = <String, Uint8List>{};
  // After the 8 bytes of the file header, each image starts with a type code
  // of 4 letters and its length, which includes these 8 bytes
  for (var start = 8; start < bytes.length;) {
    final length = data.getUint32(start + 4);
    final type = String.fromCharCodes(bytes, start, start + 4);
    images[type] = Uint8List.sublistView(bytes, start + 8, start + length);
    start += length;
  }
  return images;
}

/// Width in pixels for each type code that macOS uses for modern icons.
const _icnsWidths = {
  'icp4': 16,
  'ic04': 16,
  'icp5': 32,
  'ic05': 32,
  'ic11': 32,
  'ic12': 64,
  'ic07': 128,
  'ic13': 256,
  'ic08': 256,
  'ic14': 512,
  'ic09': 512,
  'ic10': 1024,
};

/// The colours of all pixels. Two PNG files of the same picture can differ in
/// compression, so the tests compare these.
Future<Uint8List> _pixels(Uint8List png) async {
  final codec = await instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  return Uint8List.sublistView((await image.toByteData())!);
}

int _largestDifference(Uint8List a, Uint8List b) {
  expect(a.length, b.length);
  var largest = 0;
  for (var index = 0; index < a.length; index++) {
    largest = max(largest, (a[index] - b[index]).abs());
  }
  return largest;
}

/// Draws an SVG of the branding folder again, as `build-icons.sh` does.
Uint8List _render(String logo, int size) {
  final result = Process.runSync(
    'typst',
    [
      'compile', '--ppi', '72', '--format', 'png', //
      '--input', 'logo=$logo', '--input', 'size=$size', 'icon.typ', '-',
    ],
    workingDirectory: '../branding',
    stdoutEncoding: null,
  );
  expect(result.exitCode, 0, reason: '${result.stderr}');
  return Uint8List.fromList(result.stdout as List<int>);
}

void main() {
  test('Linux has a PNG icon of every size', () {
    for (final size in [16, 24, 32, 48, 64, 128, 256, 512]) {
      final path = '../branding/hicolor/${size}x$size/apps/$_appId.png';

      expect(_pngSize(File(path)), (size, size), reason: path);
    }
  });

  test('Linux has a scalable icon that is the logo', () {
    final icon = File('../branding/hicolor/scalable/apps/$_appId.svg');

    expect(
      icon.existsSync() ? icon.readAsStringSync() : null,
      File('../branding/logo.svg').readAsStringSync(),
    );
  });

  test('the macOS icon holds every size from 16 to 1024 pixels', () {
    final images = _icnsImages(File('../branding/TypeWriter.icns'));

    final widths = images.keys.map((type) => _icnsWidths[type]).nonNulls;
    expect(widths.toSet(), {16, 32, 64, 128, 256, 512, 1024});
  });

  test('the macOS app has the same icon', () async {
    final images = _icnsImages(File('../branding/TypeWriter.icns'));

    for (final (type, size) in [('ic07', 128), ('ic09', 512), ('ic10', 1024)]) {
      final icon = File(
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_$size.png',
      );
      final difference = _largestDifference(
        await _pixels(icon.readAsBytesSync()),
        await _pixels(images[type]!),
      );
      expect(difference, lessThanOrEqualTo(2), reason: icon.path);
    }
  });

  test('the macOS icon fills the standard shape of a Mac icon', () async {
    // Otherwise macOS shrinks it and puts it on a tile of its own
    final images = _icnsImages(File('../branding/TypeWriter.icns'));
    final pixels = await _pixels(images['ic10']!);
    int opacity(int x, int y) => pixels[(y * 1024 + x) * 4 + 3];

    // The shape is 824 pixels wide, with corners of about 185 pixels
    for (final (x, y) in [(102, 512), (921, 512), (512, 102), (512, 921)]) {
      expect(opacity(x, y), 255, reason: 'side at $x, $y');
    }
    for (final (x, y) in [(162, 162), (861, 162), (162, 861), (861, 861)]) {
      expect(opacity(x, y), 255, reason: 'inside the corner at $x, $y');
    }
    for (final (x, y) in [(96, 512), (512, 927), (140, 140), (883, 883)]) {
      expect(opacity(x, y), 0, reason: 'outside at $x, $y');
    }
  });

  test('every PNG icon shows the current logo', () async {
    const macOS = 'macos/Runner/Assets.xcassets/AppIcon.appiconset';
    final icons = [
      for (final size in [16, 24, 32, 48, 64, 128, 256, 512])
        (
          '../branding/hicolor/${size}x$size/apps/$_appId.png',
          'logo.svg',
          size,
        ),
      for (final size in [16, 32, 64, 128, 256, 512, 1024])
        ('$macOS/app_icon_$size.png', 'logo-macos.svg', size),
    ];

    for (final (path, logo, size) in icons) {
      final difference = _largestDifference(
        await _pixels(File(path).readAsBytesSync()),
        await _pixels(_render(logo, size)),
      );
      expect(
        difference,
        lessThanOrEqualTo(2),
        reason: '$path is outdated: run branding/build-icons.sh',
      );
    }
  });
}
