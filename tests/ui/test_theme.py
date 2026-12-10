import pytest

from ses_degistirici.ui import theme


def luminance(hex_color: str) -> float:
    rgb = [int(hex_color[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    lin = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast(a: str, b: str) -> float:
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


@pytest.mark.parametrize("fg,bg", [
    ("text", "bg"), ("text", "surface"), ("muted", "bg"), ("muted", "surface"),
    ("text", "accent"), ("on_live", "live"), ("on_record", "record"), ("on_warning", "warning"),
])
def test_text_pairs_meet_wcag_aa(fg, bg):
    assert contrast(theme.COLORS[fg], theme.COLORS[bg]) >= 4.5


def test_palette_matches_design_spec():
    c = theme.COLORS
    assert (c["bg"], c["surface"], c["accent"], c["accent_hover"], c["live"], c["text"], c["muted"]) == (
        "#0F0F23", "#1E1B4B", "#4338CA", "#6366F1", "#22C55E", "#F8FAFC", "#CBD5E1")


def test_stylesheet_uses_palette():
    qss = theme.stylesheet()
    for key in ("bg", "surface", "accent", "accent_hover", "text", "muted"):
        assert theme.COLORS[key] in qss


def test_every_icon_file_exists():
    for name in theme.ICON_NAMES:
        assert (theme.ASSETS / "icons" / f"{name}.svg").is_file(), name


def test_error_text_readable_on_cards():
    assert contrast(theme.COLORS["error_text"], theme.COLORS["surface"]) >= 4.5
    assert contrast(theme.COLORS["error_text"], theme.COLORS["bg"]) >= 4.5


@pytest.mark.parametrize("bg", ["surface", "bg"])
def test_control_borders_meet_non_text_contrast(bg):
    assert contrast(theme.COLORS["border"], theme.COLORS[bg]) >= 3.0
