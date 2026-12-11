# 44 — Proje mimarisi, CI ve yayınlama

[İçindekiler](../README.md)

Bir Rust projesinin iyi görünmesi için onlarca klasör gerekli değil. Önce sorumlulukları ayır, sonra gerçek ihtiyaçlara göre modülleri büyüt.

~~~text
src/
  lib.rs        # tekrar kullanılabilir çekirdek
  main.rs       # CLI veya servis giriş noktası
  domain.rs     # iş kuralları
  storage.rs    # depolama
tests/
  integration.rs
Cargo.toml
README.md
~~~

Domain model işletim sistemi, terminal ve veritabanı ayrıntılarından bağımsız olursa kolay test edilir.

~~~rust
#[derive(Debug, PartialEq)]
struct Gorev {
    baslik: String,
    tamamlandi: bool,
}
impl Gorev {
    fn new(baslik: String) -> Option<Self> {
        if baslik.trim().is_empty() { return None; }
        Some(Self { baslik, tamamlandi: false })
    }
    fn tamamla(&mut self) { self.tamamlandi = true; }
}
fn main() {
    let mut g = Gorev::new("Rust".into()).unwrap();
    g.tamamla();
    assert!(g.tamamlandi);
}
~~~

CLI parse etme, HTTP durum kodları ve SQL bu iş kuralının dışında kalabilir. Dependency inversion, yüksek seviyeli kuralların somut altyapı yerine uygun bir sözleşmeye bağlı olmasıdır. Her iki satırlık modüle trait eklemek zorunda değilsin.

## CI (continuous integration)

~~~yaml
name: Rust
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup update stable
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
~~~

Bu örnek basit bir Cargo projesi içindir. Üretim iş akışında üçüncü taraf action'ları gözden geçir, mümkünse tam commit SHA'sına sabitle, izinleri minimumda tut. Testleri desteklediğin işletim sistemlerinde de çalıştır.

~~~bash
cargo package --list
cargo publish --dry-run
~~~

Kütüphaneni crates.io'ya yayınlamadan önce lisans, README, sürüm, doküman ve paket içeriğini kontrol et. Dry-run gerçek yayın yapmaz. SemVer, uyumlu ve kırıcı API değişikliklerini sürüm numaralarıyla belirtme disiplinidir.

Alıştırma: önceki görev uygulamasını lib/main olarak ayır, CI ekle ve en az beş iş kuralı testi yaz.

---
[Önceki bölüm](43-ileri-ekosistem.md) · [Sonraki bölüm](45-bitirme-projeleri.md)
