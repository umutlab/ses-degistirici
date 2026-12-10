# Ses Değiştirici

**Discord, oyunlar ve kayıt için gerçek zamanlı ses değiştirici.** Erkek, Kalın, İnce ve Kız Sesi modları; ücretsiz ve açık kaynak.

[English](README.en.md)

![Ses Değiştirici ekran görüntüsü](docs/screenshot.png)

## Özellikler

- **4 mod + Kapalı:** Erkek (tam kalın), Kalın, İnce, Kız Sesi. Her mod için **Yoğunluk** kaydırıcısı.
- **Doğal kız sesi:** Perde ile ses rengi (formant) ayrı kaydırılır, "sincap sesi" olmaz.
- **Canlı:** Sesiniz anında değişir ve Discord, oyunlar, OBS gibi programlara gider.
- **Kayıt:** Değişmiş sesinizi tek tıkla WAV olarak kaydedin (`Belgeler\Ses Değiştirici`).
- **Kendimi duy:** Değişmiş sesinizi kulaklıktan dinleyin.
- Klavye kısayolları: `1`–`5` mod seçer, `Boşluk` canlıyı açar/kapatır.
- Türkçe / English arayüz. İnternet bağlantısı kurmaz, veri toplamaz.

## Kurulum (3 adım)

1. **VB-Cable'ı kurun** (ücretsiz sanal ses kablosu): <https://vb-audio.com/Cable/> → kurulumdan sonra bilgisayarı yeniden başlatın.
   *Sadece kayıt yapacaksanız bu adım gerekmez.*
2. [Releases](../../releases) sayfasından `SesDegistirici-vX.Y.Z-windows.zip` dosyasını indirin, bir klasöre çıkarın ve `SesDegistirici.exe`'yi çalıştırın.
3. **Discord** → Ayarlar → Ses ve Görüntü → **Giriş Cihazı: `CABLE Output`**. Programda Çıkış'ın `CABLE Input` olduğundan emin olun ve **CANLI**'yı açın.

### "Windows bilgisayarınızı korudu" uyarısı

Program dijital olarak imzalanmadığı için (imza sertifikası ücretlidir) Windows SmartScreen uyarı verebilir.
**Daha fazla bilgi → Yine de çalıştır** ile açabilirsiniz. Kaynak kodun tamamı bu depodadır; dilerseniz kendiniz derleyebilirsiniz.

## Sık sorulan sorular

**Gecikme ne kadar?** Yaklaşık 50–75 ms (Windows ses sistemi ≈ 50 ms + ses işleme ≈ 21 ms). Sohbette fark edilmez.

**Discord sesimi duymuyor.** Discord'da giriş cihazı `CABLE Output`, programda çıkış `CABLE Input` olmalı ve CANLI açık olmalı. Discord'un "Gürültü azaltma" özelliği sesi bozarsa kapatın.

**"Cihaz 48 kHz desteklemiyor" hatası.** Windows Ses ayarları → cihaz → Özellikler → Gelişmiş → *48000 Hz* seçin.

**Kız sesi yeterince ince değil / fazla ince.** Yoğunluk kaydırıcısıyla ayarlayın.

## Geliştirme

```powershell
uv venv --python 3.12 .venv
uv pip install --python .venv -e ".[dev]"
.venv\Scripts\python -m pytest
.venv\Scripts\python -m ses_degistirici
```

- Ses motoru: [`src/ses_degistirici/engine`](src/ses_degistirici/engine) — saf numpy, cihazdan bağımsız.
- Önayarları dinlemek için: `python tools/render_presets.py --kaydet cikti/`
- Exe derlemek için: `pyinstaller packaging/ses_degistirici.spec --noconfirm`
- Sürüm yayınlamak: `git tag v0.1.0 && git push --tags` → GitHub Actions exe'yi Releases'e ekler.


## Lisans

[MIT](LICENSE). VB-Cable, VB-Audio Software'in ürünüdür ve bu projeye dahil değildir.
