//! Ana pencere: durum, olaylar ve yerleşim.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, CentralPanel, ComboBox, Frame, Id, Key, Layout, Margin, Modal, OpenUrl, Panel, RichText, ScrollArea, Slider,
    Stroke, Ui, vec2,
};

use super::i18n::{Strings, fill};
use super::icons::{self, Icon};
use super::theme::{self, *};
use super::widgets::{ButtonLook, button_width, icon_button, level_meter, mode_card, pitch_strip};
use crate::audio::AudioError;
use crate::audio::devices::{Device, DeviceList, DeviceWatcher, find_saved};
use crate::audio::recorder::Recorder;
use crate::audio::session::{LiveSession, Meters, Route, Status};
use crate::engine::presets::{Mode, VoiceParams};
use crate::settings::{self, Language, Settings};

pub const WINDOW_SIZE: [f32; 2] = [460.0, 800.0];
const CABLE_URL: &str = "https://vb-audio.com/Cable/";
const SAVE_DELAY: Duration = Duration::from_millis(500);
const RETRY_DELAY: Duration = Duration::from_secs(1);
/// Cihaz listede göründüğü hâlde açılmıyorsa bu kadar denenir; sonra yalnızca takma/çıkarma beklenir.
const MAX_RETRIES: u32 = 5;
const PITCH_HOLD: Duration = Duration::from_millis(400);
/// Bundan sessiz girişte (≈ -40 dB) perde gösterilmez: oda gürültüsünün "perdesi" kafa karıştırır.
const PITCH_MIN_PEAK: f32 = 0.01;

enum Live {
    Off,
    On(LiveSession),
    /// Cihaz koptu; kullanıcı kapatana dek geri gelmesi beklenir.
    Waiting {
        retry_at: Option<Instant>,
    },
}

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Warning,
    Error,
}

struct Notice {
    tone: Tone,
    text: String,
}

#[derive(Default)]
struct Chosen {
    microphone: Option<Device>,
    output: Option<Device>,
    monitor: Option<Device>,
}

/// Ekranda titremeyen, yumuşatılmış değerler.
#[derive(Default)]
struct Display {
    input: f32,
    output: f32,
    pitch: Option<f32>,
    pitch_seen: Option<Instant>,
    latency_ms: f32,
}

impl Display {
    fn update(&mut self, meters: Meters) {
        let fall = |shown: f32, new: f32| if new > shown { new } else { shown + (new - shown) * 0.25 };
        self.input = fall(self.input, meters.input_peak);
        self.output = fall(self.output, meters.output_peak);
        match meters.pitch_hz.filter(|_| meters.input_peak >= PITCH_MIN_PEAK) {
            Some(hz) => {
                self.pitch = Some(self.pitch.map_or(hz, |shown| shown + (hz - shown) * 0.3));
                self.pitch_seen = Some(Instant::now());
                self.latency_ms = if self.latency_ms == 0.0 {
                    meters.latency_ms
                } else {
                    self.latency_ms + (meters.latency_ms - self.latency_ms) * 0.05
                };
            }
            None if self.pitch_seen.is_none_or(|t| t.elapsed() > PITCH_HOLD) => self.pitch = None,
            None => {}
        }
    }
}

pub struct App {
    strings: &'static Strings,
    settings: Settings,
    settings_path: PathBuf,
    save_at: Option<Instant>,
    watcher: Option<DeviceWatcher>,
    /// İlk tarama bitene dek `None`.
    devices: Option<DeviceList>,
    chosen: Chosen,
    live: Live,
    retries: u32,
    monitor_down: bool,
    recorder: Recorder,
    /// Canlıyı kayıt düğmesi açtıysa kayıt bitince canlı da kapanır.
    live_for_recording: bool,
    notice: Option<Notice>,
    saved: Option<String>,
    guide_open: bool,
    display: Display,
    /// Ekran görüntüsü üretirken gösterilecek sabit değerler (gerçek ses akışı yok).
    demo: Option<Meters>,
}

impl App {
    pub fn new(ctx: &egui::Context, settings_path: PathBuf, recordings: PathBuf) -> Self {
        let repaint = ctx.clone();
        let mut app = Self::without_devices(ctx, settings_path, recordings);
        app.watcher = Some(DeviceWatcher::spawn(move || repaint.request_repaint()));
        app
    }

