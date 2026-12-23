//! Değiştirilmiş sesi WAV'a kaydeder.
//!
//! Ses iş parçacığı örnekleri yalnızca [`RecorderTap`] ile bir halka tampona bırakır; dosyaya yazma ayrı
//! iş parçacığındadır.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::engine::SAMPLE_RATE;

const BUFFER_SECONDS: usize = 10;
const WRITE_INTERVAL: Duration = Duration::from_millis(50);
/// Başlık bu aralıkla güncellenir: elektrik kesilse bile dosya son saniyeye dek açılır.
const FLUSH_INTERVAL: Duration = Duration::from_secs(1);
/// WAV 4 GB'ı aşamaz; 12 saat (≈ 4,1 GB) sınırın hemen altındadır.
const MAX_SAMPLES: u64 = 12 * 3600 * SAMPLE_RATE as u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
    /// Klasör oluşturulamadı ya da dosya açılamadı.
    CannotCreate(PathBuf),
    /// Kayıt sırasında yazılamadı (disk dolu, erişim engellendi).
    WriteFailed,
}

/// Biten kayıt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    pub path: PathBuf,
    /// Disk yetişemediği için kayda giremeyen örnek sayısı.
    pub dropped: u64,
}

type Slot = Arc<Mutex<Option<Producer<f32>>>>;

/// Ses iş parçacığının kayda örnek bıraktığı uç. Oturum yeniden başlasa da kayıt sürer.
#[derive(Clone, Default)]
pub struct RecorderTap {
    slot: Slot,
    dropped: Arc<AtomicU64>,
}

impl RecorderTap {
    /// Beklemez: kilit yalnızca kayıt başlarken/biterken bir an doludur, o blok atlanır.
    pub fn push(&self, block: &[f32]) {
        if let Ok(mut slot) = self.slot.try_lock()
            && let Some(producer) = slot.as_mut()
        {
            let (_, rest) = producer.push_partial_slice(block);
            self.dropped.fetch_add(rest.len() as u64, Ordering::Relaxed);
        }
    }

    fn install(&self, producer: Option<Producer<f32>>) {
        // Eski uç kilit dışında bırakılır; bellek iadesi ses iş parçacığını bekletmesin.
        let old = std::mem::replace(&mut *self.slot.lock().unwrap_or_else(PoisonError::into_inner), producer);
        drop(old);
    }
}

struct Active {
    path: PathBuf,
    samples: Arc<AtomicU64>,
    finished: Arc<AtomicBool>,
    writer: JoinHandle<Result<(), hound::Error>>,
}

pub struct Recorder {
    folder: PathBuf,
    tap: RecorderTap,
    active: Option<Active>,
}

impl Recorder {
    pub fn new(folder: PathBuf) -> Self {
        Recorder { folder, tap: RecorderTap::default(), active: None }
    }

