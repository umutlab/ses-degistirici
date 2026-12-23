//! Türkçe ve İngilizce metinler. Her dil tam bir `Strings` olduğundan eksik çeviri derlenmez.

use crate::audio::AudioError;
use crate::audio::recorder::RecordError;
use crate::engine::presets::Mode;
use crate::settings::Language;

pub const WINDOW_TITLES: [&str; 2] = [TR.title, EN.title];

pub(super) struct Strings {
    pub title: &'static str,
    pub live_off: &'static str,
    pub live_on: &'static str,
    pub live_starting: &'static str,
    pub live_waiting: &'static str,
    pub live_off_hint: &'static str,
    pub live_waiting_hint: &'static str,
    pub sending_to: &'static str,
    pub sending_nowhere: &'static str,
    pub own_voice: &'static str,
    pub you: &'static str,
    pub changed: &'static str,
    pub speak: &'static str,
    modes: [&'static str; 5],
    pub intensity: &'static str,
    pub percent: &'static str,
    pub microphone: &'static str,
    pub output: &'static str,
    pub output_none: &'static str,
    pub monitor: &'static str,
    pub not_found: &'static str,
    pub searching: &'static str,
    pub level: &'static str,
    pub record: &'static str,
    pub record_stop: &'static str,
    pub open_folder: &'static str,
    pub saved: &'static str,
    pub saved_with_gaps: &'static str,
    pub no_cable: &'static str,
    pub get_cable: &'static str,
    pub discord_hint: &'static str,
    pub how: &'static str,
    pub settings: &'static str,
    pub language: &'static str,
    pub version: &'static str,
    pub close: &'static str,
    pub guide_title: &'static str,
    pub guide_steps: [(&'static str, &'static str); 3],
    pub guide_cable_ok: &'static str,
    pub guide_cable_missing: &'static str,
    pub guide_done: &'static str,
    pub no_microphone: &'static str,
    pub fallback: &'static str,
    pub absent: &'static str,
    pub settings_damaged: &'static str,
    pub nothing_recorded: &'static str,
    pub monitor_failed: &'static str,
    pub folder_failed: &'static str,
    pub settings_failed: &'static str,
    access_denied: &'static str,
    busy: &'static str,
    lost: &'static str,
    service: &'static str,
    other: &'static str,
    cannot_create: &'static str,
    write_failed: &'static str,
}

impl Strings {
    pub fn of(language: Language) -> &'static Strings {
        match language {
            Language::Tr => &TR,
            Language::En => &EN,
        }
    }

    pub fn mode(&self, mode: Mode) -> &'static str {
        let index = Mode::ALL.iter().position(|m| *m == mode).unwrap_or(0);
        self.modes[index]
    }

    pub fn audio_error(&self, error: &AudioError) -> String {
        match error {
            AudioError::AccessDenied => self.access_denied.into(),
            AudioError::DeviceBusy => self.busy.into(),
            AudioError::DeviceLost => self.lost.into(),
            AudioError::ServiceStopped => self.service.into(),
            AudioError::Other(detail) => fill(self.other, detail),
        }
    }

    pub fn record_error(&self, error: &RecordError) -> String {
        match error {
            RecordError::CannotCreate(folder) => fill(self.cannot_create, &folder.display().to_string()),
            RecordError::WriteFailed => self.write_failed.into(),
        }
    }
}

/// Metindeki `{}` yerine değeri koyar.
pub(super) fn fill(template: &str, value: &str) -> String {
    template.replacen("{}", value, 1)
}