    /// Cihaz izlemeden kurar: testler ve ekran görüntüleri cihaz listesini kendisi verir.
    fn without_devices(ctx: &egui::Context, settings_path: PathBuf, recordings: PathBuf) -> Self {
        theme::install(ctx);
        let settings = settings::load(&settings_path);
        App {
            strings: Strings::of(settings.language),
            guide_open: !settings.first_run_done,
            settings,
            settings_path,
            save_at: None,
            watcher: None,
            devices: None,
            chosen: Chosen::default(),
            live: Live::Off,
            retries: 0,
            monitor_down: false,
            recorder: Recorder::new(recordings),
            live_for_recording: false,
            notice: None,
            saved: None,
            display: Display::default(),
            demo: None,
        }
    }

    #[doc(hidden)]
    pub fn demo(ctx: &egui::Context, settings_path: PathBuf, devices: DeviceList, live: Option<Meters>) -> Self {
        let mut app = Self::without_devices(ctx, settings_path, std::env::temp_dir());
        app.devices_changed(devices);
        app.demo = live;
        app
    }

    // ------------------------------------------------------------------ olaylar

    /// Ekran çizilmese de (küçültülmüş pencere) çalışması gereken işler.
    fn tick(&mut self, ctx: &egui::Context) {
        if let Some(update) = self.watcher.as_ref().and_then(DeviceWatcher::take_update) {
            match update {
                Ok(list) => self.devices_changed(list),
                Err(error) => {
                    self.devices.get_or_insert_default();
                    self.show_error(self.strings.audio_error(&error));
                }
            }
        }
        self.poll_live();
        if self.recorder.ended_by_itself() {
            self.finish_recording();
        }
        if self.save_at.is_some_and(|at| Instant::now() >= at) {
            self.save_now();
        }
        match (&self.live, self.save_at) {
            _ if self.demo.is_some() => {}
            (Live::On(_), _) => ctx.request_repaint_after(Duration::from_millis(33)),
            (Live::Waiting { .. }, _) | (Live::Off, Some(_)) => ctx.request_repaint_after(Duration::from_millis(250)),
            (Live::Off, None) => {}
        }
    }

    fn devices_changed(&mut self, list: DeviceList) {
        let s = &self.settings;
        let saved_mic = find_saved(list.microphones.iter(), s.input_id.as_deref(), s.input_name.as_deref());
        let saved_out = find_saved(list.outputs.iter(), s.output_id.as_deref(), s.output_name.as_deref());
        let speakers: Vec<&Device> = list.speakers().collect();
        let saved_monitor = find_saved(speakers.iter().copied(), s.monitor_id.as_deref(), s.monitor_name.as_deref());

        // Canlıyken seçim sabittir: kopan mikrofonun yerine habersizce başkası (ör. web kamerası) açılmaz.
        if matches!(self.live, Live::Off) {
            let absent = [(&s.input_name, saved_mic.is_none()), (&s.output_name, saved_out.is_none() && !s.output_off)]
                .into_iter()
                .find_map(|(name, missing)| name.clone().filter(|_| missing));
            self.chosen = Chosen {
                microphone: saved_mic.or(list.microphones.first()).cloned(),
                // Kayıtlı çıkış yoksa yalnızca sanal kabloya geçilir; hoparlöre asla kendiliğinden ses verilmez.
                output: if s.output_off { None } else { saved_out.or(list.cable()).cloned() },
                monitor: saved_monitor.or(speakers.first().copied()).cloned(),
            };
            let first_scan = self.devices.is_none();
            if let Some(name) = absent.filter(|_| first_scan) {
                self.notice = Some(Notice { tone: Tone::Warning, text: fill(self.strings.fallback, &name) });
            }
        }
        self.devices = Some(list);
        self.retries = 0;
        match self.live {
            Live::Waiting { .. } => self.live = Live::Waiting { retry_at: Some(Instant::now() + RETRY_DELAY / 2) },
            Live::On(_) if self.monitor_down && self.all_present() => self.open_session(),
            Live::On(_) | Live::Off => {}
        }
    }

    fn route(&self) -> Option<Route> {
        Some(Route {
            microphone: self.chosen.microphone.clone()?,
            output: self.chosen.output.clone(),
            monitor: self.chosen.monitor.clone().filter(|_| self.settings.monitor_on),
        })
    }

