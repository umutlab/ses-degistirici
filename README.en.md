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
- Press **LIVE** and your changed voice goes to Discord and games.
- **RECORD** saves your changed voice as a WAV file (`Documents\Ses Değiştirici`).
- **Hear myself** plays your changed voice in your headphones.
- Shortcuts: `1`–`5` pick a mode, `Space` toggles live.
- Turkish and English interface. No internet connection, no data collection.

## Setup

1. **Install VB-Cable** (free virtual audio cable): <https://vb-audio.com/Cable/> — restart your PC
   afterwards. *Not needed if you only record.*
2. Download `SesDegistirici-...-windows.zip` from [Releases](../../releases), extract it and run
   `SesDegistirici.exe`.
3. **Discord** → Settings → Voice & Video → **Input Device: `CABLE Output`**. In the app make sure
   Output is `CABLE Input` and turn **LIVE** on.

### "Windows protected your PC"

The app is not code-signed, so Windows SmartScreen may warn you. Click **More info → Run anyway**.
All source code is in this repository.

## How it works

Audio is split into short frames; in each frame the **pitch** and the **timbre** (formants) are shifted
separately (phase vocoder + cepstral envelope), then the frames are joined again. Because pitch and
timbre are adjusted independently, the girl voice does not turn into a "chipmunk". Processing adds
only ~21 ms.

Built with Python, PySide6 (Qt), numpy and sounddevice.

## Development

```powershell
uv venv --python 3.12 .venv
uv pip install --python .venv -e ".[dev]"
.venv\Scripts\python -m pytest
.venv\Scripts\python -m ses_degistirici
```

## License

[MIT](LICENSE). VB-Cable is a product of VB-Audio Software and is not part of this project.