static TR: Strings = Strings {
    title: "Ses Değiştirici",
    live_off: "Canlıyı aç",
    live_on: "Canlı açık",
    live_starting: "Açılıyor…",
    live_waiting: "Cihaz bekleniyor",
    live_off_hint: "Kapalı. Sesiniz hiçbir yere gitmiyor.",
    live_waiting_hint: "Ses cihazı çıkarıldı ya da yanıt vermiyor. Düzelince kendiliğinden devam eder.",
    sending_to: "Gidiyor: {}",
    sending_nowhere: "Çıkış seçili değil; ses başka programa gitmiyor.",
    own_voice: "Ses değiştirilmiyor: bu kendi sesiniz",
    you: "Siz",
    changed: "Giden",
    speak: "Konuşunca sesinizin perdesi burada görünür",
    modes: ["Erkek", "Kalın", "İnce", "Kız Sesi", "Kapalı"],
    intensity: "Yoğunluk",
    percent: "%{}",
    microphone: "Mikrofon",
    output: "Çıkış (Discord / oyun)",
    output_none: "Çıkış yok",
    monitor: "Kendimi duy",
    not_found: "Bulunamadı",
    searching: "Aranıyor…",
    level: "seviyesi",
    record: "Kaydet",
    record_stop: "Kaydı bitir",
    open_folder: "Klasörü aç",
    saved: "Kaydedildi: {}",
    saved_with_gaps: "Kaydedildi ama eksik yerleri var (cihaz koptu ya da disk yetişemedi): {}",
    no_cable: "Sanal kablo kurulu değil. Discord'a ses göndermek için VB-Cable gerekir. Kayıt ve kendini duyma kablosuz da çalışır.",
    get_cable: "VB-Cable'ı indir",
    discord_hint: "Discord'da giriş cihazı olarak CABLE Output seçin.",
    how: "Nasıl kurulur?",
    settings: "Ayarlar",
    language: "Dil",
    version: "Sürüm {}",
    close: "Kapat",
    guide_title: "Kurulum",
    guide_steps: [
        (
            "VB-Cable'ı kurun",
            "Ücretsizdir. İndirdiğiniz ZIP'i klasöre çıkarın, VBCABLE_Setup_x64 dosyasını yönetici olarak çalıştırın.",
        ),
        ("Bilgisayarı yeniden başlatın", "Kablo, yeniden başlatınca bu programda kendiliğinden seçilir."),
        ("Discord'u ayarlayın", "Ayarlar → Ses ve Görüntü → Giriş Cihazı: CABLE Output. Sonra burada canlıyı açın."),
    ],
    guide_cable_ok: "VB-Cable kurulu",
    guide_cable_missing: "VB-Cable henüz bulunamadı",
    guide_done: "Anladım",
    no_microphone: "Mikrofon bulunamadı. Bir mikrofon takın; takınca listede görünür.",
    fallback: "{} bağlı değil. Bağlanana kadar başka bir cihaz kullanılacak.",
    absent: "{} bağlı değil. Bağlanınca kendiliğinden seçilir.",
    settings_damaged: "Ayar dosyası okunamadı, varsayılan ayarlar kullanılıyor. Eski dosyanız: {}",
    nothing_recorded: "Mikrofondan hiç ses gelmedi, bu yüzden kayıt dosyası oluşmadı.",
    monitor_failed: "Kendinizi duyamıyorsunuz: {}",
    folder_failed: "Kayıt klasörü açılamadı: {}",
    settings_failed: "Ayarlar kaydedilemedi: {}",
    access_denied: "Windows mikrofona izin vermiyor. Windows Ayarları → Gizlilik ve güvenlik → Mikrofon → \"Masaüstü uygulamalarının mikrofonunuza erişmesine izin verin\" seçeneğini açın.",
    busy: "Ses cihazını başka bir program tek başına kullanıyor. O programı kapatıp yeniden deneyin.",
    lost: "Ses cihazının bağlantısı koptu.",
    service: "Windows ses hizmeti çalışmıyor. Bilgisayarı yeniden başlatın.",
    other: "Ses cihazı açılamadı: {}",
    cannot_create: "Kayıt başlatılamadı: {} klasörüne yazılamıyor. Klasör izinlerini ve Windows Güvenliği'ndeki \"Denetimli klasör erişimi\" ayarını kontrol edin.",
    write_failed: "Kayıt durdu: dosyaya yazılamadı. Diskte yer olup olmadığına bakın.",
};

static EN: Strings = Strings {
    title: "Voice Changer",
    live_off: "Go live",
    live_on: "Live",
    live_starting: "Starting…",
    live_waiting: "Waiting for device",
    live_off_hint: "Off. Your voice isn't going anywhere.",
    live_waiting_hint: "An audio device was disconnected or stopped responding. Live resumes when it's back.",
    sending_to: "Sending to: {}",
    sending_nowhere: "No output selected; other apps can't hear you.",
    own_voice: "Not changed: this is your own voice",
    you: "You",
    changed: "Sent",
    speak: "Speak to see your pitch here",
    modes: ["Man", "Deep", "Thin", "Girl", "Off"],
    intensity: "Intensity",
    percent: "{}%",
    microphone: "Microphone",
    output: "Output (Discord / game)",
    output_none: "No output",
    monitor: "Hear myself",
    not_found: "Not found",
    searching: "Searching…",
    level: "level",
    record: "Record",
    record_stop: "Stop recording",
    open_folder: "Open folder",
    saved: "Saved: {}",
    saved_with_gaps: "Saved, but with gaps (a device dropped out or the disk couldn't keep up): {}",
    no_cable: "No virtual cable installed. You need VB-Cable to send your voice to Discord. Recording and hearing yourself work without it.",
    get_cable: "Get VB-Cable",
    discord_hint: "In Discord, choose CABLE Output as the input device.",
    how: "How to set up",
    settings: "Settings",
    language: "Language",
    version: "Version {}",
    close: "Close",
    guide_title: "Setup",
    guide_steps: [
        ("Install VB-Cable", "It's free. Extract the ZIP you download and run VBCABLE_Setup_x64 as administrator."),
        ("Restart your computer", "After the restart, this app selects the cable automatically."),
        ("Set up Discord", "Settings → Voice & Video → Input Device: CABLE Output. Then go live here."),
    ],
    guide_cable_ok: "VB-Cable is installed",
    guide_cable_missing: "VB-Cable not found yet",
    guide_done: "Got it",
    no_microphone: "No microphone found. Plug one in and it will appear in the list.",
    fallback: "{} isn't connected. Using another device until it's back.",
    absent: "{} isn't connected. It will be selected again when it's back.",
    settings_damaged: "Couldn't read the settings file, so defaults are in use. Your old file: {}",
    nothing_recorded: "No sound came from the microphone, so there is no recording.",
    monitor_failed: "You can't hear yourself: {}",
    folder_failed: "Couldn't open the recordings folder: {}",
    settings_failed: "Couldn't save settings: {}",
    access_denied: "Windows is blocking the microphone. Turn on Windows Settings → Privacy & security → Microphone → \"Let desktop apps access your microphone\".",
    busy: "Another program has exclusive use of the audio device. Close it and try again.",
    lost: "The audio device was disconnected.",
    service: "The Windows audio service isn't running. Restart your computer.",
    other: "Couldn't open the audio device: {}",
    cannot_create: "Couldn't start recording: can't write to {}. Check the folder's permissions and \"Controlled folder access\" in Windows Security.",
    write_failed: "Recording stopped: couldn't write to the file. Check your free disk space.",
};