    fn all_present(&self) -> bool {
        let (Some(list), Some(route)) = (&self.devices, self.route()) else { return false };
        let has = |all: &[Device], wanted: &Device| all.iter().any(|d| d.id == wanted.id);
        has(&list.microphones, &route.microphone)
            && [&route.output, &route.monitor].into_iter().flatten().all(|d| has(&list.outputs, d))
    }

    fn params(&self) -> VoiceParams {
        self.settings.mode.params(self.settings.intensity)
    }

    fn is_live(&self) -> bool {
        !matches!(self.live, Live::Off) || self.demo.is_some()
    }

    fn start_live(&mut self) {
        self.notice = None;
        self.retries = 0;
        if self.chosen.microphone.is_none() {
            self.show_error(self.strings.no_microphone.into());
            return;
        }
        self.open_session();
    }

    fn open_session(&mut self) {
        if let Some(route) = self.route() {
            self.monitor_down = false;
            self.live = Live::On(LiveSession::start(route, self.params(), self.recorder.tap()));
        }
    }

    fn stop_live(&mut self) {
        self.live = Live::Off;
        self.live_for_recording = false;
        self.display = Display::default();
        self.finish_recording();
        // Canlıyken ertelenen cihaz seçimi güncellemesi
        if let Some(list) = self.devices.clone() {
            self.devices_changed(list);
        }
    }

    fn toggle_live(&mut self) {
        if self.is_live() { self.stop_live() } else { self.start_live() }
    }

    fn poll_live(&mut self) {
        match &self.live {
            Live::Off => {}
            Live::Waiting { retry_at } => {
                if retry_at.is_some_and(|at| Instant::now() >= at) {
                    if self.all_present() {
                        self.open_session();
                    } else {
                        self.live = Live::Waiting { retry_at: None };
                    }
                }
            }
            Live::On(session) => {
                if let Some(error) = session.take_monitor_error() {
                    self.monitor_down = true;
                    let detail = self.strings.audio_error(&error);
                    self.notice =
                        Some(Notice { tone: Tone::Warning, text: fill(self.strings.monitor_failed, &detail) });
                }
                match session.status() {
                    Status::Starting => {}
                    Status::Running => self.display.update(session.meters()),
                    Status::Failed(AudioError::DeviceLost) => {
                        self.retries += 1;
                        let retry_at = (self.retries <= MAX_RETRIES).then(|| Instant::now() + RETRY_DELAY);
                        self.live = Live::Waiting { retry_at };
                        self.display = Display::default();
                    }
                    Status::Failed(error) => {
                        self.stop_live();
                        self.show_error(self.strings.audio_error(&error));
                    }
                }
            }
        }
    }

    fn voice_changed(&mut self) {
        if let Live::On(session) = &self.live {
            session.set_params(self.params());
        }
        self.schedule_save();
    }

    fn route_changed(&mut self) {
        self.schedule_save();
        if !matches!(self.live, Live::Off) {
            self.notice = None;
            self.open_session();
        }
    }

    fn toggle_recording(&mut self) {
        if self.recorder.is_recording() {
            let close_live = self.live_for_recording;
            self.finish_recording();
            if close_live {
                self.stop_live();
            }
            return;
        }
        let was_live = self.is_live();
        if !was_live {
            self.start_live();
            if !self.is_live() {
                return;
            }
        }
        self.saved = None;
        match self.recorder.start() {
            Ok(()) => self.live_for_recording = !was_live,
            Err(error) => {
                if !was_live {
                    self.stop_live();
                }
                self.show_error(self.strings.record_error(&error));
            }
        }
    }

    fn finish_recording(&mut self) {
        match self.recorder.stop() {
            None => {}
            Some(Ok(done)) => {
                let name = done.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let template = if done.dropped == 0 { self.strings.saved } else { self.strings.saved_with_gaps };
                self.saved = Some(fill(template, &name));
            }
            Some(Err(error)) => self.show_error(self.strings.record_error(&error)),
        }
    }

    fn show_error(&mut self, text: String) {
        self.notice = Some(Notice { tone: Tone::Error, text });
    }

    fn schedule_save(&mut self) {
        self.save_at = Some(Instant::now() + SAVE_DELAY);
    }

    fn save_now(&mut self) {
        self.save_at = None;
        if let Err(error) = settings::save(&self.settings_path, &self.settings) {
            self.show_error(fill(self.strings.settings_failed, &error.to_string()));
        }
    }

    fn close_guide(&mut self) {
        self.guide_open = false;
        if !self.settings.first_run_done {
            self.settings.first_run_done = true;
            self.schedule_save();
        }
    }

