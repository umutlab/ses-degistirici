"""README ekran görüntülerini üretir:  python tools/make_screenshots.py

Gerçek ses cihazlarına ve kullanıcının ayarlarına dokunmaz: örnek cihaz adları ve
geçici bir ayar klasörü kullanır. Çıktı: docs/screenshots/*.png
"""

import os
import sys
import tempfile
from pathlib import Path

from PySide6.QtWidgets import QApplication

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "screenshots"

os.environ["APPDATA"] = tempfile.mkdtemp()  # gerçek ayarlara dokunma


def _devices():
    from ses_degistirici.audio.devices import Device
    return [
        Device(0, "Mikrofon (USB Kulaklık)", True, False),
        Device(1, "Hoparlör (Realtek High Definition Audio)", False, True),
        Device(2, "CABLE Input (VB-Audio Virtual Cable)", False, True),
        Device(3, "CABLE Output (VB-Audio Virtual Cable)", True, False),
    ]


def _window(language: str):
    from ses_degistirici import __main__ as entry
    from ses_degistirici import settings as s
    from ses_degistirici.ui import theme

    s.save(s.default_path(), s.Settings(first_run_done=True, language=language))
    entry.list_devices = _devices
    win = entry.create_window(Path(tempfile.mkdtemp()))
    win.setStyleSheet(theme.stylesheet())
    win.show()
    return win


def _show_live(win, input_level: float, output_level: float) -> None:
    """Canlı açık görünümü — ses akışı başlatmadan yalnızca görünüş."""
    win.power.blockSignals(True)
    win.power.setChecked(True)
    win.power.blockSignals(False)
    win.power.retranslate()
    win.latency_label.setText("71 ms")
    win.input_meter.set_level(input_level)
    win.output_meter.set_level(output_level)


def _save(widget, name: str) -> Path:
    QApplication.processEvents()
    path = OUT / name
    widget.grab().save(str(path))
    return path


def main() -> None:
    from ses_degistirici.engine.presets import Mode
    from ses_degistirici.ui import theme
    from ses_degistirici.ui.setup_guide import SetupGuideDialog

    OUT.mkdir(parents=True, exist_ok=True)
    win = _window("tr")
    win.modes.set_mode(Mode.MAN)
    print(_save(win, "ana_ekran.png"))

    win.modes.set_mode(Mode.GIRL)
    win.intensity.setValue(85)
    _show_live(win, 0.55, 0.5)
    print(_save(win, "canli_kiz_sesi.png"))

    guide = SetupGuideDialog(win)
    guide.setStyleSheet(theme.stylesheet())
    guide.show()
    print(_save(guide, "kurulum_rehberi.png"))
    guide.close()
    win.close()

    win_en = _window("en")
    win_en.modes.set_mode(Mode.DEEP)
    print(_save(win_en, "english.png"))


if __name__ == "__main__":
    app = QApplication(sys.argv)
    from ses_degistirici.ui import theme

    theme.load_fonts()
    main()
