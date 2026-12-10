# Voice Changer (Ses Değiştirici)

**Real-time voice changer for Discord, games and recording.** Man, Deep, Thin and Girl modes — free and open source.

[Türkçe](README.md)

![Screenshot](docs/screenshot.png)

## Features

- **4 modes + Off:** Man (extra deep), Deep, Thin, Girl, each with an **Intensity** slider.
- **Natural girl voice:** pitch and timbre (formants) are shifted separately — no chipmunk effect.
- **Live:** your voice changes instantly and goes to Discord, games, OBS, etc.
- **Record:** one click saves your changed voice as WAV (`Documents\Ses Değiştirici`).
- **Hear myself:** monitor the changed voice on headphones.
- Shortcuts: `1`–`5` select a mode, `Space` toggles live. Turkish / English UI. No network, no telemetry.

## Setup (3 steps)

1. Install **VB-Cable** (free virtual audio cable): <https://vb-audio.com/Cable/>, then restart. *Not needed for recording only.*
2. Download `SesDegistirici-vX.Y.Z-windows.zip` from [Releases](../../releases), extract it and run `SesDegistirici.exe`.
3. **Discord** → Settings → Voice & Video → **Input Device: `CABLE Output`**. In the app, make sure Output is `CABLE Input` and turn **LIVE** on.

**SmartScreen warning:** the app is not code-signed, so Windows may warn you. Click **More info → Run anyway**. All source code is in this repository.

## Development

```powershell
uv venv --python 3.12 .venv
uv pip install --python .venv -e ".[dev]"
.venv\Scripts\python -m pytest
.venv\Scripts\python -m ses_degistirici
```

## License

[MIT](LICENSE). VB-Cable is a product of VB-Audio Software and is not bundled.
