# Değişiklikler

## 0.2.0

Program Python'dan Rust'a taşındı ve ses motoru baştan yazıldı. Ayarlarınız korunur.

**Yeni**

- Kurulum gerektirmeyen tek bir exe. Python ve Qt paketleri artık yok; indirme yaklaşık 66 MB'tan birkaç MB'a indi.
- Yeni ses motoru: ses, konuşanın kendi titreşim periyoduna göre işlenir. Gecikme düştü ve ses daha pürüzsüz.
- Konuşurken kendi sesinizin ve giden sesin perdesi ekranda görünür.
- Cihaz takıp çıkarınca programı yeniden başlatmak gerekmez. Mikrofon koparsa program onu bekler ve bağlanınca
  devam eder; siz istemeden başka bir mikrofona geçmez.

**Düzeltilen hatalar**

- İnce ve Kız Sesi modlarında ses yaklaşık 4 dB kısılıyordu; artık bütün modlarda kendi sesinizle aynı yükseklikte.
- "Kendimi duy" açıkken cihazların saat farkı zamanla çıtırtı ya da artan gecikme yapabiliyordu.
- Kayıtlı bir seçim yokken Windows'un varsayılan mikrofonu yerine listedeki ilk cihaz seçiliyordu.
- Çıkış olarak "Sanal kablo yok" seçimi hatırlanmıyordu.
- Yoğunluk kaydırıcısı her adımda diske yazıyordu.
- Disk yetişemediğinde kayıttan düşen ses bildirilmiyordu. Artık bildiriliyor.
- Program beklenmedik biçimde kapanırsa kayıt dosyası bozuk kalabiliyordu; başlık artık saniyede bir güncelleniyor.
- Hata iletileri İngilizce arayüzde de Türkçe çıkıyordu.
- Windows mikrofon izni kapalıysa anlaşılmaz bir hata çıkıyordu; artık hangi ayarın açılacağı söyleniyor.
- Program iki kez açılabiliyor, iki kopya aynı anda kabloya ses gönderebiliyordu.
- Kulaklık çıkarılınca Discord'a giden ses de kesiliyordu.

- Ayar dosyası okunamadığında sessizce varsayılanlarla eziliyordu; artık yedeği saklanıyor ve bildiriliyor.
- Ses cihazı hata vermeden susarsa program bunu birkaç saniyede fark edip yeniden bağlanıyor.

**Güvenlik**

- Exe'nin yanına bırakılmış sahte bir DLL artık yüklenmiyor; Windows kitaplıkları yalnızca System32'den alınıyor.
- İndirilen dosyanın bu depodan derlendiği doğrulanabiliyor: `gh attestation verify <zip> --repo umutlab/ses-degistirici`.
- Yayın ve test adımlarındaki eylemler sabit sürüme (commit) bağlandı; üçüncü taraf yayın eylemi kaldırıldı.
- Bağımlılıklar `Cargo.lock` ile sabit ve her değişiklikte bilinen açıklara karşı taranıyor.
