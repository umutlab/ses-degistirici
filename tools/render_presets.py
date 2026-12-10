"""Dinleme kontrolü: bir ses kaydını üç modda işleyip WAV olarak yazar.

Kullanım:
  python tools/render_presets.py kaydim.wav cikti/     # var olan kayıt
  python tools/render_presets.py --kaydet cikti/       # 10 sn mikrofondan kaydet
"""

import sys
from pathlib import Path

import numpy as np
import sounddevice as sd
import soundfile as sf

from ses_degistirici.engine.presets import Mode, params_for
from ses_degistirici.engine.voice_processor import VoiceProcessor

SAMPLE_RATE = 48000
RECORD_SECONDS = 10
_OUTPUTS = (("erkek", Mode.MAN), ("kalin", Mode.DEEP), ("ince", Mode.THIN), ("kiz", Mode.GIRL))


def _to_mono_48k(data: np.ndarray, sr: int) -> np.ndarray:
    mono = data.mean(axis=1) if data.ndim == 2 else data
    if sr == SAMPLE_RATE:
        return mono.astype(np.float32)
    n_out = int(round(len(mono) * SAMPLE_RATE / sr))
    src_t = np.arange(len(mono)) / sr
    dst_t = np.arange(n_out) / SAMPLE_RATE
    return np.interp(dst_t, src_t, mono).astype(np.float32)


def _render(audio: np.ndarray, mode: Mode) -> np.ndarray:
    proc = VoiceProcessor(SAMPLE_RATE)
    proc.set_params(params_for(mode, 1.0))
    padded = np.concatenate([audio, np.zeros(proc.latency_samples, dtype=np.float32)])
    out = np.concatenate([proc.process(padded[i : i + 256]) for i in range(0, len(padded), 256)])
    return out[proc.latency_samples :]  # gecikmeyi telafi et → giriş ile aynı uzunluk


def render_presets(input_wav: Path, out_dir: Path) -> list[Path]:
    data, sr = sf.read(str(input_wav), dtype="float32", always_2d=False)
    audio = _to_mono_48k(data, sr)
    out_dir.mkdir(parents=True, exist_ok=True)
    outputs = []
    for suffix, mode in _OUTPUTS:
        path = out_dir / f"{Path(input_wav).stem}_{suffix}.wav"
        sf.write(str(path), _render(audio, mode), SAMPLE_RATE)
        outputs.append(path)
    return outputs


def record_sample(out_dir: Path) -> Path:
    """Mikrofondan RECORD_SECONDS saniye kaydeder (konuşmaya hazır olun)."""
    out_dir.mkdir(parents=True, exist_ok=True)
    print(f"{RECORD_SECONDS} saniye kayıt başlıyor — konuşun...")
    audio = sd.rec(RECORD_SECONDS * SAMPLE_RATE, samplerate=SAMPLE_RATE, channels=1, dtype="float32")
    sd.wait()
    path = out_dir / "kaydim.wav"
    sf.write(str(path), audio[:, 0], SAMPLE_RATE)
    return path


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__)
        return 2
    out_dir = Path(argv[2])
    source = record_sample(out_dir) if argv[1] == "--kaydet" else Path(argv[1])
    for path in render_presets(source, out_dir):
        print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
