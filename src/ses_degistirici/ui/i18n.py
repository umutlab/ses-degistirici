"""Basit çeviri sözlüğü: Türkçe (varsayılan) ve İngilizce."""

STRINGS: dict[str, dict[str, str]] = {
    "tr": {
        "app.title": "Ses Değiştirici",
        "live.on": "CANLI: AÇIK",
        "live.off": "CANLI: KAPALI",
        "live.tooltip": "Canlı ses değiştirmeyi aç/kapat (Boşluk)",
        "latency": "{ms} ms gecikme",
        "mode.man": "Erkek",
        "mode.deep": "Kalın",
        "mode.thin": "İnce",
        "mode.girl": "Kız Sesi",
        "mode.off": "Kapalı",
        "intensity": "Yoğunluk",
        "intensity.low": "Hafif",
        "intensity.high": "Güçlü",
        "device.input": "Mikrofon",
        "device.output": "Çıkış (Discord / oyun)",
        "device.monitor": "Kendimi duy",
        "device.none_cable": "Sanal kablo yok",
        "record.start": "KAYDET",
        "record.stop": "DURDUR",
        "record.open_folder": "Klasörü aç",
        "record.saved": "Kaydedildi: {name}",
        "hint.discord": "Discord'da giriş cihazı olarak \"CABLE Output\" seçin.",
        "hint.how": "Nasıl?",
        "warn.no_cable": "Sanal kablo bulunamadı. Discord'a ses göndermek için VB-Cable kurun; kayıt ve kendini duyma yine çalışır.",
        "warn.install": "VB-Cable'ı indir",
        "settings": "Ayarlar",
        "settings.language": "Dil",
        "settings.guide": "Kurulum rehberini göster",
        "guide.title": "Kurulum — 3 adım",
        "guide.step1": "1. VB-Cable'ı indirin ve kurun (ücretsiz): vb-audio.com/Cable",
        "guide.step2": "2. Bilgisayarı yeniden başlatın.",
        "guide.step3": "3. Discord → Ayarlar → Ses ve Görüntü → Giriş Cihazı: \"CABLE Output\". Bu programda Çıkış: \"CABLE Input\".",
        "guide.open": "İndirme sayfasını aç",
        "guide.done": "Anladım",
        "error.title": "Hata",
        "error.no_mic": "Mikrofon bulunamadı. Bir mikrofon takıp programı yeniden başlatın.",
        "error.folder": "Kayıt klasörü açılamadı: {folder}",
        "warn.missing_device": "Kayıtlı cihaz bulunamadı: {names}. Başka bir cihaz seçildi.",
        "warn.cable_as_mic": "Sanal kablo mikrofon olarak kullanılamaz (ses gitmez). Gerçek mikrofon seçildi: {name}. \"CABLE Output\" yalnızca Discord'da giriş cihazı olmalı.",
    },
    "en": {
        "app.title": "Voice Changer",
        "live.on": "LIVE: ON",
        "live.off": "LIVE: OFF",
        "live.tooltip": "Toggle live voice changing (Space)",
        "latency": "{ms} ms latency",
        "mode.man": "Man",
        "mode.deep": "Deep",
        "mode.thin": "Thin",
        "mode.girl": "Girl",
        "mode.off": "Off",
        "intensity": "Intensity",
        "intensity.low": "Subtle",
        "intensity.high": "Strong",
        "device.input": "Microphone",
        "device.output": "Output (Discord / game)",
        "device.monitor": "Hear myself",
        "device.none_cable": "No virtual cable",
        "record.start": "RECORD",
        "record.stop": "STOP",
        "record.open_folder": "Open folder",
        "record.saved": "Saved: {name}",
        "hint.discord": "In Discord, choose \"CABLE Output\" as your input device.",
        "hint.how": "How?",
        "warn.no_cable": "No virtual cable found. Install VB-Cable to send your voice to Discord; recording and hearing yourself still work.",
        "warn.install": "Download VB-Cable",
        "settings": "Settings",
        "settings.language": "Language",
        "settings.guide": "Show setup guide",
        "guide.title": "Setup — 3 steps",
        "guide.step1": "1. Download and install VB-Cable (free): vb-audio.com/Cable",
        "guide.step2": "2. Restart your computer.",
        "guide.step3": "3. Discord → Settings → Voice & Video → Input Device: \"CABLE Output\". In this app, Output: \"CABLE Input\".",
        "guide.open": "Open download page",
        "guide.done": "Got it",
        "error.title": "Error",
        "error.no_mic": "No microphone found. Plug one in and restart the app.",
        "error.folder": "Could not open the recordings folder: {folder}",
        "warn.missing_device": "Saved device not found: {names}. Another device was selected.",
        "warn.cable_as_mic": "The virtual cable can't be the microphone (no sound would pass). Real microphone selected: {name}. \"CABLE Output\" belongs only in Discord's input device.",
    },
}

_language = "tr"


def set_language(code: str) -> None:
    global _language
    _language = code if code in STRINGS else "tr"


def current_language() -> str:
    return _language


def t(key: str) -> str:
    return STRINGS[_language].get(key, key)
