<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="" />

# 積もり · Tsumori

**A calm time tracker for Windows, built around nested contexts.**

[![CI](https://github.com/adxria/tsumori/actions/workflows/ci.yml/badge.svg)](https://github.com/adxria/tsumori/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-ff8f70.svg)](LICENSE)

<img src="docs/screenshot.jpg" alt="Tsumori tracking time on Motion / After Effects / Learning" width="860" />

</div>

*Tsumori* (積もり) comes from 積もる, *to pile up*, the way snow settles layer by layer. That's how time behaves here: small sessions settle into contexts, and every layer adds up into the one above it. Read with different characters, the same word (つもり) means *intention*, which is the other half of tracking time well.

## Features

- **Nested contexts.** Organise time as deep as you like, e.g. *Motion → After Effects → Learning*. Time on a subcontext adds up through every level above it, while each context keeps its own direct time.
- **Today, week and all time.** Every context shows its total for the range you pick, live while a timer runs.
- **Timer that survives anything.** Tracking is stored as a start time, so it keeps counting when the window is closed, the app quits or the computer is off, until you stop it.
- **Lives in the tray.** Closing the window keeps Tsumori running. The tray shows what you're tracking and starts or stops the timer with one click.
- **Timeline.** See each day as a timeline. Drag on empty space to add an entry, drag an entry to move it, drag its edges to change its length, click it to edit.
- **Focus breaks.** Choose a share, say 20%, and every stretch of focused time earns a break of that length. Take it whenever you like; when it ends you get a notification and a soft chime, plus a one-click way back to what you were doing.
- **Insights.** Week, month and year charts by top-level context, with a full breakdown of where the time went.
- **Quick switch.** <kbd>Ctrl</kbd>+<kbd>K</kbd> opens a palette to jump to any context or command.
- **Your data, on your machine.** Everything is stored in a single JSON file, written atomically, with a daily backup of the last two weeks. Export and import full backups, or export entries as CSV.
- **Start with Windows**, quietly in the tray.

## Install

Download the latest installer from [Releases](https://github.com/adxria/tsumori/releases) and run it. It installs for the current user, so no administrator rights are needed. Tsumori uses WebView2, which ships with Windows 11.

## Keyboard

| Keys | Action |
| --- | --- |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Switch context or run a command |
| <kbd>Ctrl</kbd>+<kbd>N</kbd> | Add an entry |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |
| <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Track, Timeline, Insights |
| <kbd>←</kbd> <kbd>→</kbd> <kbd>T</kbd> | Previous day, next day, today (timeline) |

## How time adds up

Each entry belongs to one context (or none). A context's total is its own time plus the totals of everything below it:

```
Motion            5:40   ← 0:00 own + 5:40 from After Effects
└ After Effects   5:40   ← 3:00 own + 2:40 from Learning
  └ Learning      2:40
```

Deleting a context lets you choose: keep its time (it moves to the parent, so the totals above don't change) or delete the whole branch with its time.

## Data and backups

Data lives in `%APPDATA%\io.github.adxria.tsumori\`:

- `tsumori.json`: all contexts, entries and settings.
- `backups/`: one snapshot per day for the last 14 days, plus a copy taken before every import.

Exports use the same format, so a backup moves cleanly between machines and versions. Imports are checked and repaired before they replace anything, and files from a newer version are refused rather than misread.

## Building from source

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for Windows.

```powershell
npm install
npm run tauri dev     # run with hot reload
npm run tauri build   # build the installer into src-tauri/target/release/bundle
```

`npm run dev` serves the interface alone in a browser with sample data, which is handy for design work.

### Architecture

- **Tauri 2** with a **Rust** core (`src-tauri/`). The core owns the data, applies every change, saves it and broadcasts the new state, so the window and the tray always agree. Breaks are timed by the core, so they end on time even with the window hidden.
- **Svelte 5** interface (`src/`), drawn by the system WebView2. Rendering, DPI scaling and GPU compositing are handled by the platform, not by this project.

## License

[MIT](LICENSE)