    /// 1–5 mod seçer, Boşluk canlıyı açıp kapatır. Klavyeyle bir denetime odaklanılmışsa tuş onundur.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.guide_open || egui::Popup::is_any_open(ctx) || ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        let keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];
        let (mode, space) = ctx.input(|i| {
            let plain = i.modifiers.is_none();
            let mode = keys.iter().zip(Mode::ALL).find(|(key, _)| plain && i.key_pressed(**key)).map(|(_, m)| m);
            // Basılı tutunca gelen tekrarlar canlıyı sürekli açıp kapatmasın.
            let space = plain
                && i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Key { key: Key::Space, pressed: true, repeat: false, .. }));
            (mode, space)
        });
        if let Some(mode) = mode {
            self.settings.mode = mode;
            self.voice_changed();
        }
        if space && self.devices.is_some() {
            self.toggle_live();
        }
    }

    // ------------------------------------------------------------------ yerleşim

    #[doc(hidden)]
    pub fn contents(&mut self, ui: &mut Ui) {
        self.shortcuts(ui.ctx());
        // Kayıt çubuğu kaydırma alanının dışında: pencere ne kadar küçük olursa olsun görünür.
        let bar = Frame::new().fill(SURFACE).inner_margin(Margin::symmetric(16, 12));
        Panel::bottom("kayit").frame(bar).show_separator_line(false).show(ui, |ui| self.record_bar(ui));
        CentralPanel::default().frame(Frame::new().fill(BG)).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    self.header(ui);
                    self.notice(ui);
                    card(ui, |ui| self.live_card(ui));
                    card(ui, |ui| self.voice_card(ui));
                    card(ui, |ui| self.devices_card(ui));
                    self.footer(ui);
                });
            });
        });
        if self.guide_open {
            self.guide(ui.ctx());
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        let s = self.strings;
        ui.horizontal(|ui| {
            ui.heading(s.title);
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button(s.settings, |ui| {
                    ui.label(RichText::new(s.language).small().color(MUTED));
                    for (language, name) in [(Language::Tr, "Türkçe"), (Language::En, "English")] {
                        if ui.selectable_label(self.settings.language == language, name).clicked() {
                            self.settings.language = language;
                            self.strings = Strings::of(language);
                            // Eski dildeki iletiler ekranda kalmasın.
                            (self.notice, self.saved) = (None, None);
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(self.strings.title.into()));
                            self.schedule_save();
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui.button(s.how).clicked() {
                        self.guide_open = true;
                        ui.close();
                    }
                    ui.label(RichText::new(fill(s.version, env!("CARGO_PKG_VERSION"))).small().color(MUTED));
                });
            });
        });
    }

    fn notice(&mut self, ui: &mut Ui) {
        let Some(notice) = &self.notice else { return };
        let (color, icon) = match notice.tone {
            Tone::Warning => (WARNING, Icon::Warning),
            Tone::Error => (RECORD, Icon::Warning),
        };
        let mut dismissed = false;
        Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, color)).corner_radius(12).inner_margin(12).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                glyph(ui, icon, 20.0, color);
                let close = ui.with_layout(Layout::right_to_left(egui::Align::Min), |ui| {
                    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::click());
                    let label = self.strings.close;
                    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    let tint = if response.hovered() || response.has_focus() { TEXT } else { MUTED };
                    icons::paint(ui.painter(), rect.shrink(6.0), Icon::Close, tint);
                    if response.has_focus() {
                        ui.painter().rect_stroke(rect, 6.0, Stroke::new(2.0, TEXT), egui::StrokeKind::Inside);
                    }
                    ui.with_layout(Layout::top_down(egui::Align::Min), |ui| ui.label(&notice.text));
                    response.on_hover_text(label).clicked()
                });
                dismissed = close.inner;
            });
        });
        if dismissed {
            self.notice = None;
        }
    }

    fn live_card(&mut self, ui: &mut Ui) {
        let s = self.strings;
        let (icon, text, look) = match &self.live {
            _ if self.demo.is_some() => (Icon::Power, s.live_on, ButtonLook::filled(LIVE)),
            Live::Off => (Icon::Power, s.live_off, ButtonLook::filled(TEXT)),
            Live::Waiting { .. } => (Icon::Warning, s.live_waiting, ButtonLook::filled(WARNING)),
            Live::On(session) if session.status() == Status::Starting => {
                (Icon::Power, s.live_starting, ButtonLook::PLAIN)
            }
            Live::On(_) => (Icon::Power, s.live_on, ButtonLook::filled(LIVE)),
        };
        let size = vec2(ui.available_width(), 56.0);
        let ready = self.devices.is_some();
        let clicked = ui
            .add_enabled_ui(ready, |ui| {
                icon_button(ui, icon, text, size, theme::strong(18.0), &look, Some(self.is_live())).clicked()
            })
            .inner;
        ui.label(RichText::new(self.live_summary()).color(MUTED));
        let pitch = self.display.pitch.or(self.demo.and_then(|m| m.pitch_hz));
        let pitch = pitch.map(|hz| (hz, hz * self.params().pitch_ratio()));
        pitch_strip(ui, s.you, s.changed, s.speak, pitch);
        if clicked {
            self.toggle_live();
        }
    }

    fn live_summary(&self) -> String {
        let s = self.strings;
        if !self.is_live() {
            return s.live_off_hint.into();
        }
        if matches!(self.live, Live::Waiting { .. }) {
            return s.live_waiting_hint.into();
        }
        let Some(output) = &self.chosen.output else { return s.sending_nowhere.into() };
        let mut text = fill(s.sending_to, short_name(&output.name));
        let latency = self.demo.map_or(self.display.latency_ms, |m| m.latency_ms);
        if latency > 0.0 {
            text += &format!(" · ≈ {latency:.0} ms");
        }
        if self.params().is_identity() { format!("{text}\n{}", s.own_voice) } else { text }
    }

    fn voice_card(&mut self, ui: &mut Ui) {
        let s = self.strings;
        let gap = ui.spacing().item_spacing.x;
        let width = (ui.available_width() - gap * 4.0) / 5.0;
        let mut changed = false;
        ui.horizontal(|ui| {
            for (index, mode) in Mode::ALL.into_iter().enumerate() {
                let selected = self.settings.mode == mode;
                if mode_card(ui, mode, s.mode(mode), index + 1, selected, width).clicked() && !selected {
                    self.settings.mode = mode;
                    changed = true;
                }
            }
        });
        ui.add_enabled_ui(self.settings.mode != Mode::Off, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            ui.horizontal(|ui| {
                let label = ui.label(s.intensity);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut percent = (self.settings.intensity * 100.0).round();
                    let (value, _) = ui.allocate_exact_size(vec2(40.0, 20.0), egui::Sense::hover());
                    let font = egui::FontId::proportional(15.0);
                    let text = fill(s.percent, &format!("{percent:.0}"));
                    ui.painter().text(value.right_center(), egui::Align2::RIGHT_CENTER, text, font, TEXT);
                    ui.spacing_mut().slider_width = ui.available_width();
                    ui.spacing_mut().slider_rail_height = 6.0;
                    let slider = Slider::new(&mut percent, 0.0..=100.0).step_by(1.0).show_value(false);
                    let response = ui.add(slider).labelled_by(label.id);
                    if response.changed() {
                        self.settings.intensity = percent / 100.0;
                        changed = true;
                    }
                });
            });
        });
        if changed {
            self.voice_changed();
        }
    }

    fn devices_card(&mut self, ui: &mut Ui) {
        let s = self.strings;
        let list = self.devices.clone().unwrap_or_default();
        let empty = if self.devices.is_some() { s.not_found } else { s.searching };
        let (input, output) =
            self.demo.map_or((self.display.input, self.display.output), |m| (m.input_peak, m.output_peak));
        let mut changed = false;

        device_label(ui, Icon::Microphone, s.microphone);
        let options = list.microphones.iter();
        if let Some(pick) = device_combo(ui, "mic", s.microphone, self.chosen.microphone.as_ref(), options, None, empty)
        {
            (self.settings.input_id, self.settings.input_name) = identity(pick.as_ref());
            self.chosen.microphone = pick;
            changed = true;
        }
        level_meter(ui, &format!("{} {}", s.microphone, s.level), input);
        ui.add_space(4.0);

        device_label(ui, Icon::Speaker, s.output);
        let options = list.outputs.iter();
        let current = self.chosen.output.as_ref();
        if let Some(pick) = device_combo(ui, "out", s.output, current, options, Some(s.output_none), s.output_none) {
            self.settings.output_off = pick.is_none();
            if pick.is_some() {
                (self.settings.output_id, self.settings.output_name) = identity(pick.as_ref());
            }
            self.chosen.output = pick;
            changed = true;
        }
        level_meter(ui, &format!("{} {}", s.output, s.level), output);
        if self.devices.is_some() && list.cable().is_none() {
            ui.horizontal_top(|ui| {
                glyph(ui, Icon::Warning, 20.0, WARNING);
                ui.vertical(|ui| {
                    ui.label(s.no_cable);
                    if ui.button(s.get_cable).clicked() {
                        ui.ctx().open_url(OpenUrl::new_tab(CABLE_URL));
                    }
                });
            });
        }
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            glyph(ui, Icon::Headphones, 20.0, MUTED);
            changed |= ui.checkbox(&mut self.settings.monitor_on, s.monitor).changed();
        });
        if self.settings.monitor_on {
            let current = self.chosen.monitor.as_ref();
            if let Some(pick) = device_combo(ui, "monitor", s.monitor, current, list.speakers(), None, empty) {
                (self.settings.monitor_id, self.settings.monitor_name) = identity(pick.as_ref());
                self.chosen.monitor = pick;
                changed = true;
            }
        }
        if changed {
            self.route_changed();
        }
    }

    fn record_bar(&mut self, ui: &mut Ui) {
        let s = self.strings;
        let recording = self.recorder.is_recording();
        let font = egui::FontId::proportional(15.0);
        let folder_width = button_width(ui, s.open_folder, &font);
        ui.horizontal(|ui| {
            let size = vec2(ui.available_width() - folder_width - ui.spacing().item_spacing.x, CONTROL_HEIGHT);
            let clicked = if recording {
                let seconds = self.recorder.elapsed().as_secs();
                let text = format!("{}  {:02}:{:02}", s.record_stop, seconds / 60, seconds % 60);
                let look = ButtonLook::filled(RECORD);
                icon_button(ui, Icon::Stop, &text, size, theme::strong(15.0), &look, Some(true)).clicked()
            } else {
                let look = ButtonLook { icon: RECORD, ..ButtonLook::PLAIN };
                ui.add_enabled_ui(self.devices.is_some(), |ui| {
                    icon_button(ui, Icon::Record, s.record, size, theme::strong(15.0), &look, Some(false)).clicked()
                })
                .inner
            };
            if clicked {
                self.toggle_recording();
            }
            let size = vec2(folder_width, CONTROL_HEIGHT);
            if icon_button(ui, Icon::Folder, s.open_folder, size, font, &ButtonLook::PLAIN, None).clicked()
                && crate::platform::open_folder(self.recorder.folder()).is_err()
            {
                self.show_error(fill(s.folder_failed, &self.recorder.folder().display().to_string()));
            }
        });
        if let Some(saved) = &self.saved {
            ui.label(RichText::new(saved).color(MUTED));
        }
    }

    fn footer(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(self.strings.discord_hint).color(MUTED));
            if ui.link(self.strings.how).clicked() {
                self.guide_open = true;
            }
        });
    }

    fn guide(&mut self, ctx: &egui::Context) {
        let s = self.strings;
        let frame = Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(20);
        let modal = Modal::new(Id::unique("kurulum")).frame(frame).show(ctx, |ui| {
            ui.set_width(380.0_f32.min(ctx.content_rect().width() - 72.0));
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.heading(s.guide_title);
            let cable_found = self.devices.as_ref().is_some_and(|d| d.cable().is_some());
            ui.horizontal(|ui| {
                let (icon, color, text) = if cable_found {
                    (Icon::Check, LIVE, s.guide_cable_ok)
                } else {
                    (Icon::Warning, WARNING, s.guide_cable_missing)
                };
                glyph(ui, icon, 18.0, color);
                ui.label(RichText::new(text).color(color));
            });
            for (index, (title, detail)) in s.guide_steps.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    let (number, _) = ui.allocate_exact_size(vec2(18.0, 20.0), egui::Sense::hover());
                    let text = (index + 1).to_string();
                    let anchor = egui::Align2::LEFT_CENTER;
                    ui.painter().text(number.left_center(), anchor, text, theme::strong(18.0), ACCENT);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new(*title).font(theme::strong(15.0)));
                        ui.label(RichText::new(*detail).color(MUTED));
                    });
                });
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if !cable_found && ui.button(s.get_cable).clicked() {
                    ctx.open_url(OpenUrl::new_tab(CABLE_URL));
                }
                ui.button(s.guide_done).clicked()
            })
            .inner
        });
        if modal.inner || modal.should_close() {
            self.close_guide();
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.contents(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.live = Live::Off;
        self.finish_recording();
        if self.save_at.is_some() {
            self.save_now();
        }
    }
}

