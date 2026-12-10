import pytest
from PySide6.QtCore import Qt
from PySide6.QtWidgets import QApplication

from ses_degistirici import settings as settings_mod
from ses_degistirici.audio.devices import Device
from ses_degistirici.audio.live_session import AudioError
from ses_degistirici.audio.recorder import Recorder
from ses_degistirici.engine.presets import Mode, VoiceParams, params_for
from ses_degistirici.settings import Settings
from ses_degistirici.ui import i18n
from ses_degistirici.ui import main_window as mw
from ses_degistirici.ui.main_window import MainWindow

MIC = Device(1, "Mikrofon (Realtek)", True, False)
SPEAKER = Device(2, "Hoparlör (Realtek)", False, True)
CABLE = Device(3, "CABLE Input (VB-Audio Virtual Cable)", False, True)


class FakeSession:
    def __init__(self, recorder):
        self.recorder = recorder
        self.params: VoiceParams | None = None
        self.started_with = None
        self.is_running = False
        self.last_error = None
        self.input_level = 0.3
        self.output_level = 0.4
        self.latency_ms = 70.8
        self.fail_with: str | None = None

    def set_params(self, p):
        self.params = p

    def start(self, mic, out, monitor):
        if self.fail_with:
            raise AudioError(self.fail_with)
        self.started_with = (mic, out, monitor)
        self.is_running = True

    def stop(self):
        self.is_running = False


@pytest.fixture
def make_window(qtbot, tmp_path):
    def factory(devices=(MIC, SPEAKER, CABLE), settings=Settings(first_run_done=True)):
        i18n.set_language("tr")
        path = tmp_path / "settings.json"
        settings_mod.save(path, settings)
        session = FakeSession(Recorder(tmp_path / "kayit"))
        win = MainWindow(session, path, list(devices))
        qtbot.addWidget(win)
        win.show()
        win.activateWindow()
        if settings.first_run_done:  # rehber açıksa etkin pencere odur
            qtbot.waitUntil(win.isActiveWindow, timeout=1000)
        return win, session, path
    return factory


def test_mode_and_intensity_changes_update_session_and_settings(make_window, qtbot):
    win, session, path = make_window()
    qtbot.mouseClick(win.modes.cards[Mode.DEEP], Qt.LeftButton)
    win.intensity.setValue(50)
    assert session.params == params_for(Mode.DEEP, 0.5)
    saved = settings_mod.load(path)
    assert saved.mode == "DEEP" and saved.intensity == 0.5


def test_number_keys_select_modes_and_space_toggles_live(make_window, qtbot):
    win, session, _ = make_window()
    qtbot.keyClick(win, Qt.Key_1)
    assert win.modes.current_mode() == Mode.MAN
    qtbot.keyClick(win, Qt.Key_3)
    assert win.modes.current_mode() == Mode.THIN
    qtbot.keyClick(win, Qt.Key_5)
    assert win.modes.current_mode() == Mode.OFF
    qtbot.keyClick(win, Qt.Key_Space)
    assert session.is_running and win.power.isChecked()
    qtbot.keyClick(win, Qt.Key_Space)
    assert not session.is_running and not win.power.isChecked()


def test_live_uses_cable_by_default(make_window, qtbot):
    win, session, _ = make_window()
    qtbot.mouseClick(win.power, Qt.LeftButton)
    assert session.started_with == (MIC, CABLE, None)
    assert win.latency_label.text() == "71 ms gecikme"


def test_no_cable_shows_warning_and_live_still_starts(make_window, qtbot):
    win, session, _ = make_window(devices=(MIC, SPEAKER))
    assert win.cable_warning.isVisible()
    assert win.output_combo.currentData() is None
    qtbot.mouseClick(win.power, Qt.LeftButton)
    assert session.started_with == (MIC, None, None)


def test_monitor_checkbox_adds_monitor_device(make_window, qtbot):
    win, session, _ = make_window()
    win.monitor_check.setChecked(True)
    qtbot.mouseClick(win.power, Qt.LeftButton)
    assert session.started_with == (MIC, CABLE, SPEAKER)


def test_start_failure_shows_error_and_unchecks_power(make_window, qtbot):
    win, session, _ = make_window()
    session.fail_with = "Cihaz 48 kHz desteklemiyor."
    qtbot.mouseClick(win.power, Qt.LeftButton)
    assert not win.power.isChecked()
    assert win.error_label.isVisible() and "48 kHz" in win.error_label.text()


def test_session_error_during_live_is_shown_and_power_turns_off(make_window, qtbot):
    win, session, _ = make_window()
    qtbot.mouseClick(win.power, Qt.LeftButton)
    session.is_running = False
    session.last_error = "Ses cihazı bağlantısı kesildi."
    qtbot.waitUntil(lambda: not win.power.isChecked(), timeout=1000)
    assert "bağlantısı kesildi" in win.error_label.text()


def test_record_starts_live_if_needed_and_saves_file(make_window, qtbot, tmp_path):
    win, session, _ = make_window()
    qtbot.mouseClick(win.record, Qt.LeftButton)
    assert session.is_running and session.recorder.is_recording
    qtbot.mouseClick(win.record, Qt.LeftButton)
    assert not session.recorder.is_recording
    assert "Kaydedildi" in win.saved_label.text()
    assert len(list((tmp_path / "kayit").glob("*.wav"))) == 1


