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
- **CANLI** düğmesine basınca değişmiş sesiniz Discord'a ve oyunlara gider.
- **KAYDET** ile değişmiş sesinizi WAV dosyası olarak kaydedersiniz (`Belgeler\Ses Değiştirici`).
- **Kendimi duy** ile değişmiş sesinizi kulaklıktan dinlersiniz.
- Kısayollar: `1`–`5` mod seçer, `Boşluk` canlıyı açıp kapatır.
- Türkçe ve İngilizce arayüz. İnternete bağlanmaz, veri toplamaz.

## Kurulum

1. **VB-Cable'ı kurun** (ücretsiz sanal ses kablosu): <https://vb-audio.com/Cable/> — kurduktan sonra
   bilgisayarı yeniden başlatın. *Sadece kayıt yapacaksanız gerekmez.*
2. [Releases](../../releases) sayfasından `SesDegistirici-...-windows.zip` dosyasını indirin, bir klasöre
   çıkarın ve `SesDegistirici.exe`'yi çalıştırın.
3. **Discord** → Ayarlar → Ses ve Görüntü → **Giriş Cihazı: `CABLE Output`**. Programda Çıkış'ın
   `CABLE Input` olduğundan emin olun ve **CANLI**'yı açın.

İlk açılışta program bu adımları kısa bir rehberle gösterir:

<p align="center">
  <img src="docs/screenshots/kurulum_rehberi.png" alt="Kurulum rehberi" width="420">
</p>

### "Windows bilgisayarınızı korudu" uyarısı

Program dijital olarak imzalanmadığı için Windows SmartScreen uyarı verebilir.
**Daha fazla bilgi → Yine de çalıştır** ile açabilirsiniz. Kaynak kodun tamamı bu depodadır.

## Sık sorulan sorular

**Gecikme ne kadar?** Yaklaşık 50–75 ms. Sohbette fark edilmez.

**Discord sesimi duymuyor.** Discord'da giriş cihazı `CABLE Output`, programda çıkış `CABLE Input`
olmalı ve CANLI açık olmalı. Discord'un "Gürültü azaltma" özelliği sesi bozarsa kapatın.

**"Cihaz 48 kHz desteklemiyor" hatası.** Windows Ses ayarları → cihaz → Özellikler → Gelişmiş →
*48000 Hz* seçin.

**Ses yeterince değişmiyor / fazla değişiyor.** Yoğunluk kaydırıcısıyla ayarlayın.

## Nasıl çalışır?

Ses küçük parçalara bölünür; her parçada sesin **perdesi** ve **rengi** (formant) ayrı ayrı kaydırılır
(faz vokoderi + kepstral zarf), sonra parçalar yeniden birleştirilir. Perde ile renk ayrı ayarlandığı
için kız sesi yapay "sincap sesi"ne dönüşmez. Ses işleme yalnızca ~21 ms sürer.

Python, PySide6 (Qt), numpy ve sounddevice ile yazılmıştır.

## Geliştirme

```powershell
uv venv --python 3.12 .venv
uv pip install --python .venv -e ".[dev]"
.venv\Scripts\python -m pytest
.venv\Scripts\python -m ses_degistirici
```

- Ses motoru: [`src/ses_degistirici/engine`](src/ses_degistirici/engine)
- Exe derlemek: `pyinstaller packaging/ses_degistirici.spec --noconfirm`
- Ekran görüntülerini yenilemek: `python tools/make_screenshots.py`
- Sürüm yayınlamak: `git tag v0.1.0 && git push --tags` → GitHub Actions exe'yi Releases'e ekler.

Katkı rehberi: [CONTRIBUTING.md](CONTRIBUTING.md)

## Lisans

[MIT](LICENSE). VB-Cable, VB-Audio Software'in ürünüdür ve bu projeye dahil değildir.