fn card(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    Frame::new().fill(SURFACE).corner_radius(12).inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        contents(ui);
    });
}

fn glyph(ui: &mut Ui, icon: Icon, size: f32, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    icons::paint(ui.painter(), rect, icon, color);
}

fn device_label(ui: &mut Ui, icon: Icon, text: &str) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.horizontal(|ui| {
            glyph(ui, icon, 20.0, MUTED);
            ui.label(text);
        });
    });
}

/// Cihaz listesi. Kullanıcı farklı bir seçim yaptıysa onu döndürür (`Some(None)` = "yok" seçeneği).
fn device_combo<'a>(
    ui: &mut Ui,
    id: &str,
    label: &str,
    current: Option<&Device>,
    options: impl Iterator<Item = &'a Device>,
    none_option: Option<&str>,
    empty: &str,
) -> Option<Option<Device>> {
    let mut picked = None;
    let shown = current.map_or(empty, |d| d.name.as_str());
    let width = ui.available_width();
    let combo = ComboBox::from_id_salt(id).width(width).height(320.0).truncate().selected_text(shown);
    let response = combo.show_ui(ui, |ui| {
        for device in options {
            let selected = current.is_some_and(|c| c.id == device.id);
            if ui.selectable_label(selected, &device.name).clicked() && !selected {
                picked = Some(Some(device.clone()));
            }
        }
        if let Some(text) = none_option
            && ui.selectable_label(current.is_none(), text).clicked()
            && current.is_some()
        {
            picked = Some(None);
        }
    });
    let spoken = format!("{label}: {shown}");
    response.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &spoken));
    picked
}