def test_open_folder_opens_recordings_directory(make_window, qtbot, monkeypatch, tmp_path):
    opened = []
    monkeypatch.setattr(mw.QDesktopServices, "openUrl", lambda url: opened.append(url.toLocalFile()))
    win, _, _ = make_window()
    qtbot.mouseClick(win.open_folder, Qt.LeftButton)
    assert opened and opened[0].endswith("kayit")


def test_first_run_shows_setup_guide_and_remembers(make_window, qtbot):
    win, _, path = make_window(settings=Settings(first_run_done=False))
    qtbot.waitUntil(lambda: win.guide is not None and win.guide.isVisible(), timeout=1000)
    win.guide.accept()
    assert settings_mod.load(path).first_run_done is True


def test_language_switch_retranslates_labels(make_window, qtbot):
    win, _, path = make_window()
    win.set_language("en")
    assert win.power.text() == "LIVE: OFF"
    assert win.modes.cards[Mode.GIRL].text() == "Girl"
    assert settings_mod.load(path).language == "en"
    i18n.set_language("tr")


def test_saved_devices_are_restored(make_window):
    win, _, _ = make_window(settings=Settings(first_run_done=True, output_name="Hoparlör (Realtek)",
                                              mode="THIN", intensity=0.3))
    assert win.output_combo.currentData() == SPEAKER
    assert win.modes.current_mode() == Mode.THIN and win.intensity.value() == 30


def test_device_lost_while_recording_stops_everything(make_window, qtbot):
    win, session, _ = make_window()
    qtbot.mouseClick(win.record, Qt.LeftButton)
    assert session.recorder.is_recording
    stopped = []
    session.stop = lambda: (stopped.append(True), setattr(session, "is_running", False))
    session.is_running = False
    session.last_error = "Ses cihazı bağlantısı kesildi."
    qtbot.waitUntil(lambda: not win.power.isChecked(), timeout=1000)
    assert stopped, "akışlar kapatılmalı (Discord'a ses gitmeye devam etmemeli)"
    assert not session.recorder.is_recording and not win.record.isChecked()
    assert "bağlantısı kesildi" in win.error_label.text()


def test_recorder_start_failure_is_shown(make_window, qtbot, monkeypatch):
    from ses_degistirici.audio.recorder import RecorderError

    win, session, _ = make_window()

    def fail():
        raise RecorderError("Kayıt başlatılamadı: klasöre yazılamıyor.")

    monkeypatch.setattr(session.recorder, "start", fail)
    qtbot.mouseClick(win.record, Qt.LeftButton)
    assert not win.record.isChecked()
    assert "Kayıt başlatılamadı" in win.error_label.text()


def test_space_on_focused_record_button_does_not_toggle_live(make_window, qtbot):
    win, session, _ = make_window()
    win.record.setFocus()
    qtbot.keyClick(win.record, Qt.Key_Space)
    assert win.record.isChecked()  # kayıt düğmesi kendi işini yaptı
    assert session.recorder.is_recording
    session.recorder.stop()


def test_digits_in_device_combo_do_not_change_mode(make_window, qtbot):
    win, _, _ = make_window()
    before = win.modes.current_mode()
    win.input_combo.setFocus()
    qtbot.keyClick(win.input_combo, Qt.Key_1)
    assert win.modes.current_mode() == before


def test_missing_saved_device_shows_notice(make_window):
    win, _, _ = make_window(settings=Settings(first_run_done=True, input_name="Eski USB Mikrofon"))
    assert win.error_label.isVisible()
    assert "Eski USB Mikrofon" in win.error_label.text()


def test_tab_order_follows_visual_order_for_monitor_row(make_window):
    win, _, _ = make_window()
    assert win.monitor_check.nextInFocusChain() is win.monitor_combo


CABLE_OUT = Device(4, "CABLE Output (VB-Audio Virtual Cable)", True, False)


def test_virtual_cable_is_never_offered_as_microphone(make_window):
    win, _, _ = make_window(devices=(MIC, SPEAKER, CABLE, CABLE_OUT))
    names = [win.input_combo.itemText(i) for i in range(win.input_combo.count())]
    assert CABLE_OUT.name not in names
    monitors = [win.monitor_combo.itemText(i) for i in range(win.monitor_combo.count())]
    assert not any("CABLE" in n for n in monitors)


def test_saved_cable_as_microphone_is_replaced_by_real_mic_with_notice(make_window, qtbot):
    # Kullanıcının gerçek durumu: mikrofon = "CABLE Output" kaydedilmiş → program sessizlik işliyordu.
    settings = Settings(first_run_done=True, input_name=CABLE_OUT.name, output_name=CABLE.name)
    win, session, path = make_window(devices=(MIC, SPEAKER, CABLE, CABLE_OUT), settings=settings)
    assert win.input_combo.currentData() == MIC
    assert "mikrofon olarak kullanılamaz" in win.error_label.text()
    qtbot.mouseClick(win.power, Qt.LeftButton)
    assert session.started_with[0] == MIC and session.started_with[1] == CABLE
