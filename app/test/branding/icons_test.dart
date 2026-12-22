// Tests for the icon files (P1.2).
import 'dart:io';
import 'dart:typed_data';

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
}
