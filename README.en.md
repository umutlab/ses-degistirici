# Ses Değiştirici (Voice Changer)

**A simple, free voice changer for Windows.** Talk into your microphone and your voice instantly
becomes deeper, thinner or a girl's voice. Works with Discord, games and recording.

[Türkçe](README.md)

<p align="center">
  <img src="docs/screenshots/english.png" alt="Main window in English — Deep mode" width="300">
  &nbsp;&nbsp;
  <img src="docs/screenshots/canli_kiz_sesi.png" alt="Live on, Girl voice mode" width="300">
</p>

## What it does

| Mode | Your voice |
|---|---|
| **Man** | Fully deep male voice |
| **Deep** | A bit deeper |
| **Thin** | A bit thinner |
| **Girl** | Girl's voice — natural, not a "chipmunk" |
| **Off** | Your own voice |

- The **Intensity** slider sets how strong the effect is.
- Press **Go live** and your changed voice goes to Discord and games.
- **Record** saves your changed voice as a WAV file (`Documents\Ses Değiştirici`).
- **Hear myself** plays your changed voice in your headphones.
- While you talk, the pitch of your own voice and of the voice being sent are shown on screen.
- Shortcuts: `1`–`5` pick a mode, `Space` toggles live.
- Turkish and English interface. No internet connection, no data collection.

## Setup

1. **Install VB-Cable** (free virtual audio cable): <https://vb-audio.com/Cable/> — restart your PC
   afterwards. *Not needed if you only record.*
2. Download `SesDegistirici-...-windows.zip` from [Releases](../../releases), extract it and run
   `SesDegistirici.exe`. It is a single file; nothing to install.
3. **Discord** → Settings → Voice & Video → **Input Device: `CABLE Output`**. In the app make sure
   Output is `CABLE Input` and go live.

### "Windows protected your PC"

The app is not code-signed, so Windows SmartScreen may warn you. Click **More info → Run anyway**.
All source code is in this repository.

## How it works

The app finds the vibration period of your voice, takes each period as a small grain and lays the grains out
again at the spacing of the new pitch (PSOLA). Grains are also read faster or slower, which moves the
**timbre** (formants) independently of pitch, so the girl voice does not turn into a "chipmunk". The engine's
delay depends on your pitch: about 12 ms at 200 Hz and 25 ms at 100 Hz. Microphone to output is roughly
40–60 ms in total.

Built with Rust, Windows WASAPI and egui.

## Development

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
cargo run --release
```

```powershell
cargo test
```

## License

[MIT](LICENSE). VB-Cable is a product of VB-Audio Software and is not part of this project.
