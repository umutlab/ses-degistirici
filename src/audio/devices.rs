//! Ses cihazlarını listeleme, takılıp çıkarılmalarını izleme ve sanal kablo (VB-Cable) bulma.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use wasapi::{DeviceEnumerator, DeviceEventCallbacks, Direction};

use super::{AudioError, ComGuard};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

impl Device {
    /// VB-Audio sanal kablo uçları ("CABLE Input", "CABLE Output", "CABLE In 16ch"…).
    ///
    /// Kablonun çıkış ucu mikrofon olarak seçilirse program kendi yazdığı kablodan okur;
    /// bu yüzden kablo uçları asla mikrofon ya da kulaklık olarak sunulmaz.
    pub fn is_virtual_cable(&self) -> bool {
        self.name.contains("VB-Audio") || self.name.starts_with("CABLE ")
    }
}

/// O an bağlı ve etkin cihazlar. Windows'un varsayılan cihazı listelerin başındadır.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceList {
    /// Gerçek mikrofonlar (sanal kablo uçları hariç).
    pub microphones: Vec<Device>,
    /// Sanal kablo dahil tüm çıkışlar.
    pub outputs: Vec<Device>,
}

impl DeviceList {
    pub fn scan() -> Result<Self, AudioError> {
        let enumerator = DeviceEnumerator::new()?;
        let mut microphones = list(&enumerator, Direction::Capture)?;
        microphones.retain(|d| !d.is_virtual_cable());
        Ok(DeviceList { microphones, outputs: list(&enumerator, Direction::Render)? })
    }

    pub fn cable(&self) -> Option<&Device> {
        self.outputs.iter().find(|d| d.name.contains("CABLE Input"))
    }

    /// Kulaklık/hoparlör olarak kullanılabilecek gerçek çıkışlar.
    pub fn speakers(&self) -> impl Iterator<Item = &Device> {
        self.outputs.iter().filter(|d| !d.is_virtual_cable())
    }
}

fn list(enumerator: &DeviceEnumerator, direction: Direction) -> Result<Vec<Device>, AudioError> {
    // Varsayılan cihaz olmaması hata değildir (ör. hiç mikrofon takılı değil).
    let default = enumerator.get_default_device(direction).and_then(|d| d.get_id()).ok();
    let collection = enumerator.get_device_collection(direction)?;
    // Tarama sırasında çıkarılan bir cihaz bütün listeyi düşürmesin.
    let mut devices: Vec<Device> = collection
        .into_iter()
        .flatten()
        .filter_map(|d| Some(Device { id: d.get_id().ok()?, name: d.get_friendlyname().ok()? }))
        .collect();
    devices.sort_by_key(|d| Some(&d.id) != default.as_ref()); // kararlı sıralama: varsayılan başa
    Ok(devices)
}

/// Kayıtlı cihazı önce kimliğiyle, bulunamazsa adıyla arar (USB girişi değişince kimlik değişir).
pub fn find_saved<'a>(
    devices: impl Iterator<Item = &'a Device> + Clone,
    id: Option<&str>,
    name: Option<&str>,
) -> Option<&'a Device> {
    let by_id = id.and_then(|id| devices.clone().find(|d| d.id == id));
    by_id.or_else(|| name.and_then(|name| devices.clone().find(|d| d.name == name)))
}

/// Cihaz listesini arka planda güncel tutar.
pub struct DeviceWatcher {
    latest: Arc<Mutex<Option<Result<DeviceList, AudioError>>>>,
}

impl DeviceWatcher {
    /// `on_change` yeni liste hazır olduğunda arka plan iş parçacığından çağrılır.
    pub fn spawn(on_change: impl Fn() + Send + 'static) -> Self {
        let latest = Arc::new(Mutex::new(None));
        let shared = Arc::clone(&latest);
        let publish = move |result| {
            *shared.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
            on_change();
        };
        let spawned = std::thread::Builder::new().name("cihaz-izleyici".into()).spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(|| watch(&publish)));
            if let Err(error) = result.unwrap_or_else(|_| Err(AudioError::Other("cihaz izleyici durdu".into()))) {
                publish(Err(error));
            }
        });
        if let Err(error) = spawned {
            let failed = Err(AudioError::Other(error.to_string()));
            *latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(failed);
        }
        DeviceWatcher { latest }
    }

    /// Son çağrıdan beri yeni bir liste geldiyse onu verir.
    pub fn take_update(&self) -> Option<Result<DeviceList, AudioError>> {
        self.latest.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

fn watch(publish: &impl Fn(Result<DeviceList, AudioError>)) -> Result<(), AudioError> {
    let _com = ComGuard::new()?;
    let (sender, changes) = mpsc::channel::<()>();
    let mut callbacks = DeviceEventCallbacks::new();
    let notify = || {
        let sender = sender.clone();
        move || {
            let _ = sender.send(());
        }
    };
    let (added, removed, state, default) = (notify(), notify(), notify(), notify());
    callbacks.set_device_added_callback(move |_| added());
    callbacks.set_device_removed_callback(move |_| removed());
    callbacks.set_device_state_callback(move |_, _| state());
    callbacks.set_default_device_callback(move |_, _, _| default());
    let enumerator = DeviceEnumerator::new()?;
    // Abonelik bu değişken yaşadığı sürece geçerlidir. Abone olunamazsa liste düzenli aralıkla taranır.
    let registration = enumerator.register_notification_callback(callbacks);
    let interval = if registration.is_ok() { Duration::from_secs(3600) } else { Duration::from_secs(3) };

    let mut previous = None;
    loop {
        let current = DeviceList::scan();
        if previous.as_ref() != Some(&current) {
            previous = Some(current.clone());
            publish(current);
        }
        if changes.recv_timeout(interval) == Err(RecvTimeoutError::Disconnected) {
            return Ok(());
        }
        settle(&changes);
    }
}

/// Bir cihaz takılınca art arda çok sayıda bildirim gelir; durulmasını bekler.
fn settle(changes: &Receiver<()>) {
    while changes.recv_timeout(Duration::from_millis(150)).is_ok() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, name: &str) -> Device {
        Device { id: id.into(), name: name.into() }
    }

    #[test]
    fn cable_is_found_but_not_offered_as_speaker() {
        let list = DeviceList {
            microphones: vec![],
            outputs: vec![device("1", "Hoparlör"), device("2", "CABLE Input (VB-Audio Virtual Cable)")],
        };
        assert_eq!(list.cable().unwrap().id, "2");
        assert_eq!(list.speakers().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["1"]);
    }

    #[test]
    fn saved_device_matches_by_id_then_name() {
        let devices = [device("a", "Mikrofon"), device("b", "Mikrofon"), device("c", "Kulaklık")];
        let find = |id, name| find_saved(devices.iter(), id, name).map(|d| d.id.as_str());
        assert_eq!(find(Some("b"), Some("Mikrofon")), Some("b"));
        assert_eq!(find(Some("eski"), Some("Kulaklık")), Some("c"));
        assert_eq!(find(None, Some("Mikrofon")), Some("a"));
        assert_eq!(find(Some("yok"), None), None);
    }
}
