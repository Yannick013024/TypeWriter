# TypeWriter

A free, open-source Typst editor for macOS and Linux that helps students and
academics follow their style guide.

TypeWriter is in early development. There is no app to download yet.

You can already use its template for essays and theses in the Chicago
author-date style:
[write your first essay](packs/typewriter-chicago/README.md#write-your-first-essay).

## Development

You need [just](https://just.systems), [rustup](https://rustup.rs),
[Dart](https://dart.dev/get-dart) and Poppler. On macOS you also need Xcode; on
Linux `clang cmake ninja-build pkg-config libgtk-3-dev`.

```sh
just setup   # install the tools and packages
just run     # start the app
just ci      # run every check
```

[spec/tech-stack.md](spec/tech-stack.md) describes the architecture.

## Licence

[Apache-2.0](LICENSE)
