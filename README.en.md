<div align="center">
  <a id="top"></a>
  <img src="docs/banner.jpg" width="100%" alt="YaShuz — Native Rust Yandex Music Client" />
  <br /><br />
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat-square&labelColor=141414&color=FED42B&label=release" alt="Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat-square&labelColor=141414&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/stargazers"><img src="https://img.shields.io/github/stars/Workoug23123/YaShuz?style=flat-square&logo=github&labelColor=141414&color=F59E0B&label=stars" alt="Stars" height="22"></a>&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-52525B?style=flat-square&labelColor=141414" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/actions/workflows/macos-dmg.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/macos-dmg.yml?style=flat-square&labelColor=141414&label=macOS" alt="macOS Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/windows.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/windows.yml?style=flat-square&labelColor=141414&label=Windows" alt="Windows Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/linux.yml?style=flat-square&labelColor=141414&label=Linux" alt="Linux Build" height="20"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/badge/Download-macOS%20%7C%20Windows%20%7C%20Linux-FED42B?style=for-the-badge&labelColor=141414" alt="Download YaShuz" height="30"></a>
  </p>
  <p>
    <a href="#installation"><b>Install</b></a> ·
    <a href="#why-yashuz">Comparison</a> ·
    <a href="#audio-engine">Audio</a> ·
    <a href="#themes">12 Themes</a> ·
    <a href="#integrations">Integrations</a> ·
    <a href="#keyboard-shortcuts">Shortcuts</a> ·
    <a href="#faq">FAQ</a> ·
    <a href="CHANGELOG.md">Changelog</a> ·
    <a href="README.md"><b>Русский</b></a>
  </p>
</div>

<br />

A background music player shouldn't eat half a gigabyte of RAM, spin up your fans, or take five seconds to launch. **YaShuz** is a native desktop Yandex Music client written in **Rust** with GPU-accelerated rendering (**Slint + Skia**). It weighs **~10–14 MB**, starts in a fraction of a second, and releases memory cleanly when minimized to the tray.

> [!NOTE]
> Unofficial open-source Yandex Music client. Not affiliated with Yandex LLC. An active Yandex Plus subscription is required for playback.

## Installation

### One-line install & update

**macOS** *(auto-detects Apple Silicon / Intel and clears Gatekeeper quarantine)*:
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
```

**Windows** *(PowerShell — downloads and launches the latest `x86_64` installer)*:
```powershell
irm https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-windows.ps1 | iex
```

**Linux** *(auto-detects `.deb` for Ubuntu/Debian or `.rpm` for Fedora/openSUSE)*:
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-linux.sh | sh
```

<details>
<summary><b>Manual downloads from Releases & Homebrew Cask</b></summary>

<br />

Grab a prebuilt package from **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Platform | Package | Size | Install |
|---|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | ~10 MB | Drag `YaShuz.app` into `/Applications` |
| **macOS** (Intel x86_64) | `YaShuz-*-x86_64.dmg` | ~12 MB | Drag `YaShuz.app` into `/Applications` |
| **Windows** (x86_64) | `YaShuz-*-windows-x86_64-setup.exe` | ~11 MB | Run the setup wizard |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | ~13 MB | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | ~14 MB | `sudo dnf install ./yashuz-*.x86_64.rpm` |

A Homebrew Cask manifest is also available at [`Casks/yashuz.rb`](Casks/yashuz.rb).

</details>

