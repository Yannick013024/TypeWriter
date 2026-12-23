# TypeWriter branding

The logo is a typewriter key with the letter T, in deep teal.

| File | Use |
|---|---|
| `logo.svg` | The logo |
| `logo-macos.svg` | The same key in the standard shape of a Mac icon |
| `TypeWriter.icns` | macOS app icon, 16 to 1024 px |
| `hicolor/` | Linux icons, 16 to 512 px and scalable |

Change only the two SVG files. `./build-icons.sh` makes the other files from
them, including the icon in the macOS app. It needs macOS and the Typst CLI.

macOS puts an icon that doesn't have the standard shape on a tile of its own.
That is why the Mac icon has its own drawing.

## Colour

The brand colour is `#006465`. Material 3 makes the colour schemes of the app
from this seed colour:

| Colour | Light | Dark |
|---|---|---|
| Seed | `#006465` | `#006465` |
| Primary | `#00696B` | `#80D4D5` |
| On primary | `#FFFFFF` | `#003737` |
| Surface | `#F4FBFA` | `#0E1514` |
| On surface | `#161D1D` | `#DDE4E3` |

The contrast between primary and on primary, and between surface and on
surface, is at least 4.5:1 in both schemes.
