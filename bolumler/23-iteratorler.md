# 23 — Iterator: veriyi adım adım işlemek

[İçindekiler](../README.md)

Iterator, sıradaki elemanı Option olarak üreten bir arayüzdür. Döngünün kendisini yazmak yerine ne istediğimizi tarif edebiliriz.

~~~rust
fn main() {
    let sayilar = [1, 2, 3, 4, 5, 6];
    let kareler: Vec<i32> = sayilar.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    assert_eq!(kareler, [4, 16, 36]);
}
~~~

`iter` shared referans, `iter_mut` mutable referans, `into_iter` koleksiyonun türüne göre sahipli veya ödünç eleman üretir. `copied` Copy değerleri referanstan kopyalar. Adaptörler (map, filter, take) tembeldir: tüketici çağrılmadan işlem yapmaz.

~~~rust
fn main() {
    let toplam = [2, 3, 4].iter().fold(1, |birikim, n| birikim * n);
    assert_eq!(toplam, 24);
    let a = ["a", "b"];
    let b = [10, 20];
    let eslesme: Vec<_> = a.into_iter().zip(b).collect();
    assert_eq!(eslesme, [("a", 10), ("b", 20)]);
}
~~~

`fold` bir başlangıç değerinden başlayarak sonuç biriktirir. `zip` iki iterator'ü kısa olan bitene kadar eşler.

~~~rust
struct Sayac(u8);
impl Iterator for Sayac {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> {
        if self.0 >= 3 { return None; }
        self.0 += 1;
        Some(self.0)
    }
}
fn main() {
    let sonuc: Vec<_> = Sayac(0).collect();
    assert_eq!(sonuc, [1, 2, 3]);
}
~~~

`type Item` associated type (ilişkili tür): bu iterator'ün ne ürettiğini belirler.

Alıştırma: bir fiyat listesindeki 100'den büyük ürünlere %10 indirim uygula ve sonucu topla. Hem for ile hem iterator ile çöz; hangisi daha okunur?

---
[Önceki bölüm](22-closure.md) · [Sonraki bölüm](24-moduller-ve-crate.md)
