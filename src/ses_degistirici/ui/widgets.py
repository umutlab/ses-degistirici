"""Arayüz bileşenleri: mod kartları, canlı düğmesi, seviye göstergesi, kayıt düğmesi."""

from PySide6.QtCore import QRectF, QSize, Qt, QTimer, Signal
from PySide6.QtGui import QColor, QPainter
from PySide6.QtWidgets import (QButtonGroup, QHBoxLayout, QPushButton, QSizePolicy,
                               QToolButton, QWidget)

from ..engine.presets import Mode
from . import theme
from .i18n import t

MIN_TARGET = 44
MODE_ORDER = (  # en kalından en inceye; kısayollar 1–5
    (Mode.MAN, "man", "mode.man"),
    (Mode.DEEP, "deep", "mode.deep"),
    (Mode.THIN, "thin", "mode.thin"),
    (Mode.GIRL, "girl", "mode.girl"),
    (Mode.OFF, "off", "mode.off"),
)


def _make_clickable(widget: QWidget) -> None:
    widget.setCursor(Qt.PointingHandCursor)
    widget.setMinimumSize(MIN_TARGET, MIN_TARGET)


class ModeCard(QToolButton):
    def __init__(self, mode: Mode, icon_name: str, label_key: str) -> None:
        super().__init__()
        self.mode = mode
        self.label_key = label_key
        self.setObjectName("ModeCard")
        self.setCheckable(True)
        self.setToolButtonStyle(Qt.ToolButtonTextUnderIcon)
        self.setIcon(theme.icon(icon_name))
        self.setIconSize(QSize(30, 30))
        self.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Fixed)
        _make_clickable(self)
        self.setMinimumHeight(92)
        self.retranslate()

    def retranslate(self) -> None:
        self.setText(t(self.label_key))
        self.setAccessibleName(t(self.label_key))


class ModeSelector(QWidget):
    mode_changed = Signal(Mode)

    def __init__(self) -> None:
        super().__init__()
        layout = QHBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(8)
        self._group = QButtonGroup(self)
        self._group.setExclusive(True)
        self.cards: dict[Mode, ModeCard] = {}
        for index, (mode, icon_name, label_key) in enumerate(MODE_ORDER, start=1):
            card = ModeCard(mode, icon_name, label_key)
            card.setToolTip(f"{t(label_key)} ({index})")
            self._group.addButton(card)
            layout.addWidget(card)
            self.cards[mode] = card
        self._group.buttonClicked.connect(lambda card: self.mode_changed.emit(card.mode))

    def set_mode(self, mode: Mode) -> None:
        self.cards[mode].setChecked(True)

    def current_mode(self) -> Mode | None:
        return next((m for m, c in self.cards.items() if c.isChecked()), None)

    def retranslate(self) -> None:
        for index, (mode, _, label_key) in enumerate(MODE_ORDER, start=1):
            self.cards[mode].retranslate()
            self.cards[mode].setToolTip(f"{t(label_key)} ({index})")


class PowerButton(QPushButton):
    def __init__(self) -> None:
        super().__init__()
        self.setObjectName("PowerButton")
        self.setCheckable(True)
        self.setIconSize(QSize(24, 24))
        _make_clickable(self)
        self.setMinimumHeight(56)
        self.toggled.connect(lambda _: self.retranslate())
        self.retranslate()

    def retranslate(self) -> None:
        on = self.isChecked()
        self.setText(t("live.on") if on else t("live.off"))
        self.setIcon(theme.icon("power", theme.COLORS["on_live"] if on else theme.COLORS["text"]))
        self.setAccessibleName(self.text())
        self.setToolTip(t("live.tooltip"))


class RecordButton(QPushButton):
    _BLINK_MS = 600

    def __init__(self) -> None:
        super().__init__()
        self.setObjectName("RecordButton")
        self.setCheckable(True)
        self.setIconSize(QSize(20, 20))
        _make_clickable(self)
        self._elapsed = 0
        self._blink_on = True
        self._blink = QTimer(self)
        self._blink.setInterval(self._BLINK_MS)
        self._blink.timeout.connect(self._toggle_blink)
        self.toggled.connect(self._on_toggled)
        self.retranslate()

    def set_elapsed(self, seconds: float) -> None:
        self._elapsed = int(seconds)
        self.retranslate()

    def retranslate(self) -> None:
        if self.isChecked():
            minutes, secs = divmod(self._elapsed, 60)
            self.setText(f"{t('record.stop')}  {minutes:02d}:{secs:02d}")
            color = theme.COLORS["on_record"] if self._blink_on else theme.COLORS["record"]
        else:
            self.setText(t("record.start"))
            color = theme.COLORS["record"]
        self.setIcon(theme.icon("record", color))
        self.setAccessibleName(self.text())

    def _on_toggled(self, checked: bool) -> None:
        self._elapsed = 0
        self._blink_on = True
        self._blink.start() if checked else self._blink.stop()
        self.retranslate()

    def _toggle_blink(self) -> None:
        self._blink_on = not self._blink_on
        self.retranslate()


class LevelMeter(QWidget):
    """Yatay ses seviyesi çubuğu (0–1). Yeşil → sarı → kırmızı."""

    def __init__(self) -> None:
        super().__init__()
        self.level = 0.0
        self.setFixedHeight(8)
        self.setAccessibleName("level")

    def set_level(self, level: float) -> None:
        self.level = min(max(float(level), 0.0), 1.0)
        self.update()

    def paintEvent(self, event) -> None:  # noqa: N802 — Qt API
        painter = QPainter(self)
        painter.setRenderHint(QPainter.Antialiasing)
        painter.setPen(Qt.NoPen)
        rect = QRectF(self.rect())
        painter.setBrush(QColor(theme.COLORS["border"]))
        painter.drawRoundedRect(rect, 4, 4)
        if self.level > 0:
            if self.level > 0.85:
                color = theme.COLORS["record"]
            elif self.level > 0.6:
                color = theme.COLORS["warning"]
            else:
                color = theme.COLORS["live"]
            painter.setBrush(QColor(color))
            painter.drawRoundedRect(QRectF(0, 0, rect.width() * self.level, rect.height()), 4, 4)
        painter.end()
