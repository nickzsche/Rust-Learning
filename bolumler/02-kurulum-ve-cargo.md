# 02 — Kurulum, rustup ve Cargo

[İçindekiler](../README.md)

İşin güzel tarafı, Rust için ayrı ayrı derleyici ve paket yöneticisi aramana gerek yok. Rustup, araç zincirini (toolchain) kurar ve günceller.

Windows'ta [rustup.rs](https://rustup.rs/) üzerinden kurucuyu indir. Varsayılan MSVC araç zinciri için Visual Studio Build Tools içindeki C++ masaüstü geliştirme bileşenleri gerekebilir. Linux/macOS'ta resmi kurulum komutu:

~~~bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
~~~

Komut ağdan betik indirir; çalıştırmadan önce kaynağı kontrol etmek iyi alışkanlık. Yeni bir terminal açıp aşağıdakileri dene.

~~~bash
rustup update stable
rustc --version
cargo --version
cargo new ilk-projem
cd ilk-projem
cargo run
~~~

`rustc` derleyicidir. `cargo` bağımlılıkları indirir, kodu derler, testleri çalıştırır. `Cargo.toml` manifest (proje tanımı) dosyası, `Cargo.lock` çözümlenen bağımlılık sürümleridir. `src/main.rs` çalıştırılabilir crate'in girişidir.

~~~toml
[package]
name = "ilk-projem"
version = "0.1.0"
edition = "2024"

[dependencies]
~~~

Edition, dilin uyumluluk kurallarını seçer; derleyici sürümüyle aynı şey değildir. Bu rehber 2024 edition ve güncel stable toolchain kullanıyor.

~~~bash
cargo check
cargo build
cargo build --release
cargo fmt
cargo clippy
cargo doc --open
~~~

`check` hızlı derleme kontrolü yapar; `build` çıktı üretir; `--release` optimize edilmiş çıktı içindir. `fmt` biçimlendirir, `clippy` yaygın kod sorunlarını gösterir. `target/` üretilen dosyaların klasörüdür, Git'e koyma.

Alıştırma: Cargo projesi aç, main.rs dosyasını değiştir, debug ve release çıktılarının yerlerini bul. [Cargo Book](https://doc.rust-lang.org/cargo/) ve [Edition Guide](https://doc.rust-lang.org/edition-guide/) elinin altında dursun.

---
[Önceki bölüm](01-rust-nedir.md) · [Sonraki bölüm](03-degiskenler-ve-sabitler.md)
