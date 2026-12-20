<p align="center">
  <img src="src/assets/branding/handy-cloud-logo.svg" width="112" height="112" alt="Handy Cloud logo">
</p>

<h1 align="center">Handy Cloud</h1>

<p align="center">
  <strong>Cloud-powered speech-to-text for your desktop. No local AI model. Bring your own API key.</strong>
</p>

<p align="center">
  <a href="https://github.com/valthvn/handy-cloud/actions/workflows/build-prerelease.yml">
    <img src="https://github.com/valthvn/handy-cloud/actions/workflows/build-prerelease.yml/badge.svg" alt="Build and update pre-release">
  </a>
  <a href="https://github.com/valthvn/handy-cloud/releases/tag/pre-release">
    <img src="https://img.shields.io/badge/release-pre--release-4FAFE8" alt="Pre-release">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-2F7FB8.svg" alt="License: MIT">
  </a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-4FAFE8" alt="Platforms: Windows, macOS, Linux">
</p>

Handy Cloud is a focused, cloud-only fork of [Handy](https://github.com/cjpais/Handy). It keeps Handy's shortcut-first dictation workflow while removing every local transcription engine. Press a shortcut, speak, and paste the transcript into the active application. Audio is captured locally, encoded as 16 kHz mono WAV, and sent to the transcription provider you choose with your own API key.

<p align="center">
  <img src="docs/screenshots/settings-dark.png" width="860" alt="Handy Cloud settings window">
</p>

## Why Handy Cloud?

- **Bring your own provider** - choose OpenAI, Google Gemini, Groq, Mistral, xAI (Grok), Deepgram, AssemblyAI, ElevenLabs, or any OpenAI-compatible endpoint.
- **No local model overhead** - no Whisper, Parakeet, VAD, or other inference models are downloaded or executed on your computer.
- **Works where you type** - global shortcuts, configurable hold/toggle behavior, automatic paste, and clipboard fallback.
- **Local history and controls** - keep transcript history and recordings locally with configurable retention.
- **Optional post-processing** - clean transcripts with a separate LLM provider if you want extra punctuation, formatting, or filler-word removal.
- **Cross-platform and open source** - one Tauri application for Linux, Windows, and macOS, licensed under MIT.

## How It Works

1. **Press** your configured keyboard shortcut, or toggle recording on and off.
2. **Speak** while Handy Cloud records from your selected microphone.
3. **Release** the shortcut, or toggle it off, to finish the recording.
4. **Transcribe** the audio through your selected cloud provider. Recordings are encoded as 16 kHz mono WAV and long clips are split safely into chunks.
5. **Paste** the returned transcript into the active application and keep a local copy in History.

No speech-to-text model runs locally. The application only needs network access to the provider you configure.

## Features

- Configurable global shortcuts with Hold, Toggle, and Hold or Toggle modes.
- Automatic paste, clipboard restoration, and optional auto-submit behavior.
- Local microphone capture with input-device, channel, gain, and mute controls.
- Transcript history with local audio playback and retention settings.
- Optional recording overlay, tray/menu-bar controls, autostart, and audio feedback.
- Built-in provider setup with provider-specific API-key links and model selection.
- Saved credentials and model choices are kept per provider.
- Optional LLM post-processing using OpenAI, Anthropic, OpenRouter, Z.AI, Groq, Cerebras, AWS Bedrock (Mantle), or a custom OpenAI-compatible endpoint.
- Headless file transcription through the command line.

## Supported Transcription Providers

| Provider          | Default model               | Other built-in models                                          |
| ----------------- | --------------------------- | -------------------------------------------------------------- |
| OpenAI            | `gpt-4o-mini-transcribe`    | `gpt-4o-transcribe`, `whisper-1`                               |
| Google Gemini     | `gemini-transcribe-1`       | `gemini-2.5-flash`, `gemini-2.5-pro`                           |
| Groq              | `whisper-large-v3-turbo`    | `whisper-large-v3`                                             |
| Mistral           | `voxtral-mini-transcribe-3` | `voxtral-small-transcribe-3`, `voxtral-mini-transcribe-latest` |
| xAI (Grok)        | `grok-voice-transcribe-2.0` | -                                                              |
| Deepgram          | `nova-3`                    | `nova-2`, `enhanced`, `base`                                   |
| AssemblyAI        | `assemblyai-stt-3-7`        | `universal-2`                                                  |
| ElevenLabs        | `scribe_v3`                 | `scribe_v2`                                                    |
| Custom OpenAI API | User-defined                | Editable base URL and model for OpenAI-compatible servers      |

> Model availability depends on your provider account and region. The model list in **Settings > Cloud** follows the built-in provider configuration.

## Quick Start

### 1. Download

Download the latest packages from the [pre-release page](https://github.com/valthvn/handy-cloud/releases/tag/pre-release):

| Platform            | Package                 |
| ------------------- | ----------------------- |
| Linux x86_64        | `.deb` and `.AppImage`  |
| Windows x86_64      | NSIS installer (`.exe`) |
| macOS Apple Silicon | `.dmg` (`aarch64`)      |
| macOS Intel         | `.dmg` (`x64`)          |

### 2. Install

**Linux**

Install the Debian package with APT so dependencies are resolved automatically:

```bash
sudo apt install ./Handy.Cloud_*_amd64.deb
```

Or run the AppImage:

```bash
chmod +x Handy.Cloud_*_amd64.AppImage
./Handy.Cloud_*_amd64.AppImage
```

If your system does not have FUSE available, run the AppImage with `--appimage-extract-and-run`.

**macOS**

Open the `.dmg` and drag Handy Cloud into Applications. The pre-release builds are not signed with a paid Apple Developer certificate, so macOS may require **System Settings > Privacy & Security > Open Anyway** on first launch.

**Windows**

Run the `.exe` installer. The pre-release builds are not code-signed, so Windows SmartScreen may show a warning on first launch.

### 3. Configure a provider

On first launch, Handy Cloud opens the onboarding flow:

1. Pick your spoken languages.
2. Choose a transcription provider.
3. Paste your API key and select a model.
4. Grant the microphone and accessibility permissions required by your operating system.

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/onboarding-welcome-dark.png" width="400" alt="Handy Cloud onboarding welcome screen"></td>
    <td align="center"><img src="docs/screenshots/onboarding-provider-dark.png" width="400" alt="Handy Cloud provider setup screen"></td>
  </tr>
  <tr>
    <td align="center">First-run welcome and language selection</td>
    <td align="center">Cloud provider and API-key setup</td>
  </tr>
</table>

You can change the provider, API key, model, or custom endpoint later in **Settings > Cloud**.

<p align="center">
  <img src="docs/screenshots/cloud-dark.png" width="760" alt="Handy Cloud provider settings">
</p>

## Privacy and Data Handling

- **No local AI models** - Handy Cloud does not bundle or download Whisper, Parakeet, VAD, or any other local inference model.
- **API keys stay local** - keys are stored in Handy Cloud's local settings store, redacted from diagnostic output, and sent only to the provider they belong to.
- **Audio is local until transcription** - recordings are stored locally according to your retention settings. During dictation, the WAV clip is sent to your selected transcription provider.
- **Post-processing is optional** - if enabled, the transcript is sent to the LLM provider you configure for cleanup.
- **Provider policies apply** - audio, transcripts, retention, quotas, and billing are governed by the provider you choose. Review that provider's privacy policy before sending sensitive audio.

Handy Cloud never ships API keys in the repository or release packages. Do not use a shared key on an untrusted machine.

## Command Line

The installed CLI binary is `handy`.

```bash
handy --toggle-transcription       # Toggle recording on/off
handy --toggle-post-process       # Toggle recording with post-processing
handy --cancel                     # Cancel the current operation
handy --start-hidden               # Start without showing the main window
handy --no-tray                    # Start without a tray/menu-bar icon
handy --debug                      # Enable verbose logging
```

Transcribe a WAV file headlessly through the configured cloud provider:

```bash
handy --transcribe-file recording.wav
handy --transcribe-file recording.wav --json
```

The file must be WAV (16 kHz mono PCM is recommended), and the configured provider API key must be available in the application settings.

## Development

### Prerequisites

- Rust stable
- [Bun](https://bun.sh/)
- Tauri 2 system dependencies for your platform

On Linux, install GTK 3, WebKitGTK 4.1, ALSA, and the usual Tauri build tooling. See [BUILD.md](BUILD.md) for platform details.

### Run locally

```bash
bun install
bun run tauri dev
```

### Checks

```bash
bun run build
bun run lint
bun run check:translations
bun run check:color-fallbacks
bun run test:keyboard
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

### Project layout

- `src-tauri/src/managers/cloud_transcription.rs` - provider HTTP clients, WAV encoding, chunking, and response cleanup.
- `src-tauri/src/managers/audio.rs` - microphone capture and recording pipeline.
- `src-tauri/src/settings.rs` - persisted settings, built-in providers, models, and credentials.
- `src-tauri/src/actions.rs` - shortcut to recording, cloud transcription, post-processing, and paste pipeline.
- `src/components/cloud/CloudProviderForm.tsx` - shared provider, key, model, and endpoint form.
- `src/components/settings/cloud/CloudSettings.tsx` - Cloud settings page.
- `src/components/onboarding/` - first-run setup flow.

See [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## Automated Pre-release Builds

The GitHub Actions workflow [Build and update pre-release](https://github.com/valthvn/handy-cloud/actions/workflows/build-prerelease.yml) compiles all desktop targets on every push to `main`, every pull request, and manual dispatches:

| Platform            | Runner         | Artifact               |
| ------------------- | -------------- | ---------------------- |
| Linux x86_64        | Ubuntu 24.04   | `.deb` and `.AppImage` |
| Windows x86_64      | Windows Server | NSIS `.exe`            |
| macOS Intel         | macOS 15 Intel | `.dmg`                 |
| macOS Apple Silicon | macOS 15 ARM64 | `.dmg`                 |

Pull requests compile all four targets without publishing. Successful `main` builds replace the single [`pre-release`](https://github.com/valthvn/handy-cloud/releases/tag/pre-release) tag with fresh installers for every platform.

Release builds are not signed with paid platform certificates. Expect Gatekeeper warnings on macOS and SmartScreen warnings on Windows.

## Linux Notes

- **Wayland global shortcuts:** create a custom desktop shortcut that runs `handy --toggle-transcription`. On GNOME use **Settings > Keyboard > Custom Shortcuts**; on KDE use **System Settings > Shortcuts > Custom Shortcuts**; on Sway/i3 or Hyprland bind the same command in your compositor configuration.
- **Text insertion:** install `wtype` or `dotool` for Wayland, or `xdotool` for X11. Without one of these tools, paste behavior can be unreliable on Wayland.
- **Default paste method:** new Linux installs use **Clipboard (Shift+Insert)**, which works in both regular GUI applications and terminals.
- **AppImage:** if FUSE is unavailable, use `./Handy.Cloud_*.AppImage --appimage-extract-and-run` or install the `.deb` package.
- **Recording overlay:** disabled by default on Linux because some compositors treat it as the active window and interfere with paste. It can be enabled in **Settings > Advanced**.

## Credits and License

Handy Cloud is derived from [Handy](https://github.com/cjpais/Handy) by CJ Pais and contributors, released under the [MIT License](LICENSE). Provider names, model names, and trademarks belong to their respective owners.

Handy Cloud is an independent fork and is not affiliated with or endorsed by the upstream Handy project or any transcription provider.
