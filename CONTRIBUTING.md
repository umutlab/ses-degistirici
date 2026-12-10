# Katkı rehberi / Contributing

1. Bir issue açın ya da mevcut birini seçin.
2. Testi önce yazın (`pytest`), sonra kodu. Ses geri çağrısında (`audio/live_session.py`) bellek ayırma, dosya G/Ç veya kilit kullanmayın.
3. `python -m pytest --cov=ses_degistirici.engine --cov=ses_degistirici.audio --cov-fail-under=80` geçmeli.
4. Commit mesajları: `feat: …`, `fix: …`, `docs: …`, `test: …`.

Katmanlar: `engine/` (saf DSP) → `audio/` (cihazlar, akışlar, kayıt) → `ui/` (PySide6). Üst katman alttakini kullanır, tersi olmaz.

---

1. Open or pick an issue. 2. Write the test first, then the code; never allocate, do file I/O or lock inside the audio callback. 3. Keep coverage ≥ 80 %. 4. Use Conventional Commits.
