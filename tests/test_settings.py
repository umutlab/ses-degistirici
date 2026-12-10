import json

from ses_degistirici.settings import Settings, default_path, load, save


def test_round_trip(tmp_path):
    path = tmp_path / "a" / "settings.json"
    s = Settings(mode="DEEP", intensity=0.4, input_name="Mik", output_name="CABLE Input",
                 monitor_name="Kulaklık", monitor_on=True, language="en", first_run_done=True)
    save(path, s)
    assert load(path) == s


def test_missing_file_gives_defaults(tmp_path):
    assert load(tmp_path / "yok.json") == Settings()


def test_corrupt_json_gives_defaults(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text("{bozuk", encoding="utf-8")
    assert load(path) == Settings()


def test_invalid_fields_fall_back_individually(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text(json.dumps({"mode": "UNKNOWN", "intensity": "çok", "language": "en",
                                "monitor_on": "evet", "extra": 1}), encoding="utf-8")
    s = load(path)
    assert s.language == "en"
    assert s.mode == Settings().mode and s.intensity == Settings().intensity
    assert s.monitor_on is False


def test_intensity_is_clamped_on_load(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text(json.dumps({"intensity": 5}), encoding="utf-8")
    assert load(path).intensity == 1.0


def test_default_path_is_under_appdata(monkeypatch, tmp_path):
    monkeypatch.setenv("APPDATA", str(tmp_path))
    assert default_path() == tmp_path / "SesDegistirici" / "settings.json"


def test_nan_and_huge_intensity_fall_back(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text('{"intensity": NaN}', encoding="utf-8")
    assert load(path).intensity == Settings().intensity
    path.write_text('{"intensity": 1' + "0" * 400 + "}", encoding="utf-8")
    assert load(path).intensity == Settings().intensity


def test_deeply_nested_json_gives_defaults(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text("[" * 100000, encoding="utf-8")
    assert load(path) == Settings()


def test_save_ignores_leftover_fixed_tmp_name_and_leaves_no_tmp(tmp_path):
    path = tmp_path / "settings.json"
    (tmp_path / "settings.tmp").mkdir()  # eski/ele geçirilmiş sabit ad engel olmamalı
    save(path, Settings(mode="DEEP"))
    assert load(path).mode == "DEEP"
    assert [p.name for p in tmp_path.iterdir() if p.name != "settings.tmp"] == ["settings.json"]


def test_overlong_device_name_is_rejected(tmp_path):
    path = tmp_path / "settings.json"
    path.write_text('{"input_name": "' + "x" * 5000 + '"}', encoding="utf-8")
    assert load(path).input_name is None


def test_man_mode_is_saved_and_loaded(tmp_path):
    path = tmp_path / "settings.json"
    save(path, Settings(mode="MAN"))
    assert load(path).mode == "MAN"
