from ses_degistirici.ui import i18n


def test_turkish_and_english_have_identical_keys():
    assert set(i18n.STRINGS["tr"]) == set(i18n.STRINGS["en"])


def test_translate_switches_language_and_falls_back_to_key():
    i18n.set_language("en")
    assert i18n.t("mode.girl") == "Girl"
    i18n.set_language("tr")
    assert i18n.t("mode.girl") == "Kız Sesi"
    assert i18n.t("olmayan.anahtar") == "olmayan.anahtar"


def test_unknown_language_falls_back_to_turkish():
    i18n.set_language("xx")
    assert i18n.current_language() == "tr"
