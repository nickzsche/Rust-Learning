# 25 — Cargo, bağımlılıklar ve workspace

[İçindekiler](../README.md)

Her şeyi sıfırdan yazmak zorunda değiliz. [crates.io](https://crates.io/) paket deposu, [docs.rs](https://docs.rs/) paketlerin API dokümantasyonudur. Bilinmeyen bir paketi eklemeden lisansına, bakımına ve transitif bağımlılıklarına bak.

~~~bash
cargo add serde --features derive
cargo add serde_json
cargo tree
cargo update
~~~

Bağımlılık örneği:

~~~toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
~~~

Feature (özellik bayrağı), crate'in isteğe bağlı bölümlerini derlemeye dahil eder. Sürüm "1" SemVer kapsamında uyumlu 1.x sürümlerine izin verir. Cargo.lock çözümlenen sürümleri kaydeder. Özellikle uygulamalarda lockfile'ı Git'te tut; kütüphanelerde de tekrar üretilebilir geliştirme/test için tutulabilir.

## Workspace

Birden fazla paketi tek repo içinde yöneteceksen:

~~~toml
# Kök Cargo.toml
[workspace]
members = ["app", "corelib"]
resolver = "3"
~~~

~~~bash
cargo new app
cargo new corelib --lib
cargo test --workspace
cargo check -p app
~~~

app/Cargo.toml içindeki bağımlılık:

~~~toml
[dependencies]
corelib = { path = "../corelib" }
~~~

Workspace üyeleri ortak target klasörünü ve lockfile'ı paylaşır. Resolver 3, 2024 edition ile gelen MSRV uyumlu çözümleme davranışını varsayılan yapar. MSRV (minimum supported Rust version), paketin desteklediği en eski derleyiciyi ifade eder; kendin test etmediğin bir MSRV'yi ilan etme.

## Profil ve güvenlik

~~~toml
[profile.release]
lto = "thin"
~~~

LTO, link sırasında çapraz modül optimizasyonudur; derlemeyi yavaşlatabilir. Güvenlik için cargo-audit aracı ayrı kurulur, bilinen advisory'leri denetler ama güvenlik garantisi değildir.

~~~bash
cargo install cargo-audit --locked
cargo audit
~~~

Alıştırma: iki üyeli workspace oluştur, app içinden corelib fonksiyonunu çağır. cargo tree ile bağımlılığı gör. [Cargo referansı](https://doc.rust-lang.org/cargo/reference/).

---
[Önceki bölüm](24-moduller-ve-crate.md) · [Sonraki bölüm](26-testler-ve-dokumantasyon.md)
