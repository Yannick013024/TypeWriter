# tw-bridge

The Rust API that the Flutter app calls, through flutter_rust_bridge.

Each area has its own module in `src/api/`. Run `just gen` after changing one;
it regenerates the Dart code in `app/lib/src/rust/`.
