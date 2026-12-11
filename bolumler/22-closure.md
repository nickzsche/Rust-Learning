# 22 — Closure: ortamını hatırlayan fonksiyon

[İçindekiler](../README.md)

Closure (kapalı fonksiyon), tanımlandığı çevredeki değerleri yakalayabilir. Python lambda'yı andırır ama Rust sahiplik kurallarını da uygular.

~~~rust
fn main() {
    let carpan = 3;
    let carp = |n: i32| n * carpan;
    assert_eq!(carp(4), 12);
}
~~~

Dikey çizgiler parametreleri çevreler. Derleyici closure'un çevreden ne şekilde veri aldığını gövdeye bakarak çıkarır.

~~~rust
fn main() {
    let mut toplam = 0;
    let mut ekle = |n| toplam += n;
    ekle(3);
    ekle(4);
    assert_eq!(toplam, 7);
}
~~~

Bu closure dışarıdaki toplamı mutable borrow eder.

~~~rust
fn uygula<F: FnOnce() -> String>(islem: F) -> String {
    islem()
}
fn main() {
    let ad = String::from("Rust");
    let teslim = move || ad;
    let sonuc = uygula(teslim);
    assert_eq!(sonuc, "Rust");
}
~~~

Fn tekrar çağrılabilir ve yakalananı özel olarak değiştirmeyi gerektirmez. FnMut mutable erişimle çağrılır. FnOnce en az bir kez çağrılabilir, yakalananı tüketebilir. Her closure FnOnce'dır; uygun olanlar daha güçlü trait'leri de sağlar. `move` ortamdan yakalanan değerleri closure'a taşır veya Copy ise kopyalar; tek başına FnOnce-only yapmaz.

~~~rust
fn main() {
    let mut isimler = vec!["Deniz", "Ada", "Mert"];
    isimler.sort_by_key(|ad| ad.len());
    assert_eq!(isimler[0], "Ada");
}
~~~

Alıştırma: eşik değeri yakalayan ve sayı bu eşiği aşıyorsa true döndüren closure yaz. Sonra bu closure ile bir Vec'i filtrele.

---
[Önceki bölüm](21-lifetime.md) · [Sonraki bölüm](23-iteratorler.md)
