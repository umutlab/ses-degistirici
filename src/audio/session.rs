//! Canlı oturum: mikrofon → [`VoiceProcessor`] → sanal kablo (+ kendini duy, + kayıt).
//!
//! Her cihazın kendi iş parçacığı vardır. Ses döngüleri bellek ayırmaz, dosyaya dokunmaz ve kilit
//! beklemez. Bir parça hata verirse çıkış susar; gerçek ses hiçbir zaman "yedek" olarak gönderilmez.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rtrb::{Producer, RingBuffer};
use wasapi::{AudioClient, DeviceEnumerator, Direction, Handle, SampleType, StreamMode, WaveFormat};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW};
use windows::core::w;

use super::devices::Device;
use super::drift::{DriftReader, LINK_TARGET};
use super::recorder::RecorderTap;
use super::{AudioError, ComGuard};
use crate::engine::presets::VoiceParams;
use crate::engine::{SAMPLE_RATE, VoiceProcessor};

const FRAME_BYTES: usize = size_of::<f32>();
const LINK_CAPACITY: usize = SAMPLE_RATE / 2;
/// Durdurma isteğinin fark edilme süresi; cihaz olay göndermese bile döngü bu aralıkla döner.
const WAIT_MS: u32 = 100;
/// Cihaz hata vermeden bu kadar süre ses alıp vermezse kopmuş sayılır; arayüz "canlı" demeyi sürdürmesin.
/// Bluetooth mikrofonların uyanması birkaç saniye sürebilir.
const STALL: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub microphone: Device,
    pub output: Option<Device>,
    pub monitor: Option<Device>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Starting,
    Running,
    Failed(AudioError),
}

/// Arayüzün gösterdiği anlık değerler.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meters {
    /// Son bloğun tepe genliği (0–1).
    pub input_peak: f32,
    pub output_peak: f32,
    /// Konuşanın perdesi; sessizken `None`.
    pub pitch_hz: Option<f32>,
    /// Mikrofondan çıkışa yaklaşık gecikme.
    pub latency_ms: f32,
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    params: AtomicU64,
    waiting: AtomicUsize,
    input_peak: AtomicU32,
    output_peak: AtomicU32,
    pitch: AtomicU32,
    capture_latency: AtomicU32,
    render_latency: AtomicU32,
    error: Mutex<Option<AudioError>>,
    monitor_error: Mutex<Option<AudioError>>,
}

impl Shared {
    fn stopping(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    fn ready(&self) {
        self.waiting.fetch_sub(1, Ordering::AcqRel);
    }

    fn fail(&self, error: AudioError) {
        self.error.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(error);
        self.stop.store(true, Ordering::Release);
    }
}

fn store(cell: &AtomicU32, value: f32) {
    cell.store(value.to_bits(), Ordering::Relaxed);
}

fn read(cell: &AtomicU32) -> f32 {
    f32::from_bits(cell.load(Ordering::Relaxed))
}

/// Çalışan oturum. Bırakıldığında (drop) akışlar durur; arayüz iş parçacığı beklemez.
pub struct LiveSession {
    shared: Arc<Shared>,
    route: Route,
}

impl LiveSession {
    /// Cihazları arka planda açar; sonuç [`LiveSession::status`] ile izlenir.
    pub fn start(route: Route, params: VoiceParams, tap: RecorderTap) -> Self {
        let shared = Arc::new(Shared::default());
        shared.params.store(params.to_bits(), Ordering::Release);
        shared.waiting.store(1 + usize::from(route.output.is_some()), Ordering::Release);

        let mut links = Vec::with_capacity(2);
        if let Some(device) = route.output.clone() {
            let (producer, consumer) = RingBuffer::new(LINK_CAPACITY);
            links.push(producer);
            spawn("ses-cikis", &shared, Shared::fail, move |shared| {
                render(shared, &device, DriftReader::new(consumer, LINK_TARGET), true)
            });
        }
        if let Some(device) = route.monitor.clone() {
            let (producer, consumer) = RingBuffer::new(LINK_CAPACITY);
            links.push(producer);
            // Kulaklık çıkarılırsa Discord'a giden ses kesilmez; hata ayrıca bildirilir.
            let on_error = |shared: &Shared, error| {
                *shared.monitor_error.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
            };
            spawn("ses-kulaklik", &shared, on_error, move |shared| {
                render(shared, &device, DriftReader::new(consumer, LINK_TARGET), false)
            });
        }
        let microphone = route.microphone.clone();
        spawn("ses-mikrofon", &shared, Shared::fail, move |shared| capture(shared, &microphone, links, &tap));
        LiveSession { shared, route }
    }