    pub fn tap(&self) -> RecorderTap {
        self.tap.clone()
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn is_recording(&self) -> bool {
        self.active.is_some()
    }

    /// Yazıcı kendi kendine durdu (disk hatası ya da süre sınırı); `stop` sonucu verir.
    pub fn ended_by_itself(&self) -> bool {
        self.active.as_ref().is_some_and(|a| a.finished.load(Ordering::Acquire))
    }

    /// Yazıcının kendiliğinden durmasını (disk doldu, süre bitti) taklit eder.
    #[cfg(test)]
    pub fn end_for_test(&self) {
        self.tap.install(None);
    }

    pub fn elapsed(&self) -> Duration {
        let samples = self.active.as_ref().map_or(0, |a| a.samples.load(Ordering::Relaxed));
        Duration::from_secs(samples / SAMPLE_RATE as u64)
    }

    pub fn start(&mut self) -> Result<(), RecordError> {
        if self.active.is_some() {
            return Ok(());
        }
        let failed = |_| RecordError::CannotCreate(self.folder.clone());
        fs::create_dir_all(&self.folder).map_err(failed)?;
        let (path, file) = create_unique(&self.folder, &local_timestamp()).map_err(failed)?;
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let wav = hound::WavWriter::new(BufWriter::new(file), spec)
            .map_err(|_| RecordError::CannotCreate(self.folder.clone()))?;

        let (producer, consumer) = RingBuffer::new(SAMPLE_RATE * BUFFER_SECONDS);
        let samples = Arc::new(AtomicU64::new(0));
        let finished = Arc::new(AtomicBool::new(false));
        let (samples_w, finished_w) = (Arc::clone(&samples), Arc::clone(&finished));
        let writer = std::thread::Builder::new()
            .name("kayit".into())
            .spawn(move || {
                let result = write_loop(consumer, wav, &samples_w);
                finished_w.store(true, Ordering::Release);
                result
            })
            .map_err(failed)?;
        self.tap.dropped.store(0, Ordering::Relaxed);
        self.tap.install(Some(producer));
        self.active = Some(Active { path, samples, finished, writer });
        Ok(())
    }

    /// Kaydı bitirir ve dosyayı kapatır. Kayıt yoksa ya da hiç ses gelmediyse (dosya silinir) `None`.
    pub fn stop(&mut self) -> Option<Result<Recording, RecordError>> {
        let active = self.active.take()?;
        self.tap.install(None); // üretici gidince yazıcı kalanları yazıp çıkar
        match active.writer.join() {
            Ok(Ok(())) if active.samples.load(Ordering::Relaxed) == 0 => {
                let _ = fs::remove_file(&active.path); // yalnızca başlık içeren kendi dosyamız
                None
            }
            Ok(Ok(())) => Some(Ok(Recording { path: active.path, dropped: self.tap.dropped.load(Ordering::Relaxed) })),
            Ok(Err(_)) | Err(_) => Some(Err(RecordError::WriteFailed)),
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        // Pencere kapanırken kayıt sürüyorsa dosya düzgün kapansın.
        let _ = self.stop();
    }
}

fn write_loop(
    mut source: Consumer<f32>,
    mut wav: hound::WavWriter<BufWriter<File>>,
    samples: &AtomicU64,
) -> Result<(), hound::Error> {
    let mut last_flush = Instant::now();
    loop {
        // Önce bayrak, sonra veri: son anda yazılan örnekler kaybolmasın.
        let last_round = source.is_abandoned();
        let room = MAX_SAMPLES - samples.load(Ordering::Relaxed);
        let count = source.slots().min(room as usize);
        if let Ok(chunk) = source.read_chunk(count) {
            for value in chunk {
                wav.write_sample((value.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)?;
            }
            samples.fetch_add(count as u64, Ordering::Relaxed);
        }
        if last_round || count as u64 == room {
            return wav.finalize();
        }
        if last_flush.elapsed() >= FLUSH_INTERVAL {
            wav.flush()?;
            last_flush = Instant::now();
        }
        std::thread::sleep(WRITE_INTERVAL);
    }
}

/// Var olan dosyayı asla ezmez; ad doluysa `_2`, `_3`… dener.
fn create_unique(folder: &Path, stem: &str) -> io::Result<(PathBuf, File)> {
    for counter in 1..1000 {
        let suffix = if counter == 1 { String::new() } else { format!("_{counter}") };
        let path = folder.join(format!("{stem}{suffix}.wav"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn local_timestamp() -> String {
    // SAFETY: işlevin önkoşulu yok; bir SYSTEMTIME değeri döndürür.
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_everything_pushed() {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().join("yeni klasör ğüş"));
        let tap = recorder.tap();
        tap.push(&[0.9; 100]); // kayıt başlamadan gelen ses dosyaya girmez
        recorder.start().unwrap();
        for _ in 0..100 {
            tap.push(&[0.5; 480]);
        }
        let done = recorder.stop().unwrap().unwrap();
        assert_eq!(done.dropped, 0);
        let mut wav = hound::WavReader::open(done.path).unwrap();
        assert_eq!(wav.spec().sample_rate, 48_000);
        let samples: Vec<i16> = wav.samples().map(Result::unwrap).collect();
        assert_eq!(samples, vec![16384; 48_000]);
        assert!(recorder.stop().is_none());
    }

    #[test]
    fn overflow_is_counted_not_hidden() {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().into());
        recorder.start().unwrap();
        recorder.tap().push(&vec![0.0; SAMPLE_RATE * (BUFFER_SECONDS + 1)]);
        assert!(recorder.stop().unwrap().unwrap().dropped > 0);
    }

    #[test]
    fn two_recordings_in_the_same_second_get_different_files() {
        let dir = tempfile::tempdir().unwrap();
        let (a, _file) = create_unique(dir.path(), "x").unwrap();
        let (b, _file) = create_unique(dir.path(), "x").unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn unwritable_folder_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let blocker = dir.path().join("dosya");
        fs::write(&blocker, "").unwrap();
        let mut recorder = Recorder::new(blocker.clone());
        assert_eq!(recorder.start(), Err(RecordError::CannotCreate(blocker)));
        assert!(!recorder.is_recording());
    }

    #[test]
    fn a_recording_without_sound_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().into());
        recorder.start().unwrap();
        assert!(recorder.stop().is_none());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn dropping_the_recorder_finalizes_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().into());
        recorder.start().unwrap();
        recorder.tap().push(&[0.1; 4800]);
        drop(recorder);
        let path = fs::read_dir(dir.path()).unwrap().next().unwrap().unwrap().path();
        assert_eq!(hound::WavReader::open(path).unwrap().duration(), 4800);
    }
}
