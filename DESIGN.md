# IVA View design reference

IVA Design 0.2 · A+ Satin

![IVA View](src/icon.png)

The folded eye uses a navy medallion and a single gold star. Preserve the transparent background and soft upper-left highlight. Use the simplified artwork at 24 physical pixels and below.

| Asset | Use |
|---|---|
| [Caption](src/caption.png) | 32 px window and early loading icon |
| [App image](src/icon.png) | 256 px loading image and Linux launcher |
| [Windows icon](src/IVAView.ico) | Ten sizes from 16 through 256 px for the executable, installer and file associations |
| [macOS master](macos/master.png) and [small icon](macos/small.png) | 1024 px source and dedicated 16 px artwork |

The app builds entirely from these files. Maintainers with the shared design checkout can read `Design/DESIGN.md` and `Design/tokens.json` there and run `python Design/sync.py --view /path/to/IVAView` from its root to check the copies. Use `--write` only after reviewing differences. Keep this version in sync with the approved artwork.