    pub fn status(&self) -> Status {
        if self.shared.stopping() {
            let error = self.shared.error.lock().unwrap_or_else(PoisonError::into_inner).clone();
            return Status::Failed(error.unwrap_or(AudioError::DeviceLost));
        }
        if self.shared.waiting.load(Ordering::Acquire) > 0 { Status::Starting } else { Status::Running }
    }

    pub fn route(&self) -> &Route {
        &self.route
    }

    pub fn set_params(&self, params: VoiceParams) {
        self.shared.params.store(params.to_bits(), Ordering::Release);
    }

    /// "Kendimi duy" çıkışında oluşan hata (bir kez verilir).
    pub fn take_monitor_error(&self) -> Option<AudioError> {
        self.shared.monitor_error.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    pub fn meters(&self) -> Meters {
        let pitch = read(&self.shared.pitch);
        let samples = read(&self.shared.capture_latency) + read(&self.shared.render_latency);
        Meters {
            input_peak: read(&self.shared.input_peak),
            output_peak: read(&self.shared.output_peak),
            pitch_hz: (pitch > 0.0).then_some(pitch),
            latency_ms: samples * 1000.0 / SAMPLE_RATE as f32,
        }
    }
}

impl Drop for LiveSession {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
    }
}

/// İş parçacığını başlatır; hata ve panikler sessizce kaybolmaz, `on_error`'a gider.
fn spawn(
    name: &str,
    shared: &Arc<Shared>,
    on_error: impl Fn(&Shared, AudioError) + Send + Copy + 'static,
    work: impl FnOnce(&Shared) -> Result<(), AudioError> + Send + 'static,
) {
    let worker = Arc::clone(shared);
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| work(&worker)));
        let failed = |panic: Box<dyn Any + Send>| Err(AudioError::Other(panic_text(&*panic)));
        if let Err(error) = result.unwrap_or_else(failed) {
            on_error(&worker, error);
        }
    });
    if let Err(error) = spawned {
        on_error(shared, AudioError::Other(error.to_string()));
    }
}

fn panic_text(panic: &(dyn Any + Send)) -> String {
    let text = panic.downcast_ref::<&str>().copied().or_else(|| panic.downcast_ref::<String>().map(String::as_str));
    format!("iç hata / internal error: {}", text.unwrap_or("?"))
}

/// Açılmış, olay güdümlü, 48 kHz mono float akış. Cihazın kendi biçimine Windows dönüştürür.
struct Stream {
    client: AudioClient,
    event: Handle,
    buffer_frames: usize,
    period_frames: usize,
    /// Windows ses motorunun ve sürücünün eklediği gecikme.
    device_latency: usize,
}

impl Stream {
    fn open(device: &Device, direction: Direction) -> Result<Self, AudioError> {
        let mut client = DeviceEnumerator::new()?.get_device(&device.id)?.get_iaudioclient()?;
        let format = WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE, 1, None);
        let (period, _) = client.get_device_period()?;
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: period * 2 };
        client.initialize_client(&format, direction, mode, None)?;
        let frames = |hns: i64| usize::try_from(hns * SAMPLE_RATE as i64 / 10_000_000).unwrap_or(0);
        Ok(Stream {
            event: client.set_get_eventhandle()?,
            buffer_frames: client.get_buffer_size()? as usize,
            period_frames: frames(period),
            device_latency: frames(client.get_stream_latency().unwrap_or(0)),
            client,
        })
    }
}

fn capture(
    shared: &Shared,
    device: &Device,
    mut links: Vec<Producer<f32>>,
    tap: &RecorderTap,
) -> Result<(), AudioError> {
    let _com = ComGuard::new()?;
    let _priority = AudioPriority::raise();
    let stream = Stream::open(device, Direction::Capture)?;
    let source = stream.client.get_audiocaptureclient()?;
    let mut params = VoiceParams::from_bits(shared.params.load(Ordering::Acquire));
    let mut processor = VoiceProcessor::new(params);
    let mut bytes = vec![0u8; stream.buffer_frames * FRAME_BYTES];
    let mut block = vec![0.0f32; stream.buffer_frames];
    stream.client.start_stream()?;
    let mut last_packet = Instant::now();
    let mut started = false;

    while !shared.stopping() {
        // Tek bir zaman aşımı hata değildir; cihaz koptuysa aşağıdaki çağrı, takıldıysa STALL bildirir.
        let _ = stream.event.wait_for_event(WAIT_MS);
        if last_packet.elapsed() > STALL && source.get_next_packet_size()?.unwrap_or(0) == 0 {
            return Err(AudioError::DeviceLost);
        }
        while source.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (frames, info) = source.read_from_device(&mut bytes)?;
            last_packet = Instant::now();
            if !started {
                started = true;
                shared.ready();
            }
            if info.flags.silent {
                bytes[..frames as usize * FRAME_BYTES].fill(0); // Windows: bu durumda veri anlamsızdır
            }
            let block = &mut block[..frames as usize];
            for (sample, raw) in block.iter_mut().zip(bytes.as_chunks::<FRAME_BYTES>().0) {
                *sample = f32::from_le_bytes(*raw);
            }
            store(&shared.input_peak, peak(block));

            let wanted = VoiceParams::from_bits(shared.params.load(Ordering::Acquire));
            if wanted != params {
                params = wanted;
                processor.set_params(params);
            }
            processor.process(block);

            if shared.stopping() {
                break;
            }
            for link in &mut links {
                let _ = link.push_partial_slice(block); // karşı uç durmuşsa taşan ses atılır
            }
            tap.push(block);
            store(&shared.pitch, processor.pitch_hz().unwrap_or(0.0));
            let latency = stream.period_frames + stream.device_latency;
            store(&shared.capture_latency, latency as f32 + processor.latency_samples());
        }
    }
    Ok(stream.client.stop_stream()?)
}

