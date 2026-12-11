# 24 — Module, crate ve görünürlük

[İçindekiler](../README.md)

Bir proje büyüdükçe bütün kodu main.rs içinde tutmak zorlaşıyor. Module (modül), isimleri düzenler ve görünürlüğü kontrol eder. Crate derleyicinin tek birim olarak derlediği binary veya library'dir. Package, Cargo.toml ile tanımlanan pakettir; bir library ve birden fazla binary barındırabilir.

~~~rust
mod hesap {
    pub fn iki_kati(n: i32) -> i32 { n * 2 }
    fn gizli() -> i32 { 42 }
    pub fn varsayilan() -> i32 { gizli() }
}
use hesap::iki_kati;
fn main() {
    assert_eq!(iki_kati(5), 10);
    assert_eq!(hesap::varsayilan(), 42);
}
~~~

`pub` görünürlük açar. `pub(crate)` sadece mevcut crate içinden erişime izin verir. `use` bir yolu kapsama getirir; Python'daki import gibi dosyayı çalıştırmaz.

## Ayrı dosyalarla düzen

~~~text
src/
  main.rs
  hesap.rs
~~~

hesap.rs:

~~~rust,ignore
pub fn topla(a: i32, b: i32) -> i32 {
    a + b
}
~~~

main.rs:

~~~rust,ignore
mod hesap;
use crate::hesap::topla;
fn main() {
    println!("{}", topla(2, 3));
}
~~~

`crate::` kökten, `super::` üst modülden, `self::` mevcut modülden yol başlatır. Modülleri klasörlerle büyütebilirsin: hesap.rs ve hesap/alt.rs. Modern düzende mod.rs zorunlu değil.

~~~rust
mod api {
    mod ic {
        pub fn ping() -> &'static str { "pong" }
    }
    pub use ic::ping;
}
fn main() {
    assert_eq!(api::ping(), "pong");
}
~~~

Re-export (yeniden dışa açma), iç dosya organizasyonunu API kullanıcısından saklamak için faydalıdır.

Alıştırma: hesap ve rapor adında iki modül oluştur; sadece dışarıdan kullanılması gereken fonksiyonları pub yap.

---
[Önceki bölüm](23-iteratorler.md) · [Sonraki bölüm](25-cargo-ve-bagimliliklar.md)