fn identity(device: Option<&Device>) -> (Option<String>, Option<String>) {
    device.map(|d| (d.id.clone(), d.name.clone())).unzip()
}

/// "CABLE Input (VB-Audio Virtual Cable)" → "CABLE Input"
fn short_name(name: &str) -> &str {
    name.split(" (").next().unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn device(id: &str, name: &str) -> Device {
        Device { id: id.into(), name: name.into() }
    }

    fn devices(cable: bool) -> DeviceList {
        let mut outputs = vec![device("spk", "Hoparlör (Test)")];
        if cable {
            outputs.push(device("cable", "CABLE Input (VB-Audio Virtual Cable)"));
        }
        DeviceList { microphones: vec![device("mic", "Mikrofon (Test)"), device("cam", "Kamera")], outputs }
    }

    struct Fixture {
        harness: Harness<'static, Option<App>>,
        dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new(settings: &Settings, list: DeviceList) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            settings::save(&path, settings).unwrap();
            let recordings = dir.path().join("kayit");
            let mut list = Some(list);
            let harness = Harness::builder().with_size(WINDOW_SIZE).build_ui_state(
                move |ui, app: &mut Option<App>| {
                    let app = app.get_or_insert_with(|| {
                        let mut app = App::without_devices(ui.ctx(), path.clone(), recordings.clone());
                        app.devices_changed(list.take().unwrap());
                        app
                    });
                    app.tick(ui.ctx());
                    app.contents(ui);
                },
                None,
            );
            let mut fixture = Fixture { harness, dir };
            fixture.step();
            fixture
        }

        fn step(&mut self) {
            self.harness.run_steps(4);
        }

        fn app(&mut self) -> &mut App {
            self.harness.state_mut().as_mut().unwrap()
        }

        fn click(&mut self, label: &str) {
            self.harness.get_by_label(label).click();
            self.step();
        }

        fn press(&mut self, key: Key) {
            self.harness.key_press(key);
            self.step();
        }

        /// Sahte cihazlar açılamaz; oturumun hata verip arayüze yansımasını bekler.
        fn wait_until(&mut self, done: impl Fn(&App) -> bool) {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !done(self.app()) {
                assert!(Instant::now() < deadline, "zaman aşımı");
                std::thread::sleep(Duration::from_millis(10));
                self.step();
            }
        }
    }

    fn ready() -> Settings {
        Settings { first_run_done: true, ..Settings::default() }
    }

    #[test]
    fn cable_is_selected_automatically_but_speakers_never_are() {
        assert_eq!(Fixture::new(&ready(), devices(true)).app().chosen.output.as_ref().unwrap().id, "cable");
        let mut without = Fixture::new(&ready(), devices(false));
        assert_eq!(without.app().chosen.output, None);
        without.harness.get_by_label("VB-Cable'ı indir");
    }

    #[test]
    fn choosing_no_output_survives_a_restart() {
        let settings = Settings { output_off: true, ..ready() };
        assert_eq!(Fixture::new(&settings, devices(true)).app().chosen.output, None);
    }

    #[test]
    fn clicking_and_number_keys_choose_modes() {
        let mut f = Fixture::new(&ready(), devices(true));
        f.click("Erkek");
        assert_eq!(f.app().settings.mode, Mode::Man);
        f.press(Key::Num3); // fareyle tıklama odağı tutmaz, kısayol çalışır
        assert_eq!(f.app().settings.mode, Mode::Thin);
    }

    #[test]
    fn settings_are_saved_after_a_pause_not_on_every_change() {
        let mut f = Fixture::new(&ready(), devices(true));
        f.click("Kalın");
        let path = f.dir.path().join("settings.json");
        assert_eq!(settings::load(&path).mode, Mode::Girl);
        std::thread::sleep(SAVE_DELAY);
        f.step();
        assert_eq!(settings::load(&path).mode, Mode::Deep);
    }

    #[test]
    fn a_lost_device_waits_and_never_switches_microphones() {
        let mut f = Fixture::new(&ready(), devices(true));
        f.press(Key::Space);
        f.wait_until(|app| !matches!(app.live, Live::On(_)));
        // Var olmayan cihaz kimliği: ya "bulunamadı" (bekle) ya da başka hata (kapat ve bildir).
        f.app().live = Live::Waiting { retry_at: None };
        let list = DeviceList { microphones: vec![device("cam", "Kamera")], ..devices(true) };
        f.app().devices_changed(list);
        assert_eq!(f.app().chosen.microphone.as_ref().unwrap().id, "mic");
        assert!(!f.app().all_present());
        f.step();
        f.click("Cihaz bekleniyor"); // kullanıcı vazgeçebilir
        assert!(matches!(f.app().live, Live::Off));
        assert_eq!(f.app().chosen.microphone.as_ref().unwrap().id, "cam");
    }

    #[test]
    fn going_live_without_a_microphone_explains_why() {
        let mut f = Fixture::new(&ready(), DeviceList { microphones: vec![], ..devices(true) });
        f.click("Canlıyı aç");
        assert!(!f.app().is_live());
        f.harness.get_by_label_contains("Mikrofon bulunamadı");
        f.click("Kapat");
        assert!(f.app().notice.is_none());
    }

    #[test]
    fn missing_saved_device_is_reported_but_the_choice_is_kept() {
        let settings = Settings { input_name: Some("USB Mikrofon".into()), ..ready() };
        let mut f = Fixture::new(&settings, devices(true));
        f.harness.get_by_label_contains("USB Mikrofon bağlı değil");
        assert_eq!(f.app().chosen.microphone.as_ref().unwrap().id, "mic");
        let mut list = devices(true);
        list.microphones.push(device("usb", "USB Mikrofon"));
        f.app().devices_changed(list);
        assert_eq!(f.app().chosen.microphone.as_ref().unwrap().id, "usb");
    }

    #[test]
    fn first_run_guide_closes_once() {
        let mut f = Fixture::new(&Settings::default(), devices(false));
        f.press(Key::Space); // rehber açıkken kısayol canlıyı açmamalı
        assert!(!f.app().is_live());
        f.click("Anladım");
        assert!(!f.app().guide_open && f.app().settings.first_run_done);
    }

    #[test]
    fn switching_language_translates_everything() {
        let mut f = Fixture::new(&ready(), devices(true));
        f.click("Ayarlar");
        f.click("English");
        f.harness.get_by_label("Go live");
        assert!(f.harness.query_by_label("Canlıyı aç").is_none());
    }

    #[test]
    fn recording_error_reaches_the_user_and_live_is_closed_again() {
        let mut f = Fixture::new(&ready(), devices(true));
        let blocker = f.dir.path().join("dosya");
        std::fs::write(&blocker, "").unwrap();
        f.app().recorder = Recorder::new(blocker);
        f.click("Kaydet");
        assert!(!f.app().is_live());
        f.harness.get_by_label_contains("Kayıt başlatılamadı");
    }
}
