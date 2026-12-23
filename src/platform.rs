//! Küçük Windows işleri: tek örnek, Belgeler klasörü, klasör açma.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_LIBRARY_SEARCH_USER_DIRS, SetDefaultDllDirectories,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{FOLDERID_Documents, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, MB_ICONERROR, MB_OK, MessageBoxW, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
};
use windows::core::{HSTRING, PCWSTR, w};

/// Exe'nin yanına (ör. İndirilenler klasörüne) bırakılmış sahte bir DLL yüklenmesin: sonradan yüklenen
/// kitaplıklar yalnızca System32'den alınır. Açılışta yüklenenleri `build.rs`'deki bağlayıcı ayarı korur.
pub fn harden_dll_search() {
    // SAFETY: yalnızca bu sürecin arama sırasını değiştirir. Başarısızlık programı engellememeli.
    let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS) };
}

/// Pencere açılamadığında ya da kapanırken gösterilen hata kutusu.
pub fn error_box(text: &str) {
    // SAFETY: dizgiler çağrı boyunca yaşar ve sonları sıfırlıdır.
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), w!("Ses Değiştirici / Voice Changer"), MB_OK | MB_ICONERROR);
    }
}

/// Program açık kaldığı sürece tutulur; ikinci kopya mikrofonu ve kabloyu paylaşıp sesi bozmasın.
pub struct SingleInstance(#[expect(dead_code, reason = "tanıtıcı süreç kapanana dek açık kalmalı")] HANDLE);

impl SingleInstance {
    /// Başka bir kopya çalışıyorsa `None`.
    pub fn acquire() -> Option<Self> {
        // SAFETY: ad sabit ve sonu sıfırlı; güvenlik özniteliği verilmiyor.
        let handle = unsafe { CreateMutexW(None, false, w!("Local\\SesDegistirici.TekOrnek")) };
        // SAFETY: yalnızca bu iş parçacığının son hata kodunu okur.
        let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        match handle {
            Ok(_) if already_running => None,
            Ok(handle) => Some(SingleInstance(handle)),
            // Kilit oluşturulamıyorsa programı açmamak daha kötü olur.
            Err(_) => Some(SingleInstance(HANDLE::default())),
        }
    }
}

/// Açık olan kopyanın penceresini öne getirir.
pub fn focus_window(titles: &[&str]) {
    for title in titles {
        // SAFETY: başlık çağrı boyunca yaşayan, sonu sıfırlı bir dizgidir; pencere tanıtıcısı Windows'tan gelir.
        unsafe {
            // Sınıf adı da aranır: kayıt klasörünü gösteren Dosya Gezgini penceresi aynı başlığı taşıyabilir.
            if let Ok(window) = FindWindowW(w!("Window Class"), &HSTRING::from(*title)) {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
                return;
            }
        }
    }
}

/// `Belgeler\Ses Değiştirici` (OneDrive'a taşınmış Belgeler klasörü dahil).
pub fn recordings_dir() -> PathBuf {
    // SAFETY: başarılıysa dönen dizgi geçerlidir; kopyalandıktan sonra bir kez serbest bırakılır.
    let documents = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok().and_then(|text| {
            let path = text.to_string().ok();
            CoTaskMemFree(Some(text.0.cast_const().cast()));
            path
        })
    };
    let home = || std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    PathBuf::from(documents.unwrap_or_else(home)).join("Ses Değiştirici")
}

pub fn open_folder(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    // SAFETY: tüm dizgiler çağrı boyunca yaşar. "explore" yalnızca klasör açar, program çalıştırmaz.
    let result = unsafe {
        ShellExecuteW(None, w!("explore"), &HSTRING::from(folder), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
    };
    // Belge: 32'den büyük değer başarı demektir.
    if result.0 as usize > 32 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_copy_is_refused() {
        let first = SingleInstance::acquire();
        assert!(first.is_some());
        assert!(SingleInstance::acquire().is_none());
    }

    #[test]
    fn recordings_go_under_an_absolute_folder() {
        assert!(recordings_dir().is_absolute());
    }
}
