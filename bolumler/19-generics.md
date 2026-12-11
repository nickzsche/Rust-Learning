# 19 — Generics: aynı kodu farklı türlerle kullanmak

[İçindekiler](../README.md)

Elinde i32 için bir liste, String için başka bir liste olduğunu düşün. Sırf eleman türü değişti diye aynı algoritmayı tekrar yazmak istemeyiz. Generic (jenerik) tür parametresi bu tekrarın önüne geçer.

~~~rust
fn ilk<T>(liste: &[T]) -> Option<&T> {
    liste.first()
}
fn main() {
    assert_eq!(ilk(&[10, 20]), Some(&10));
    assert_eq!(ilk(&["a", "b"]), Some(&"a"));
}
~~~

`T` henüz belirlenmemiş bir türü temsil eder. Derleyici çağrıdaki somut türü çıkarır. Fonksiyon her T için geçerli işlemleri kullanabilir; mesela karşılaştırma yapmak istersek bir sınır (bound) gerekir.

~~~rust
fn maksimum<T: Ord>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}
fn main() {
    assert_eq!(maksimum(4, 7), 7);
    assert_eq!(maksimum("a", "z"), "z");
}
~~~

`Ord` tam sıralama sağlayan trait. f64 NaN nedeniyle Ord değildir. Float sıralaması gerektiğinde total_cmp gibi açık bir strateji seç.

~~~rust
struct Nokta<T> {
    x: T,
    y: T,
}
impl<T> Nokta<T> {
    fn x(&self) -> &T { &self.x }
}
impl Nokta<f64> {
    fn uzaklik(&self) -> f64 { self.x.hypot(self.y) }
}
fn main() {
    let p = Nokta { x: 3.0_f64, y: 4.0 };
    assert_eq!(p.uzaklik(), 5.0);
    println!("{}", p.x());
}
~~~

Monomorphization, derleyicinin generic kodu kullanılan somut türlere göre özelleştirmesidir. Çoğu zaman çalışma zamanı dispatch maliyeti yoktur, fakat binary büyüyebilir.

Alıştırma: iki değer tutan generic Cift<T, U> struct'ı ve içindekileri tuple olarak döndüren metot yaz.

---
[Önceki bölüm](18-hashmap-hashset.md) · [Sonraki bölüm](20-traitler.md)
