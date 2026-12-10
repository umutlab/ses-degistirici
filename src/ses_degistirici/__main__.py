"""Uygulama giriş noktası:  python -m ses_degistirici"""

import sys
from pathlib import Path

import sounddevice as sd
from PySide6.QtCore import QStandardPaths
from PySide6.QtGui import QIcon
from PySide6.QtWidgets import QApplication

from . import settings as settings_mod
from .audio.devices import list_devices
from .audio.live_session import LiveSession
from .audio.recorder import Recorder
from .engine.voice_processor import VoiceProcessor
from .ui import theme
from .ui.main_window import MainWindow

APP_ID = "SesDegistirici.App"


def default_recordings_dir() -> Path:
    docs = QStandardPaths.writableLocation(QStandardPaths.DocumentsLocation) or str(Path.home())
    return Path(docs) / "Ses Değiştirici"


def create_window(recordings_dir: Path | None = None) -> MainWindow:
    try:
        devices = list_devices()
    except (sd.PortAudioError, OSError):
        devices = []  # ses sistemi yok: pencere açılır, uyarılar gösterilir
    session = LiveSession(VoiceProcessor(), Recorder(recordings_dir or default_recordings_dir()))
    return MainWindow(session, settings_mod.default_path(), devices)


def main() -> int:
    if sys.platform == "win32":  # görev çubuğunda kendi ikonumuz görünsün
        import ctypes

        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(APP_ID)
    app = QApplication(sys.argv)
    app.setApplicationName("Ses Değiştirici")
    app.setStyle("Fusion")
    theme.load_fonts()
    app.setStyleSheet(theme.stylesheet())
    icon_path = theme.ASSETS / "icon.ico"
    if icon_path.exists():
        app.setWindowIcon(QIcon(str(icon_path)))
    window = create_window()
    window.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