fn render(shared: &Shared, device: &Device, mut reader: DriftReader, is_main: bool) -> Result<(), AudioError> {
    let _com = ComGuard::new()?;
    let _priority = AudioPriority::raise();
    let stream = Stream::open(device, Direction::Render)?;
    let sink = stream.client.get_audiorenderclient()?;
    // Bir periyot çalınırken yenisi hazır olmalı; yarım periyot pay zamanlama oynamasını karşılar.
    let queued = (stream.period_frames * 3 / 2).clamp(1, stream.buffer_frames);
    let mut block = vec![0.0f32; stream.buffer_frames];
    let mut bytes = vec![0u8; stream.buffer_frames * FRAME_BYTES];
    sink.write_to_device(&bytes[..queued * FRAME_BYTES], None)?;
    stream.client.start_stream()?;
    if is_main {
        shared.ready();
    }

    let mut last_write = Instant::now();
    while !shared.stopping() {
        let _ = stream.event.wait_for_event(WAIT_MS);
        let padding = stream.client.get_current_padding()? as usize;
        let count = queued.saturating_sub(padding);
        if count == 0 {
            if last_write.elapsed() > STALL {
                return Err(AudioError::DeviceLost);
            }
            continue;
        }
        last_write = Instant::now();
        let block = &mut block[..count];
        reader.fill(block);
        let bytes = &mut bytes[..count * FRAME_BYTES];
        for (raw, sample) in bytes.as_chunks_mut::<FRAME_BYTES>().0.iter_mut().zip(block.iter()) {
            *raw = sample.to_le_bytes();
        }
        sink.write_to_device(bytes, None)?;
        if is_main {
            store(&shared.output_peak, peak(block)); // gerçekten cihaza yazılan ses
            store(&shared.render_latency, (reader.level() + queued + stream.device_latency) as f32);
        }
    }
    Ok(stream.client.stop_stream()?)
}

fn peak(block: &[f32]) -> f32 {
    block.iter().fold(0.0, |m, v| m.max(v.abs()))
}

/// Windows'un ses iş parçacıklarına verdiği zamanlama önceliği (MMCSS).
struct AudioPriority(Option<HANDLE>);

impl AudioPriority {
    fn raise() -> Self {
        let mut task = 0;
        // SAFETY: görev adı sabit ve sonu sıfırlı; `task` çağrı boyunca geçerli.
        // Başarısız olursa ses normal öncelikle çalışır.
        AudioPriority(unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task) }.ok())
    }
}

impl Drop for AudioPriority {
    fn drop(&mut self) {
        if let Some(handle) = self.0 {
            // SAFETY: tanıtıcı bu iş parçacığında alındı ve yalnızca burada bir kez geri verilir.
            let _ = unsafe { AvRevertMmThreadCharacteristics(handle) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_microphone_fails_instead_of_hanging() {
        let ghost = Device { id: "{0.0.1.00000000}.{00000000-0000-0000-0000-000000000000}".into(), name: "yok".into() };
        let route = Route { microphone: ghost.clone(), output: None, monitor: Some(ghost) };
        let session = LiveSession::start(route, VoiceParams::IDENTITY, RecorderTap::default());
        let deadline = Instant::now() + Duration::from_secs(10);
        while session.status() == Status::Starting && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(matches!(session.status(), Status::Failed(_)), "{:?}", session.status());
    }

    #[test]
    fn a_panicking_worker_stops_the_session() {
        let shared = Arc::new(Shared::default());
        spawn("deneme", &shared, Shared::fail, |_| panic!("test paniği"));
        let deadline = Instant::now() + Duration::from_secs(5);
        while !shared.stopping() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        let error = shared.error.lock().unwrap().clone();
        assert!(matches!(error, Some(AudioError::Other(text)) if text.contains("test paniği")));
    }
}
