# 15 — Option: boş değerle çalışmak

[İçindekiler](../README.md)

Başka dillerde null veya None ile başlayan nice hata vardır. Rust'ta değerin bulunmaması normal bir durum olabilir ama bunu türde belirtmemiz gerekir.

`Option<T>` iki varyanttan oluşur: `Some(T)` ve `None`.

~~~rust
fn ilk(kelimeler: &[&str]) -> Option<String> {
    kelimeler.first().map(|s| s.to_string())
}
fn main() {
    assert_eq!(ilk(&["rust", "cargo"]), Some("rust".into()));
    assert_eq!(ilk(&[]), None);
}
~~~

`map` varsa iç değeri dönüştürür, yoksa None'ı korur.

~~~rust
fn main() {
    let yas: Option<u8> = None;
    let gorunen = yas.unwrap_or(18);
    assert_eq!(gorunen, 18);
    let ad = Some(String::from("Ada"));
    println!("{}", ad.as_deref().unwrap_or("Misafir"));
    println!("{ad:?}"); // hâlâ kullanılabilir
}
~~~

`unwrap` None ise panic verir. Varsayılan değerin gerçekten doğru olduğu durumlarda unwrap_or kullan. `as_deref` sahipliği taşımadan iç değere referans sağlar.

~~~rust
fn ilk_rakam(s: &str) -> Option<u32> {
    let c = s.chars().next()?;
    c.to_digit(10)
}
fn main() {
    assert_eq!(ilk_rakam("7a"), Some(7));
    assert_eq!(ilk_rakam(""), None);
    assert_eq!(ilk_rakam("x"), None);
}
~~~

`?` bir Option döndüren fonksiyonda None görülünce erken None döndürür. `and_then` Option döndüren dönüşümleri zincirlemek için kullanılır.

Alıştırma: bir öğrenci listesinde isme göre arama yapan Option döndürücü yaz.

---
[Önceki bölüm](14-enum-ve-pattern-matching.md) · [Sonraki bölüm](16-result-ve-hata-yonetimi.md)
