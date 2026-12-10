"""Ses modları ve her modun perde / formant ayarları."""

from dataclasses import dataclass
from enum import Enum


class Mode(Enum):
    OFF = "OFF"
    MAN = "MAN"  # tam kalın erkek sesi
    DEEP = "DEEP"
    THIN = "THIN"
    GIRL = "GIRL"


@dataclass(frozen=True)
class VoiceParams:
    pitch_semitones: float
    formant_ratio: float

    @property
    def is_identity(self) -> bool:
        return self.pitch_semitones == 0.0 and self.formant_ratio == 1.0


IDENTITY = VoiceParams(0.0, 1.0)

# Yoğunluk 1.0'daki değerler (tasarım belgesi §7).
_FULL_STRENGTH: dict[Mode, VoiceParams] = {
    Mode.OFF: IDENTITY,
    Mode.MAN: VoiceParams(-8.0, 0.80),  # en kalın: perde + formant DEEP'ten aşağıda
    Mode.DEEP: VoiceParams(-5.0, 0.85),
    Mode.THIN: VoiceParams(4.0, 1.08),
    Mode.GIRL: VoiceParams(6.0, 1.20),
}


def params_for(mode: Mode, intensity: float) -> VoiceParams:
    """Modun ayarlarını yoğunluğa göre (0→1 doğrusal) ölçekler."""
    k = min(max(float(intensity), 0.0), 1.0)
    full = _FULL_STRENGTH[mode]
    pitch = full.pitch_semitones * k
    formant = 1.0 + (full.formant_ratio - 1.0) * k
    return VoiceParams(round(pitch, 6), round(formant, 6))
