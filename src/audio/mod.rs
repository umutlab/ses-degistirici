//! Ses cihazları, canlı oturum ve kayıt (Windows WASAPI).

pub mod devices;
mod drift;
pub mod recorder;
pub mod session;

use std::fmt;

/// Kullanıcıya gösterilecek ses hatası türleri; metinleri `ui::i18n` verir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
    /// Windows gizlilik ayarı mikrofonu engelliyor.
    AccessDenied,
    /// Cihaz başka bir programda özel kipte açık.
    DeviceBusy,
    /// Cihaz çıkarıldı, devre dışı bırakıldı ya da ses hizmeti yeniden başladı.
    DeviceLost,
    ServiceStopped,
    Other(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for AudioError {}

impl From<wasapi::WasapiError> for AudioError {
    fn from(error: wasapi::WasapiError) -> Self {
        let wasapi::WasapiError::Windows(inner) = &error else {
            return AudioError::Other(error.to_string());
        };
        match inner.code().0 as u32 {
            0x8007_0005 => AudioError::AccessDenied,             // E_ACCESSDENIED
            0x8889_000A | 0x8889_0017 => AudioError::DeviceBusy, // DEVICE_IN_USE, EXCLUSIVE…ONLY
            0x8889_0004 | 0x8889_0026 | 0x8007_0490 => AudioError::DeviceLost, // INVALIDATED, RESOURCES_…, NOT_FOUND
            0x8889_0010 => AudioError::ServiceStopped,           // SERVICE_NOT_RUNNING
            _ => AudioError::Other(error.to_string()),
        }
    }
}

/// İş parçacığında COM'u açık tutar. COM nesnelerinden önce oluşturulmalı ki en son bırakılsın.
struct ComGuard;

impl ComGuard {
    fn new() -> Result<Self, AudioError> {
        wasapi::initialize_mta().ok().map_err(|e| AudioError::Other(e.to_string()))?;
        Ok(ComGuard)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        // SAFETY: `new` içindeki başarılı çağrıyı dengeler; koruyucu, işlevlerin ilk yerel değişkeni
        // olduğundan bu iş parçacığının tüm COM nesneleri ondan önce bırakılmıştır.
        unsafe { wasapi::deinitialize() }
    }
}
