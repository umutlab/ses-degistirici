"""Ana pencere (tasarım belgesi §6)."""

from dataclasses import replace
from pathlib import Path

from PySide6.QtCore import Qt, QTimer, QUrl
from PySide6.QtGui import QDesktopServices
from PySide6.QtWidgets import (QCheckBox, QComboBox, QFrame, QHBoxLayout, QLabel,
                               QMainWindow, QMenu, QPushButton, QSlider, QToolButton, QVBoxLayout,
                               QWidget)

from .. import settings as settings_mod
from ..audio.devices import Device, find_virtual_cable, is_virtual_cable, resolve
from ..audio.live_session import AudioError
from ..audio.recorder import RecorderError
from ..engine.presets import Mode, params_for
from . import i18n, theme
from .i18n import t
from .setup_guide import VB_CABLE_URL, SetupGuideDialog
from .widgets import MIN_TARGET, MODE_ORDER, LevelMeter, ModeSelector, PowerButton, RecordButton

POLL_MS = 100


def _card() -> tuple[QFrame, QVBoxLayout]:
    frame = QFrame()
    frame.setObjectName("Card")
    layout = QVBoxLayout(frame)
    layout.setContentsMargins(16, 14, 16, 14)
    layout.setSpacing(10)
    return frame, layout


