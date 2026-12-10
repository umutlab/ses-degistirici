"""Kullanıcı ayarları: %APPDATA%\\SesDegistirici\\settings.json.

Bozuk ya da eski dosyalar programı asla düşürmez: geçersiz her alan tek tek
varsayılanına döner.
"""

import json
import math
import os
from dataclasses import asdict, dataclass, fields, replace
from pathlib import Path

_MODES = {"OFF", "DEEP", "THIN", "GIRL"}
_LANGUAGES = {"tr", "en"}


@dataclass(frozen=True)
class Settings:
    mode: str = "GIRL"
    intensity: float = 0.7
    input_name: str | None = None
    output_name: str | None = None
    monitor_name: str | None = None
    monitor_on: bool = False
    language: str = "tr"
    first_run_done: bool = False


def default_path() -> Path:
    base = os.environ.get("APPDATA") or str(Path.home())
    return Path(base) / "SesDegistirici" / "settings.json"


def _valid(name: str, value: object) -> bool:
    if name == "mode":
        return value in _MODES
    if name == "language":
        return value in _LANGUAGES
    if name == "intensity":
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            return False
        try:
            return math.isfinite(float(value))
        except OverflowError:
            return False
    if name in ("monitor_on", "first_run_done"):
        return isinstance(value, bool)
    return value is None or isinstance(value, str)  # cihaz adları


def load(path: Path) -> Settings:
    try:
        raw = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError, RecursionError):
        return Settings()
    if not isinstance(raw, dict):
        return Settings()
    known = {f.name for f in fields(Settings)}
    values = {k: v for k, v in raw.items() if k in known and _valid(k, v)}
    settings = replace(Settings(), **values)
    return replace(settings, intensity=min(max(float(settings.intensity), 0.0), 1.0))


def save(path: Path, settings: Settings) -> None:
    """Yarım yazılmış dosya kalmasın diye önce geçici dosyaya yazar."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(asdict(settings), ensure_ascii=False, indent=2), encoding="utf-8")
    os.replace(tmp, path)
