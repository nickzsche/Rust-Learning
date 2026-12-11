# 26 — Test yazmak, rustdoc ve Clippy

[İçindekiler](../README.md)

Test, kodun çalıştığını iddia etmek yerine beklenen davranışı otomatik kontrol etmek demek. Unit test tek bir parçayı, integration test parçaların birlikte çalışmasını sınar.

src/lib.rs:

~~~rust
/// Bir sayının çift olup olmadığını kontrol eder.
pub fn cift_mi(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cift_ve_tek() {
        assert!(cift_mi(4));
        assert!(!cift_mi(5));
    }

    #[test]
    fn negatif_ve_sifir() {
        assert!(cift_mi(-2));
        assert!(cift_mi(0));
    }
}
~~~

`#[test]` test fonksiyonunu işaretler, `cfg(test)` sadece test derlemesinde modülü etkinleştirir. assert başarısız olursa panic oluşur.

~~~rust
fn bol(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}
#[test]
fn bolme_sinirlari() {
    assert_eq!(bol(8, 2), Some(4));
    assert_eq!(bol(8, 0), None);
    assert_eq!(bol(i32::MIN, -1), None);
}
~~~

Integration test için tests/hesap.rs dosyası oluştur; library crate'in public API'sini kendi crate adıyla import et.

~~~bash
cargo test
cargo test bolme_sinirlari
cargo test -- --nocapture
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --open
~~~

## Dokümantasyon testi

Rustdoc, /// açıklamasındaki Rust örneklerini derleyip test edebilir.

~~~rust
/// İki sayıyı toplar.
///
/// ```
/// // Gerçek library dokümanında crate adını kullan.
/// assert_eq!(2 + 3, 5);
/// ```
pub fn topla(a: i32, b: i32) -> i32 {
    a + b
}
~~~

Asıl dokümanda örneğin kendi fonksiyonunu çağırmasını sağla. `cargo test --doc` dokümantasyon örneklerini çalıştırır. Property-based test (özellik tabanlı test) için proptest gibi araçlar rastgele girdilerle özellikleri sınar.

Alıştırma: 15. bölümdeki ilk_rakam fonksiyonuna boş metin, Türkçe harf, rakam ve baştaki boşluk için test yaz.

---
[Önceki bölüm](25-cargo-ve-bagimliliklar.md) · [Sonraki bölüm](27-dosya-islemleri-ve-io.md)
