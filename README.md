# Ses Değiştirici

**Windows için basit ve ücretsiz bir ses değiştirme programı.** Mikrofonunuza konuşun; sesiniz anında
kalınlaşır, incelir ya da kız sesine dönüşür. Discord'da, oyunlarda ve kayıtta kullanabilirsiniz.

[English](README.en.md)

<p align="center">
  <img src="docs/screenshots/ana_ekran.png" alt="Ana ekran — Erkek modu seçili" width="300">
  &nbsp;&nbsp;
  <img src="docs/screenshots/canli_kiz_sesi.png" alt="Canlı açık, Kız Sesi modu" width="300">
</p>

## Ne yapar?

| Mod | Sesiniz |
|---|---|
| **Erkek** | Tam kalın, derin erkek sesi |
| **Kalın** | Biraz daha kalın |
| **İnce** | Biraz daha ince |
| **Kız Sesi** | Kız sesi — "sincap sesi" gibi değil, doğal |
| **Kapalı** | Kendi sesiniz |

- **Yoğunluk** kaydırıcısıyla etkinin ne kadar güçlü olacağını seçersiniz.
- **Canlıyı aç** düğmesine basınca değişmiş sesiniz Discord'a ve oyunlara gider.
- **Kaydet** ile değişmiş sesinizi WAV dosyası olarak kaydedersiniz (`Belgeler\Ses Değiştirici`).
- **Kendimi duy** ile değişmiş sesinizi kulaklıktan dinlersiniz.
- Konuşurken kendi sesinizin ve giden sesin perdesini ekranda görürsünüz.
- Kısayollar: `1`–`5` mod seçer, `Boşluk` canlıyı açıp kapatır.
- Türkçe ve İngilizce arayüz. İnternete bağlanmaz, veri toplamaz.

## Kurulum

1. **VB-Cable'ı kurun** (ücretsiz sanal ses kablosu): <https://vb-audio.com/Cable/> — kurduktan sonra
   bilgisayarı yeniden başlatın. *Sadece kayıt yapacaksanız gerekmez.*
2. [Releases](../../releases) sayfasından `SesDegistirici-...-windows.zip` dosyasını indirin, bir klasöre
   çıkarın ve `SesDegistirici.exe`'yi çalıştırın. Program tek dosyadır, kurulum istemez.
3. **Discord** → Ayarlar → Ses ve Görüntü → **Giriş Cihazı: `CABLE Output`**. Programda Çıkış'ın
   `CABLE Input` olduğundan emin olun ve canlıyı açın.

İlk açılışta program bu adımları kısa bir rehberle gösterir:

<p align="center">
  <img src="docs/screenshots/kurulum_rehberi.png" alt="Kurulum rehberi" width="420">
</p>

### "Windows bilgisayarınızı korudu" uyarısı

Program dijital olarak imzalanmadığı için Windows SmartScreen uyarı verebilir.
**Daha fazla bilgi → Yine de çalıştır** ile açabilirsiniz. Kaynak kodun tamamı bu depodadır.

## Sık sorulan sorular

**Gecikme ne kadar?** Mikrofondan çıkışa yaklaşık 40–60 ms; kalın seslerde biraz daha fazladır. Canlıyken
ekranda yazar.

**Discord sesimi duymuyor.** Discord'da giriş cihazı `CABLE Output`, programda çıkış `CABLE Input`
olmalı ve canlı açık olmalı. Discord'un "Gürültü azaltma" özelliği sesi bozarsa kapatın.

**"Windows mikrofona izin vermiyor" hatası.** Windows Ayarları → Gizlilik ve güvenlik → Mikrofon →
*Masaüstü uygulamalarının mikrofonunuza erişmesine izin verin* seçeneğini açın.

**Ses yeterince değişmiyor / fazla değişiyor.** Yoğunluk kaydırıcısıyla ayarlayın.

**Mikrofonum çekildi.** Geri takın; program kaldığı yerden devam eder.

## Nasıl çalışır?

Program sesinizin titreşim periyodunu bulur, her periyodu küçük bir parça olarak alır ve parçaları yeni
perdenin aralığıyla yeniden dizer (PSOLA). Parçalar ayrıca hızlı ya da yavaş okunarak sesin **rengi** (formant)
perdeden bağımsız ayarlanır; kız sesi bu yüzden "sincap sesi"ne dönüşmez. Motorun gecikmesi konuşanın
perdesine bağlıdır: 200 Hz'de yaklaşık 12 ms, 100 Hz'de yaklaşık 25 ms.

Rust ile yazılmıştır; ses giriş çıkışı doğrudan Windows WASAPI, arayüz egui'dir.

## Geliştirme

[Rust](https://rustup.rs) ve Visual Studio C++ derleme araçları gerekir.

```powershell
cargo run --release
```

```powershell
cargo test
```

- Ses motoru: [`src/engine`](src/engine)
- Bir WAV dosyasını tüm modlarda dinlemek: `cargo run --release --example render -- girdi.wav cikti`
- Gerçek cihazlarla kısa deneme: `cargo run --release --example smoke`
- Ekran görüntülerini yenilemek: `cargo run -p screenshots`
- Sürüm yayınlamak: `Cargo.toml` sürümünü ve [CHANGELOG.md](CHANGELOG.md)'yi güncelleyin, sonra aynı numarayla
  `vX.Y.Z` etiketi gönderin. GitHub Actions exe'yi Releases'e ekler.

Katkı rehberi: [CONTRIBUTING.md](CONTRIBUTING.md)

## Lisans

[MIT](LICENSE). VB-Cable, VB-Audio Software'in ürünüdür ve bu projeye dahil değildir.
