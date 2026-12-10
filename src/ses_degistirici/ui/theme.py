"""Tasarım sistemi: renkler, yazı tipleri, ikonlar, Qt stil sayfası."""

import sys
from pathlib import Path

from PySide6.QtCore import QByteArray, Qt
from PySide6.QtGui import QFontDatabase, QIcon, QPainter, QPixmap
from PySide6.QtSvg import QSvgRenderer

COLORS: dict[str, str] = {
    "bg": "#0F0F23",
    "surface": "#1E1B4B",
    "surface_hover": "#2A2668",
    "accent": "#4338CA",
    "accent_hover": "#6366F1",
    "live": "#22C55E",
    "on_live": "#0F0F23",
    "record": "#EF4444",
    "on_record": "#0F0F23",
    "warning": "#F59E0B",
    "on_warning": "#0F0F23",
    "error_text": "#F87171",
    "text": "#F8FAFC",
    "muted": "#CBD5E1",
    "border": "#7470C4",
    "focus": "#A5B4FC",
}

HEADING_FONTS = "'Russo One', 'Segoe UI', sans-serif"
BODY_FONTS = "'Chakra Petch', 'Segoe UI', sans-serif"

ICON_NAMES = ("mic", "speaker", "headphones", "power", "record", "folder", "settings",
              "info", "warning", "man", "deep", "thin", "girl", "off")


def _assets_dir() -> Path:
    if getattr(sys, "frozen", False):  # PyInstaller
        return Path(getattr(sys, "_MEIPASS")) / "assets"
    return Path(__file__).resolve().parents[3] / "assets"


ASSETS = _assets_dir()


def load_fonts() -> list[str]:
    """assets/fonts içindeki .ttf dosyalarını yükler; yoksa Segoe UI'a düşülür."""
    families: list[str] = []
    for path in sorted((ASSETS / "fonts").glob("*.ttf")):
        font_id = QFontDatabase.addApplicationFont(str(path))
        if font_id >= 0:
            families += QFontDatabase.applicationFontFamilies(font_id)
    return families


def icon(name: str, color: str = COLORS["text"], size: int = 24) -> QIcon:
    svg = (ASSETS / "icons" / f"{name}.svg").read_text(encoding="utf-8")
    svg = svg.replace("currentColor", color)
    renderer = QSvgRenderer(QByteArray(svg.encode("utf-8")))
    pixmap = QPixmap(size * 2, size * 2)  # yüksek DPI için 2x
    pixmap.fill(Qt.transparent)
    painter = QPainter(pixmap)
    renderer.render(painter)
    painter.end()
    return QIcon(pixmap)


def stylesheet() -> str:
    c = COLORS
    return f"""
    QWidget {{
        background: {c['bg']}; color: {c['text']};
        font-family: {BODY_FONTS}; font-size: 14px;
    }}
    QLabel#Title {{ font-family: {HEADING_FONTS}; font-size: 20px; letter-spacing: 1px; }}
    QLabel#Muted, QLabel#Latency {{ color: {c['muted']}; }}
    QLabel#SectionLabel {{ color: {c['muted']}; font-size: 13px; font-weight: 600; }}
    QLabel#Error {{ color: {c['error_text']}; font-weight: 600; }}
    QFrame#Card {{ background: {c['surface']}; border: 1px solid {c['border']}; border-radius: 14px; }}
    QFrame#Card QLabel, QFrame#Card QCheckBox {{ background: transparent; }}
    QFrame#Warning {{ background: {c['warning']}; border-radius: 12px; }}
    QFrame#Warning QLabel {{ background: transparent; color: {c['on_warning']}; font-weight: 600; }}

    QPushButton {{
        background: {c['surface']}; color: {c['text']}; border: 1px solid {c['border']};
        border-radius: 10px; padding: 8px 14px; min-height: 28px;
    }}
    QPushButton:hover {{ background: {c['surface_hover']}; border-color: {c['accent_hover']}; }}
    QPushButton:focus {{ border: 2px solid {c['focus']}; }}
    QPushButton:disabled {{ color: {c['muted']}; }}

    QToolButton#ModeCard {{
        background: {c['surface']}; color: {c['text']}; border: 1px solid {c['border']};
        font-family: {HEADING_FONTS}; font-size: 13px; border-radius: 14px; padding: 10px 4px;
    }}
    QToolButton#ModeCard:hover {{ background: {c['surface_hover']}; border-color: {c['accent_hover']}; }}
    QToolButton#ModeCard:focus {{ border: 2px solid {c['focus']}; }}
    QToolButton#ModeCard:checked {{ background: {c['accent']}; border: 2px solid {c['accent_hover']}; }}
    QToolButton#ModeCard:checked:hover {{ background: {c['accent_hover']}; }}

    QPushButton#PowerButton {{
        font-family: {HEADING_FONTS}; font-size: 17px; border-radius: 22px; padding: 12px 28px;
    }}
    QPushButton#PowerButton:checked {{ background: {c['live']}; color: {c['on_live']}; border-color: {c['live']}; }}

    QPushButton#RecordButton {{ font-family: {HEADING_FONTS}; border-radius: 18px; padding: 8px 20px; }}
    QPushButton#RecordButton:checked {{ background: {c['record']}; color: {c['on_record']}; border-color: {c['record']}; }}

    QPushButton#WarningButton {{ background: {c['on_warning']}; color: {c['text']}; border: none; }}

    QComboBox {{
        background: {c['bg']}; border: 1px solid {c['border']}; border-radius: 8px;
        padding: 6px 10px; min-height: 26px;
    }}
    QComboBox:hover, QComboBox:focus {{ border-color: {c['accent_hover']}; }}
    QComboBox QAbstractItemView {{
        background: {c['surface']}; selection-background-color: {c['accent']}; border: 1px solid {c['border']};
    }}

    QWidget#Plain, QSlider {{ background: transparent; }}
    QToolButton::menu-indicator {{ image: none; width: 0; }}
    QToolButton {{ border: 1px solid transparent; border-radius: 10px; }}
    QToolButton:hover, QToolButton:focus {{ border-color: {c['accent_hover']}; }}
    QSlider::groove:horizontal {{ height: 6px; background: {c['border']}; border-radius: 3px; }}
    QSlider::sub-page:horizontal {{ background: {c['accent_hover']}; border-radius: 3px; }}
    QSlider::handle:horizontal {{
        background: {c['text']}; width: 20px; height: 20px; margin: -7px 0; border-radius: 10px;
    }}
    QSlider::handle:horizontal:focus {{ background: {c['focus']}; }}

    QCheckBox {{ spacing: 8px; }}
    QCheckBox::indicator {{ width: 20px; height: 20px; border-radius: 5px; border: 2px solid {c['border']}; background: {c['bg']}; }}
    QCheckBox::indicator:checked {{ background: {c['accent_hover']}; border-color: {c['accent_hover']}; }}
    QCheckBox::indicator:focus {{ border-color: {c['focus']}; }}

    QToolTip {{ background: {c['surface']}; color: {c['text']}; border: 1px solid {c['border']}; }}
    """