class MainWindow(QMainWindow):
    def __init__(self, session, settings_path: Path, devices: list[Device]) -> None:
        super().__init__()
        self.session = session
        self.settings_path = Path(settings_path)
        self.settings = settings_mod.load(self.settings_path)
        self.devices = devices
        self.cable = find_virtual_cable(devices)
        self.guide: SetupGuideDialog | None = None
        i18n.set_language(self.settings.language)

        self._build()
        self._restore()
        self._connect()
        self.retranslate()
        self.resize(self.centralWidget().minimumSizeHint())

        self._poll = QTimer(self)
        self._poll.setInterval(POLL_MS)
        self._poll.timeout.connect(self._refresh)
        self._poll.start()
        if not self.settings.first_run_done:
            QTimer.singleShot(0, self.show_guide)

    # ------------------------------------------------------------------ build
    def _build(self) -> None:
        root = QWidget()
        col = QVBoxLayout(root)
        col.setContentsMargins(16, 16, 16, 16)
        col.setSpacing(12)
        self.setCentralWidget(root)

        header = QHBoxLayout()
        self.title = QLabel()
        self.title.setObjectName("Title")
        self.settings_btn = QToolButton()
        self.settings_btn.setIcon(theme.icon("settings"))
        self.settings_btn.setPopupMode(QToolButton.InstantPopup)
        self.settings_btn.setMinimumSize(MIN_TARGET, MIN_TARGET)
        self.settings_btn.setCursor(Qt.PointingHandCursor)
        self.settings_menu = QMenu(self)
        self.settings_btn.setMenu(self.settings_menu)
        header.addWidget(self.title)
        header.addStretch()
        header.addWidget(self.settings_btn)
        col.addLayout(header)

        live, live_l = _card()
        row = QHBoxLayout()
        self.power = PowerButton()
        self.latency_label = QLabel()
        self.latency_label.setObjectName("Latency")
        row.addWidget(self.power, 1)
        row.addWidget(self.latency_label)
        live_l.addLayout(row)
        self.error_label = QLabel()
        self.error_label.setObjectName("Error")
        self.error_label.setWordWrap(True)
        self.error_label.hide()
        live_l.addWidget(self.error_label)
        col.addWidget(live)

        mode, mode_l = _card()
        self.modes = ModeSelector()
        self.modes.setObjectName("Plain")
        mode_l.addWidget(self.modes)
        slider_row = QHBoxLayout()
        self.intensity_label = QLabel()
        self.intensity_label.setObjectName("SectionLabel")
        self.low_label, self.high_label = QLabel(), QLabel()
        self.low_label.setObjectName("Muted")
        self.high_label.setObjectName("Muted")
        self.intensity = QSlider(Qt.Horizontal)
        self.intensity.setRange(0, 100)
        self.intensity.setMinimumHeight(MIN_TARGET)
        self.intensity.setCursor(Qt.PointingHandCursor)
        for w in (self.intensity_label, self.low_label):
            slider_row.addWidget(w)
        slider_row.addWidget(self.intensity, 1)
        slider_row.addWidget(self.high_label)
        mode_l.addLayout(slider_row)
        col.addWidget(mode)

        col.addWidget(self._build_devices())

        self.cable_warning = QFrame()
        self.cable_warning.setObjectName("Warning")
        warn_l = QHBoxLayout(self.cable_warning)
        warn_icon = QLabel()
        warn_icon.setPixmap(theme.icon("warning", theme.COLORS["on_warning"]).pixmap(22, 22))
        self.cable_warning_text = QLabel()
        self.cable_warning_text.setWordWrap(True)
        self.install_btn = QPushButton()
        self.install_btn.setObjectName("WarningButton")
        self.install_btn.setMinimumHeight(MIN_TARGET)
        self.install_btn.setCursor(Qt.PointingHandCursor)
        warn_l.addWidget(warn_icon)
        warn_l.addWidget(self.cable_warning_text, 1)
        warn_l.addWidget(self.install_btn)
        self.cable_warning.setVisible(self.cable is None)
        col.addWidget(self.cable_warning)

        rec, rec_l = _card()
        rec_row = QHBoxLayout()
        self.record = RecordButton()
        self.open_folder = QPushButton()
        self.open_folder.setIcon(theme.icon("folder"))
        self.open_folder.setMinimumHeight(MIN_TARGET)
        self.open_folder.setCursor(Qt.PointingHandCursor)
        rec_row.addWidget(self.record, 1)
        rec_row.addWidget(self.open_folder)
        rec_l.addLayout(rec_row)
        self.saved_label = QLabel()
        self.saved_label.setObjectName("Muted")
        rec_l.addWidget(self.saved_label)
        col.addWidget(rec)

        hint = QHBoxLayout()
        info = QLabel()
        info.setPixmap(theme.icon("info", theme.COLORS["muted"]).pixmap(18, 18))
        self.hint_label = QLabel()
        self.hint_label.setObjectName("Muted")
        self.hint_label.setWordWrap(True)
        self.how_btn = QPushButton()
        self.how_btn.setMinimumHeight(MIN_TARGET)
        self.how_btn.setCursor(Qt.PointingHandCursor)
        hint.addWidget(info)
        hint.addWidget(self.hint_label, 1)
        hint.addWidget(self.how_btn)
        col.addLayout(hint)
        col.addStretch()

    def _build_devices(self) -> QFrame:
        frame, layout = _card()
        self.input_combo, self.output_combo, self.monitor_combo = QComboBox(), QComboBox(), QComboBox()
        self.input_meter, self.output_meter = LevelMeter(), LevelMeter()
        self.input_label, self.output_label = QLabel(), QLabel()
        self.monitor_check = QCheckBox()
        self.monitor_check.setMinimumHeight(MIN_TARGET)
        self.monitor_check.setCursor(Qt.PointingHandCursor)
        for combo in (self.input_combo, self.output_combo, self.monitor_combo):
            combo.setSizeAdjustPolicy(QComboBox.AdjustToMinimumContentsLengthWithIcon)
            combo.setMinimumContentsLength(18)
            combo.setMinimumHeight(MIN_TARGET)
            combo.setCursor(Qt.PointingHandCursor)

        for d in self.devices:
            cable = is_virtual_cable(d)
            if d.is_input and not cable:  # kablo ucu mikrofon olamaz (sessizlik döngüsü)
                self.input_combo.addItem(d.name, d)
            if d.is_output:
                self.output_combo.addItem(d.name, d)
                if not cable:
                    self.monitor_combo.addItem(d.name, d)
        self.output_combo.addItem("", None)  # "Sanal kablo yok" — metni retranslate'te

        rows = (
            ("mic", self.input_label, self.input_combo, self.input_meter),
            ("speaker", self.output_label, self.output_combo, self.output_meter),
        )
        for icon_name, label, combo, meter in rows:
            head = QHBoxLayout()
            head.setSpacing(8)
            ic = QLabel()
            ic.setPixmap(theme.icon(icon_name, theme.COLORS["muted"]).pixmap(20, 20))
            label.setObjectName("SectionLabel")
            label.setBuddy(combo)
            head.addWidget(ic)
            head.addWidget(label, 1)
            layout.addLayout(head)
            layout.addWidget(combo)
            layout.addWidget(meter)
            layout.addSpacing(4)
        mon = QHBoxLayout()
        mon_icon = QLabel()
        mon_icon.setPixmap(theme.icon("headphones", theme.COLORS["muted"]).pixmap(20, 20))
        mon.addWidget(mon_icon)
        mon.addWidget(self.monitor_check)
        mon.addWidget(self.monitor_combo, 1)
        layout.addLayout(mon)
        return frame

    # ---------------------------------------------------------------- restore
    def _restore(self) -> None:
        s = self.settings
        self.modes.set_mode(Mode[s.mode])
        self.intensity.setValue(round(s.intensity * 100))
        mics = [d for d in self.devices if not is_virtual_cable(d)]
        mic = resolve(mics, s.input_name, want_input=True)
        self._select(self.input_combo, mic)
        cable_as_mic = any(d.name == s.input_name and is_virtual_cable(d) for d in self.devices)
        missing = [name for name in (s.input_name, s.output_name)
                   if name and not any(d.name == name for d in self.devices)]
        if cable_as_mic:
            self._show_error(t("warn.cable_as_mic").format(name=mic.name if mic else "—"))
            self._save(input_name=mic.name if mic else None)
        elif missing:
            self._show_error(t("warn.missing_device").format(names=", ".join(missing)))
        if s.output_name:
            saved_out = next((d for d in self.devices if d.is_output and d.name == s.output_name), None)
        else:
            saved_out = None
        self._select(self.output_combo, saved_out or self.cable)
        outputs = [d for d in self.devices if d.is_output and not is_virtual_cable(d)]
        self._select(self.monitor_combo, resolve(outputs, s.monitor_name, want_input=False))
        self.monitor_check.setChecked(s.monitor_on)
        self.monitor_combo.setEnabled(s.monitor_on)
        self.session.set_params(params_for(Mode[s.mode], s.intensity))

    @staticmethod
    def _select(combo: QComboBox, device: Device | None) -> None:
        index = combo.findData(device)
        combo.setCurrentIndex(index if index >= 0 else combo.count() - 1 if device is None else 0)

    # ---------------------------------------------------------------- wiring
    def _connect(self) -> None:
        self.modes.mode_changed.connect(lambda _: self._on_params_changed())
        self.intensity.valueChanged.connect(lambda _: self._on_params_changed())
        self.power.clicked.connect(self._on_power_clicked)
        self.record.clicked.connect(self._on_record_clicked)
        self.open_folder.clicked.connect(self._open_recordings)
        self.install_btn.clicked.connect(lambda: QDesktopServices.openUrl(QUrl(VB_CABLE_URL)))
        self.how_btn.clicked.connect(self.show_guide)
        self.monitor_check.toggled.connect(self._on_monitor_toggled)
        for combo in (self.input_combo, self.output_combo, self.monitor_combo):
            combo.currentIndexChanged.connect(lambda _: self._on_devices_changed())

    _MODE_KEYS = {Qt.Key_1 + i: mode for i, (mode, *_rest) in enumerate(MODE_ORDER)}

    def keyPressEvent(self, event) -> None:  # noqa: N802 — Qt API
        """Kısayollar yalnızca odaklı bileşen tuşu kullanmadıysa buraya ulaşır:
        odak bir düğmedeyse Boşluk o düğmeye, açılır listedeyse rakamlar listeye gider."""
        if event.key() in self._MODE_KEYS and not event.modifiers():
            self._select_mode(self._MODE_KEYS[event.key()])
        elif event.key() == Qt.Key_Space and not event.modifiers():
            self.power.click()
        else:
            super().keyPressEvent(event)

    def _select_mode(self, mode: Mode) -> None:
        self.modes.set_mode(mode)
        self._on_params_changed()

    def _on_params_changed(self) -> None:
        mode = self.modes.current_mode() or Mode.OFF
        value = self.intensity.value() / 100
        self.session.set_params(params_for(mode, value))
        self._save(mode=mode.value, intensity=value)

    def _on_monitor_toggled(self, on: bool) -> None:
        self.monitor_combo.setEnabled(on)
        self._on_devices_changed()

    def _on_devices_changed(self) -> None:
        self._save(
            input_name=self._name(self.input_combo),
            output_name=self._name(self.output_combo),
            monitor_name=self._name(self.monitor_combo),
            monitor_on=self.monitor_check.isChecked(),
        )
        if self.session.is_running:
            self._start_live()

    @staticmethod
    def _name(combo: QComboBox) -> str | None:
        device = combo.currentData()
        return device.name if device else None

    # ------------------------------------------------------------ live/record
    def _on_power_clicked(self) -> None:
        if self.power.isChecked():
            self._start_live()
        else:
            self._stop_live()

    def _start_live(self) -> bool:
        mic = self.input_combo.currentData()
        out = self.output_combo.currentData()
        monitor = self.monitor_combo.currentData() if self.monitor_check.isChecked() else None
        self._show_error(None)
        if mic is None:
            self._show_error(t("error.no_mic"))
            self.power.setChecked(False)
            return False
        try:
            self.session.start(mic, out, monitor)
        except AudioError as exc:
            self._show_error(exc.user_message)
            self.power.setChecked(False)
            return False
        self.power.setChecked(True)
        self.latency_label.setText(t("latency").format(ms=round(self.session.latency_ms)))
        return True

    def _stop_live(self) -> None:
        if self.session.recorder.is_recording:
            self._stop_recording()
        self.session.stop()
        self.power.setChecked(False)
        self.latency_label.clear()

    def _on_record_clicked(self) -> None:
        if not self.record.isChecked():
            self._stop_recording()
            return
        if not self.session.is_running and not self._start_live():
            self.record.setChecked(False)
            return
        try:
            self.session.recorder.start()
        except RecorderError as exc:
            self._show_error(exc.user_message)
            self.record.setChecked(False)
            return
        self.saved_label.clear()

    def _stop_recording(self) -> None:
        recorder = self.session.recorder
        path = recorder.stop()
        self.record.setChecked(False)
        if recorder.error:
            self._show_error(recorder.error)
        elif path is not None:
            self.saved_label.setText(t("record.saved").format(name=path.name))

    def _open_recordings(self) -> None:
        folder = self.session.recorder.folder
        try:
            folder.mkdir(parents=True, exist_ok=True)
        except OSError:
            self._show_error(t("error.folder").format(folder=folder))
            return
        QDesktopServices.openUrl(QUrl.fromLocalFile(str(folder)))

    def _refresh(self) -> None:
        s = self.session
        running = s.is_running
        self.input_meter.set_level(min(s.input_level * 4, 1.0) if running else 0.0)
        self.output_meter.set_level(min(s.output_level * 4, 1.0) if running else 0.0)
        if running:
            self.latency_label.setText(t("latency").format(ms=round(s.latency_ms)))
        if self.power.isChecked() and not running:  # cihaz koptu
            message = s.last_error
            self._stop_live()  # akışları kapat + kaydı bitir: Discord'a ses gitmesin
            self._show_error(message)
            return
        if s.recorder.is_recording:
            self.record.set_elapsed(s.recorder.elapsed_seconds)
        elif self.record.isChecked():  # kaydedici kendi kendine durdu (disk hatası)
            self._stop_recording()
        if s.last_error and running and self.error_label.text() != s.last_error:
            self._show_error(s.last_error)

    def _show_error(self, message: str | None) -> None:
        self.error_label.setText(message or "")
        self.error_label.setVisible(bool(message))

    # ------------------------------------------------------- settings/guide
    def _save(self, **changes) -> None:
        self.settings = replace(self.settings, **changes)
        try:
            settings_mod.save(self.settings_path, self.settings)
        except OSError:
            pass  # ayar kaydedilemedi: program çalışmaya devam eder

    def show_guide(self) -> None:
        self.guide = SetupGuideDialog(self)
        self.guide.setStyleSheet(theme.stylesheet())
        self.guide.finished.connect(lambda _: self._save(first_run_done=True))
        self.guide.open()

    def set_language(self, code: str) -> None:
        i18n.set_language(code)
        self._save(language=i18n.current_language())
        self.retranslate()

    def retranslate(self) -> None:
        self.setWindowTitle(t("app.title"))
        self.title.setText(t("app.title"))
        self.power.retranslate()
        self.modes.retranslate()
        self.record.retranslate()
        self.intensity_label.setText(t("intensity"))
        self.low_label.setText(t("intensity.low"))
        self.high_label.setText(t("intensity.high"))
        self.intensity.setAccessibleName(t("intensity"))
        self.input_label.setText(t("device.input"))
        self.output_label.setText(t("device.output"))
        self.input_combo.setAccessibleName(t("device.input"))
        self.output_combo.setAccessibleName(t("device.output"))
        self.monitor_combo.setAccessibleName(t("device.monitor"))
        self.monitor_check.setText(t("device.monitor"))
        self.output_combo.setItemText(self.output_combo.count() - 1, t("device.none_cable"))
        self.open_folder.setText(t("record.open_folder"))
        self.hint_label.setText(t("hint.discord"))
        self.how_btn.setText(t("hint.how"))
        self.cable_warning_text.setText(t("warn.no_cable"))
        self.install_btn.setText(t("warn.install"))
        self.settings_btn.setToolTip(t("settings"))
        self.settings_btn.setAccessibleName(t("settings"))
        self.settings_menu.clear()
        lang = self.settings_menu.addMenu(t("settings.language"))
        lang.addAction("Türkçe", lambda: self.set_language("tr"))
        lang.addAction("English", lambda: self.set_language("en"))
        self.settings_menu.addAction(t("settings.guide"), self.show_guide)

    def closeEvent(self, event) -> None:  # noqa: N802 — Qt API
        if self.session.recorder.is_recording:
            self.session.recorder.stop()
        self.session.stop()
        super().closeEvent(event)
