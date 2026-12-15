<h1 align="center">Pinnacle Pixie - Image Optimization and Batch Converter on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2b8a3e?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Pinnacle Pixie - batch image resizing, lossless compression, WebP conversion, PNG export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pinnacle Pixie on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://adityalewis.github.io/pinnacle-pixie/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a WebP quality slider to the Batch Convert dialog so each preset can store its own target quality instead of inheriting the global default.
* Fixed a crash when dropping folders that contained nested `.heic` and `.avif` files onto the main window.
* Improved lossless PNG compression by reordering the filter scan, cutting output size by roughly 4 percent on screenshots.
* Removed the legacy IE6-safe PNG8 palette option from the Export menu, since modern browsers no longer need it.
* Updated the bundled libwebp library to 1.5.0 and the image codec layer to the latest stable release.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | WebP quality slider, HEIC folder fix, smaller PNGs |
| 2026.1 | 2026-01-09 | AVIF input support, faster batch queue, dark theme refresh |
| 2025.4 | 2025-11-22 | Lossless resize pass, EXIF stripping toggle, drag-drop fix |
| 2025.3 | 2025-09-30 | PNG8 palette export, per-folder output rules, codec updates |
| 2025.2 | 2025-08-12 | Multi-threaded compression, progress estimates, settings import |

## Core features

* Batch resizing of entire folders with per-preset width, height, and fit modes.
* Lossless compression for PNG and WebP with a live preview of the size reduction.
* Format conversion between JPEG, PNG, WebP, AVIF, and BMP from a single queue.
* Drag-and-drop queue with per-file overrides before a job starts.
* Output rules that write converted files to a mirrored or flat target folder.
* EXIF and metadata stripping toggle applied across an entire batch.
* Command-line runner that replays any saved preset on a folder for scripting.
* Portable settings file that can be copied between Windows machines.

## Migration from previous versions

Version 2026.2 keeps the 2025.x preset format readable, but the legacy palette index (`palette.idx`) is no longer written and the IE6-safe PNG8 fallback has been dropped from the Export menu. Anyone who relied on that fallback should switch their preset to standard PNG8 or WebP. The settings directory moved from `%APPDATA%\Pixie\config` to `%LOCALAPPDATA%\PinnaclePixie\config` so roaming profiles stay small.

To upgrade, close any running batch, open Settings, then use Import Presets to point at your old `%APPDATA%\Pixie\config\presets.json` file. Pinnacle Pixie copies the presets into the new location and leaves the original untouched, so you can verify the import before deleting the old folder. Batch history is not migrated and starts fresh after the upgrade.

## FAQ

### Can I run the same preset from a scheduled task?

Yes. Save the preset in the app, then call `PinnaclePixie.exe --preset "Name" --input "C:\Path"` from Task Scheduler. The command-line runner uses the same codec stack as the GUI.

### Does batch conversion overwrite my originals?

No. Output always goes to the target folder defined in the preset, and the app refuses to write into a folder that contains the source files unless you explicitly enable in-place mode.
​
### How are WebP quality settings handled per preset?

Each preset stores its own quality value, and the WebP slider in the Batch Convert dialog overrides the global default when a job starts. Presets created before 2026.2 inherit the global value until edited.

### Why does a .heic file fail to convert on some machines?
​
HEIC decoding depends on the Windows HEIF Image Extensions package. If it is missing, Pinnacle Pixie falls back to the built-in decoder and reports the file as unsupported rather than failing silently.

## Notes

Pinnacle Pixie is an independent Windows utility and is not affiliated with Microsoft, Google, or the WebP, PNG, or AVIF standards bodies. Codec libraries are used under their respective open source licenses, acknowledged in the About dialog. Windows is a trademark of Microsoft Corporation.

<!-- m:8d834828a8 -->
