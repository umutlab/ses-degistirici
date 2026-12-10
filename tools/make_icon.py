"""assets/icon.ico ve docs/screenshot.png üretir:  python tools/make_icon.py"""

import os
import sys
import tempfile
from pathlib import Path

from PySide6.QtCore import QRectF, Qt
from PySide6.QtGui import QColor, QImage, QPainter

ROOT = Path(__file__).resolve().parents[1]


def make_icon() -> Path:
    from ses_degistirici.ui import theme

    image = QImage(256, 256, QImage.Format_ARGB32)
    image.fill(Qt.transparent)
    p = QPainter(image)
    p.setRenderHint(QPainter.Antialiasing)
    p.setPen(Qt.NoPen)
    p.setBrush(QColor(theme.COLORS["accent"]))
    p.drawRoundedRect(QRectF(8, 8, 240, 240), 56, 56)
    theme.icon("mic", theme.COLORS["text"], 128).paint(p, 48, 48, 160, 160)
    p.end()
    out = ROOT / "assets" / "icon.ico"
    image.save(str(out))
    return out


def make_screenshot() -> Path:
    from ses_degistirici.__main__ import create_window
    from ses_degistirici.ui import theme

    os.environ["APPDATA"] = tempfile.mkdtemp()  # gerçek ayarlara dokunma
    from ses_degistirici import settings as s
    s.save(s.default_path(), s.Settings(first_run_done=True))
    win = create_window(Path(tempfile.mkdtemp()))
    win.setStyleSheet(theme.stylesheet())
    win.show()
    out = ROOT / "docs" / "screenshot.png"
    win.grab().save(str(out))
    return out


if __name__ == "__main__":
    from PySide6.QtWidgets import QApplication

    app = QApplication(sys.argv)
    from ses_degistirici.ui import theme

    theme.load_fonts()
    print(make_icon())
    print(make_screenshot())