> [!TIP]
> **First launch in 30 seconds:** 1) Install YaShuz → 2) Enter the device code at [`ya.ru/device`](https://ya.ru/device) → 3) Open **Settings** (`Cmd+,` / `Ctrl+,`) to pick one of the 12 themes and an **AutoEq** profile for your headphones.

## Why YaShuz

<div align="center">
  <img src="docs/compare.jpg" width="100%" alt="YaShuz (Rust) vs Official Client (Electron)" />
</div>

## Audio Engine

<div align="center">
  <img src="docs/audio.jpg" width="100%" alt="YaShuz Lossless 24-bit Audio Pipeline" />
</div>

- **10-band `f64` TDF-II equalizer** with **31 presets**, including **12 AutoEq headphone profiles** (`AirPods Pro 2/3`, `AirPods Max`, `Sony WH-1000XM4/XM5`, `Sennheiser HD 650`, `DT 770 Pro`, `ATH-M50x`, `Galaxy Buds2 Pro`, `Harman IEM`, and more).
- **24-bit Lossless FLAC with CRC verification**, automatic 16-bit DAC upgrade to `F32`/`I32` at native sample rate, per-channel High-Pass TPDF dithering, 5 ms click-free seek micro-fade, and Bauer Crossfeed.
- **Sleep timer** with 15-second fade-out, `0.75×`–`2.0×` playback speed, live audio device switching, and instant audio stream release on pause.

## Themes

<div align="center">
  <img src="docs/themes.jpg" width="100%" alt="12 built-in themes and personalization" />
</div>

## Integrations

<div align="center">
  <img src="docs/platforms.jpg" width="100%" alt="Native macOS, Windows, Linux integrations and ecosystem" />
</div>

### Library & Playlist Power Tools
- **Drag-and-drop track reordering** in your playlists with instant server sync.
- **Auto-match unavailable tracks**, **anti-censorship** (finds explicit versions automatically), and manual local `FLAC`/`MP3`/`M4A` binding.
- **AI-music filter** in My Wave via `slopless.art` and synced karaoke lyrics fallback from **LRCLib**.
- **Offline playback** for downloaded tracks, `.m3u8` / `.csv` playlist export, A–B loop, local listening stats, **Last.fm** scrobbling, and **Discord Rich Presence**.

## Keyboard Shortcuts

| Action | macOS | Windows / Linux |
|---|---|---|
| Search / Settings | `Cmd + F` / `Cmd + ,` | `Ctrl + F` / `Ctrl + ,` |
| My Wave / Collection / Search / History | `Cmd + 1..4` | `Ctrl + 1..4` |
| Back / Forward | `Cmd + [` / `Cmd + ]` | `Ctrl + [` / `Ctrl + ]` |
| Equalizer / Shortcuts | `Cmd + E` / `Cmd + /` | `Ctrl + E` / `Ctrl + /` |
| Play-Pause / Next / Prev / Mute / Fullscreen | `K` / `N` / `P` / `M` / `W` | `K` / `N` / `P` / `M` / `W` |
| Playback speed | `[` / `]` | `[` / `]` |
| UI scale (`85%`–`130%` / `100%`) | `Cmd + =` / `-` / `0` | `Ctrl + =` / `-` / `0` |

<details>
<summary><b>CLI control (Shortcuts / Raycast / scripts)</b></summary>

```bash
yashuz play | pause | toggle | next | prev | like | dislike | mute
```
Commands are sent to the running instance over a local `0600` IPC socket without spawning a second window.

</details>

## FAQ

<details>
<summary><b>macOS says "YaShuz.app is damaged"</b></summary>

Builds are not signed with a paid Apple Developer certificate. After moving to `/Applications`, clear the Gatekeeper quarantine attribute:
```bash
xattr -cr "/Applications/YaShuz.app"
```
Or install via the one-line command above — it handles this automatically.
</details>

<details>
<summary><b>Is signing in with my Yandex account safe?</b></summary>

Sign-in uses the official device code flow at `ya.ru/device` — the app never sees your password. Tokens are stored in your OS keychain (Keychain / DPAPI / Secret Service), zeroized in RAM on exit, scrubbed from logs, and sent strictly over TLS 1.2+ to `yandex.ru` / `yandex.net`. See [`SECURITY.md`](SECURITY.md) for details.
</details>

<details>
<summary><b>No audio on Linux with PipeWire</b></summary>

Install `pipewire-alsa` and restart YaShuz.
</details>

<details>
<summary><b>Where are settings, cache, and logs stored?</b></summary>

| OS | Data directory (`config.json`, `log.txt`, cache) |
|---|---|
| **macOS** | `~/Library/Application Support/YaShuz/` |
| **Windows** | `%APPDATA%\YaShuz\` |
| **Linux** | `~/.config/YaShuz/` |

Your OAuth token is never stored in `config.json` — it lives in the OS secure credential store.
</details>

## Building from Source

Requires **Rust 1.101+**:

```bash
git clone https://github.com/Workoug23123/YaShuz.git
cd YaShuz

# macOS (.app + .dmg)
./tools/build_dmg.sh

# Windows (x86_64)
cargo build --release --target x86_64-pc-windows-msvc

# Linux (x86_64)
cargo build --release
```

## Contributing & License

Found a bug or have an idea? Open a ticket in **[Issues](https://github.com/Workoug23123/YaShuz/issues/new/choose)**.

- Contributing guide: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Security & token handling: [`SECURITY.md`](SECURITY.md)
- Architecture overview: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Release history: [`CHANGELOG.md`](CHANGELOG.md)
- License: **GPL-3.0-only** ([`LICENSE`](LICENSE))

<br />

<div align="center">
  <sub>If YaShuz saves your RAM — consider leaving a ⭐ · <a href="#top">Back to top ↑</a></sub>
</div>
