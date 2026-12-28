<p align="center">
  <img src="brand/hopdrop-icon.svg" width="88" alt="Hopdrop logo">
</p>

<h1 align="center">Hopdrop</h1>

<p align="center">
  Send files, folders and text between your devices, on the same network or not.<br>
  Encrypted end to end between apps. No account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/thisiskurubaran/Hopdrop/actions/workflows/build.yml"><img src="https://github.com/thisiskurubaran/Hopdrop/actions/workflows/build.yml/badge.svg?branch=main" alt="Build status"></a>
  <a href="https://github.com/thisiskurubaran/Hopdrop/releases"><img src="https://img.shields.io/badge/release-0.1.1-2746E8" alt="Release 0.1.1"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2746E8" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/core-Rust-10163A?logo=rust&logoColor=white" alt="Core written in Rust">
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-FFC53D" alt="Pull requests welcome"></a>
</p>

<p align="center">
  <a href="https://thisiskurubaran.github.io/Hopdrop/">Website</a> ·
  <a href="https://github.com/thisiskurubaran/Hopdrop/releases">Downloads</a> ·
  <a href="docs/usage.md">Usage</a> ·
  <a href="docs/building.md">Building</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img src="site/public/screens/send.webp" width="220" alt="Choosing what to send on Android">
  <img src="site/public/screens/moving.webp" width="220" alt="A transfer in progress on Android">
  <img src="site/public/screens/receive.webp" width="220" alt="The receive screen on Android">
</p>

## Features

- **Any network.** Direct when possible, through an encrypted relay when not.
- **Resumes.** A dropped transfer continues where it stopped.
- **Verified.** Between apps, files are saved only after they match their BLAKE3 hash.
- **You decide.** Accept everything, only some files, or ask new devices for a PIN.
- **No app needed.** Share with, or receive from, any browser through a web link.
- **33 languages** in the Apple and Android apps.

## Platforms

| Platform | Needs | Status |
|---|---|---|
| Android | Android 7 | [Download the APK of 0.1](https://github.com/thisiskurubaran/Hopdrop/releases/download/v0.1/Hopdrop-0.1-android.apk), or [join the test on Google Play](https://thisiskurubaran.github.io/Hopdrop/test/). The fixes of 0.1.1 follow |
| iPhone and iPad | iOS or iPadOS 18 | Build from source |
| Mac | macOS 15, Apple silicon | [Download the DMG](https://github.com/thisiskurubaran/Hopdrop/releases/download/v0.1.1/Hopdrop-0.1.1-mac.dmg). Not notarized yet, so [allow it once](https://support.apple.com/guide/mac-help/mh40616/mac) |
| Windows | Windows 10 (1809), 64-bit | [Download the ZIP](https://github.com/thisiskurubaran/Hopdrop/releases/download/v0.1.1/Hopdrop-0.1.1-windows-x64.zip). Early version, not signed yet |
| Command line | macOS, Linux or Windows | Build from source |

## Quick start

With a current stable [Rust](https://rustup.rs), install the command line:

```sh
git clone https://github.com/thisiskurubaran/Hopdrop.git
cd Hopdrop
cargo install --path cli
```

Then send something:

```sh
hopdrop send photo.jpg                   # shows a code to scan
hopdrop send photo.jpg --to "Pixel 9"    # asks a nearby device
hopdrop receive --to ~/Downloads         # waits for others to send
hopdrop link report.pdf --pin            # shares through a web page
```

[Usage](docs/usage.md) has every command. [Building](docs/building.md) covers the apps.

## Project layout

| Folder | What it holds |
|---|---|
| `core/` | Identity, pairing, discovery, transfers and web links |
| `cli/` | The command line |
| `bridge/` | JSON interface between the core and every app |
| `apple/` | iPhone, iPad and Mac app (SwiftUI) |
| `android/` | Android app (Jetpack Compose) |
| `windows/` | Windows app (WinUI) |
| `lang/` | Translations, one file per language |
| `site/` | Website |

Connections run on [iroh](https://github.com/n0-computer/iroh). See
[Architecture](docs/architecture.md) for how it works.

## Status

0.1.1 is an early version. Read the [known limits](docs/limits.md) before you rely on it.

## Contributing

Bug reports, translations and code are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).
Report security problems privately, as [SECURITY.md](SECURITY.md) explains.

## License

You can reuse this code, also in commercial projects: use it, change it, share it and
sell it. Keep the copyright line and the [MIT license](LICENSE) with it.
