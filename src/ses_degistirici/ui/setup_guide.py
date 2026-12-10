"""İlk açılış kurulum rehberi: VB-Cable → yeniden başlat → Discord ayarı."""

from PySide6.QtCore import QUrl
from PySide6.QtGui import QDesktopServices
from PySide6.QtWidgets import QDialog, QHBoxLayout, QLabel, QPushButton, QVBoxLayout

from .i18n import t
from .widgets import MIN_TARGET

VB_CABLE_URL = "https://vb-audio.com/Cable/"


class SetupGuideDialog(QDialog):
    def __init__(self, parent=None) -> None:
        super().__init__(parent)
        self.setWindowTitle(t("guide.title"))
        self.setMinimumWidth(420)
        layout = QVBoxLayout(self)
        layout.setSpacing(12)
        title = QLabel(t("guide.title"))
        title.setObjectName("Title")
        layout.addWidget(title)
        for key in ("guide.step1", "guide.step2", "guide.step3"):
            label = QLabel(t(key))
            label.setWordWrap(True)
            layout.addWidget(label)

        buttons = QHBoxLayout()
        open_page = QPushButton(t("guide.open"))
        done = QPushButton(t("guide.done"))
        for btn in (open_page, done):
            btn.setMinimumHeight(MIN_TARGET)
            buttons.addWidget(btn)
        open_page.clicked.connect(lambda: QDesktopServices.openUrl(QUrl(VB_CABLE_URL)))
        done.clicked.connect(self.accept)
        done.setDefault(True)
        layout.addLayout(buttons)
