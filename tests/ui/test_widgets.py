from PySide6.QtCore import Qt

from ses_degistirici.engine.presets import Mode
from ses_degistirici.ui import i18n
from ses_degistirici.ui.widgets import LevelMeter, ModeSelector, PowerButton, RecordButton


def test_clicking_a_mode_card_emits_mode_and_keeps_single_selection(qtbot):
    sel = ModeSelector()
    qtbot.addWidget(sel)
    with qtbot.waitSignal(sel.mode_changed) as blocker:
        qtbot.mouseClick(sel.cards[Mode.DEEP], Qt.LeftButton)
    assert blocker.args == [Mode.DEEP]
    assert [m for m, c in sel.cards.items() if c.isChecked()] == [Mode.DEEP]


def test_set_mode_checks_card_without_emitting(qtbot):
    sel = ModeSelector()
    qtbot.addWidget(sel)
    with qtbot.assertNotEmitted(sel.mode_changed):
        sel.set_mode(Mode.THIN)
    assert sel.cards[Mode.THIN].isChecked()


def test_power_button_text_reflects_state(qtbot):
    i18n.set_language("tr")
    btn = PowerButton()
    qtbot.addWidget(btn)
    assert btn.text() == "CANLI: KAPALI"
    btn.setChecked(True)
    assert btn.text() == "CANLI: AÇIK"


def test_record_button_formats_elapsed_time(qtbot):
    btn = RecordButton()
    qtbot.addWidget(btn)
    btn.setChecked(True)
    btn.set_elapsed(75)
    assert "01:15" in btn.text()


def test_level_meter_clamps_level(qtbot):
    meter = LevelMeter()
    qtbot.addWidget(meter)
    meter.set_level(3.0)
    assert meter.level == 1.0
    meter.set_level(-1)
    assert meter.level == 0.0


def test_interactive_widgets_meet_touch_target_and_cursor(qtbot):
    sel, power, rec = ModeSelector(), PowerButton(), RecordButton()
    for w in (sel, power, rec):
        qtbot.addWidget(w)
    for btn in [*sel.cards.values(), power, rec]:
        assert btn.minimumHeight() >= 44 and btn.minimumWidth() >= 44
        assert btn.cursor().shape() == Qt.PointingHandCursor
        assert btn.accessibleName()


def test_retranslate_updates_card_labels(qtbot):
    sel = ModeSelector()
    qtbot.addWidget(sel)
    i18n.set_language("en")
    sel.retranslate()
    assert sel.cards[Mode.GIRL].text() == "Girl"
    i18n.set_language("tr")


def test_mode_cards_are_ordered_deepest_first_with_man_card(qtbot):
    i18n.set_language("tr")
    sel = ModeSelector()
    qtbot.addWidget(sel)
    assert list(sel.cards) == [Mode.MAN, Mode.DEEP, Mode.THIN, Mode.GIRL, Mode.OFF]
    assert sel.cards[Mode.MAN].text() == "Erkek"
    assert "(1)" in sel.cards[Mode.MAN].toolTip()
