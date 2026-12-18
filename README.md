<div align="center">

<img src="./assets/wizard_cat.png" width="128" alt="MochiBreak — pixel-art calico wizard cat mascot">

# MochiBreak

<h3>Cozy desktop stretch &amp; break reminder in pure Rust with a pixel-art wizard cat</h3>

<p>
<strong>stretch cycle</strong> · <strong>custom reminders</strong> · <strong>native popup</strong> ·
<strong>6 cozy themes</strong> · <strong>system tray</strong> · <strong>global hotkeys</strong>
</p>

<p>
<strong>Read this in other languages</strong><br>
<a href="README.md">🇺🇸 English</a> ·
<a href="README.ru.md">🇷🇺 Русский</a>
</p>

<p>
<img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&amp;logo=rust&amp;logoColor=white">
<img alt="eframe / egui 0.31" src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-22D3EE?style=flat-square">
<img alt="Windows" src="https://img.shields.io/badge/platform-Windows-A78BFA?style=flat-square&amp;logo=windows&amp;logoColor=white">
<a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3FB950?style=flat-square"></a>
</p>

<p>
<a href="#stack">Stack</a> ·
<a href="#highlights">Highlights</a> ·
<a href="#themes">Themes</a> ·
<a href="#global-hotkeys">Hotkeys</a> ·
<a href="#quick-start">Quick Start</a> ·
<a href="#architecture">Architecture</a>
</p>

</div>

---

<table>
  <tr>
    <td>
      <strong>Stay healthy without breaking your flow.</strong><br>
      MochiBreak is a lightweight, single-binary Rust desktop app that reminds you to stand up, stretch, rest your eyes, and take short breaks — powered by a custom pixel-cozy UI, native Windows popups, system tray integration, and global hotkeys.
    </td>
  </tr>
</table>

## Stack

| Core | Interface | Audio | Windows Integration |
|:--|:--|:--|:--|
| **Rust 2021**<br>Single native binary | **eframe / egui 0.31**<br>Custom pixel-bevel themes | **rodio** + WinMM<br>MP3 · WAV · OGG · FLAC | **windows-sys 0.59**<br>Tray · Native GDI Popup · Global Hotkeys |

## Highlights

- **Smart default stretch cycle** — alternates between a 30-minute *"Stand up & stretch"* nudge and a 30-minute *"Stretch & recharge"* reminder with a built-in **5-minute break timer**, repeating automatically.
- **Fully customizable cycle** — edit durations, titles, tips, break lengths, and mascot moods per step; add, reorder, toggle, or reset steps anytime in the **Cycle** tab.
- **Custom reminders** — create independent reminders by **interval** (e.g., *drink water every 45 min*, *eye exercise every 20 min*), **daily time** (e.g., *every day at 14:00*), or **one-shot timer**, each with optional break duration, notes, and its own sound.
- **Native corner popup notifications** — themed Win32 GDI overlay popup that lets you start a break, mark done, snooze, or open the main window without stealing focus unnecessarily.
- **Built-in chimes & custom audio** — ships with two embedded notification sounds (**Default Chime** and **SunHop**), plus support for importing your own **WAV, MP3, OGG, or FLAC** files with preview and volume control.
- **System tray background mode** — closing the window (`×`) minimizes MochiBreak to the Windows system tray with live remaining-time hover tooltips, left-click restore, and a right-click quick menu (*Open*, *Start/Pause*, *5 min Break*, *Sound*, *Exit*).
- **Global & in-app hotkeys** — work system-wide on Windows even when minimized, with one-click interactive keybinding recording in Settings.

## Themes

Switch between 6 handcrafted pixel-cozy palettes from the header quick-toggle or **Settings**:

| Theme | Mode | Palette |
|:--|:--|:--|
| **Sakura Milk** (`Клубничный моти`) | Light | Soft strawberry cream & rose accents |
| **Matcha Cream** (`Матча-латте`) | Light | Warm parchment & sage matcha greens |
| **Peach Sorbet** (`Персиковое облако`) | Light | Warm wood, parchment & peach tones |
| **Sky Mint** (`Небесная мята`) | Light | Crisp sky blues & fresh mint highlights |
| **Lavender Night** (`Лавандовый сон`) | Dark | Deep twilight plum & soft lavender |
| **Midnight Mocha** (`Полночный котик`) | Dark | Cozy dark espresso & warm amber |

## Global Hotkeys

All shortcuts are customizable in **Settings → Hotkeys**:

| Default Shortcut | Action |
|:--|:--|
| `Ctrl + Alt + Space` | Start / Pause timer |
| `Ctrl + Alt + R` | Reset current timer |
| `Ctrl + Alt + N` | Skip to next cycle step |
| `Ctrl + Alt + Z` | Snooze active reminder (`+5 min`) |
| `Ctrl + Alt + B` | Start a break immediately |
| `Ctrl + Alt + M` | Mute / Unmute notification sound |
| `Ctrl + Alt + H` | Show / Hide main window |

## Quick Start

### Ready-to-run binary (Windows)

Run `MochiBreak.exe` directly from the repository root — no installer or console window required.

### Build from source

Prerequisites: **Rust** toolchain (edition 2021).

```powershell
git clone https://github.com/beerluvvv/MochiBreak.git
cd MochiBreak
cargo run --release
```

### Local data & config

Settings, custom cycles, reminders, and imported audio files are automatically persisted to:

```text
%APPDATA%\MochiBreak\MochiBreak\data
```

## Architecture

```text
src/
├── main.rs        # Native eframe entry point, window icon & Cyrillic font setup
├── app.rs         # Main egui application state, tabs (Timer / Cycle / Reminders / Settings)
├── scheduler.rs   # Cycle & reminder scheduling engine, snooze & break countdowns
├── config.rs      # Persistent JSON config, themes, hotkeys & default routine definitions
├── theme.rs       # 6 pixel-bevel ThemePalette implementations & custom egui styling
├── mascot.rs      # Animated wizard-cat mascot renderer & window/tray icon generator
├── popup.rs       # Native Win32 GDI corner notification popup with quick actions
├── audio.rs       # Background audio engine (embedded MP3 chimes + custom WAV/MP3/OGG/FLAC)
├── tray.rs        # Windows Shell_NotifyIcon system tray integration & context menu
└── hotkeys.rs     # Global Win32 RegisterHotKey listener & in-app shortcut matcher
```

## License

Released under the [MIT License](LICENSE).
