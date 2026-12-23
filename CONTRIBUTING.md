# Katkı rehberi / Contributing

1. Bir issue açın ya da mevcut birini seçin.
2. Testi önce yazın, sonra kodu. Ses döngülerinde (`src/audio/session.rs` içindeki `capture` ve `render`) bellek ayırmayın, dosyaya dokunmayın, kilit beklemeyin.
3. `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` ve `cargo test` temiz geçmeli.
4. Commit mesajları: `feat: …`, `fix: …`, `docs: …`, `test: …`.

Katmanlar: `engine/` (saf DSP) → `audio/` (cihazlar, akışlar, kayıt) → `ui/` (egui). Üst katman alttakini kullanır, tersi olmaz.

---

1. Open or pick an issue. 2. Write the test first, then the code; never allocate, do file I/O or wait on a lock inside the audio loops. 3. `cargo fmt`, `cargo clippy` and `cargo test` must pass. 4. Use Conventional Commits.
