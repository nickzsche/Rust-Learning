# 20 — Trait: davranışı tarif etmek

[İçindekiler](../README.md)

Trait, bir türün ne yapabildiğini anlatan sözleşmedir. Java interface veya Python protocol aklına gelebilir; Rust'taki kuralları kendine özgüdür.

~~~rust
trait Ses {
    fn ses(&self) -> &str;
    fn tanit(&self) -> String {
        format!("Ses: {}", self.ses())
    }
}
struct Kedi;
struct Kopek;
impl Ses for Kedi {
    fn ses(&self) -> &str { "miyav" }
}
impl Ses for Kopek {
    fn ses(&self) -> &str { "hav" }
}
fn dinle(hayvan: &impl Ses) {
    println!("{}", hayvan.tanit());
}
fn main() {
    dinle(&Kedi);
    dinle(&Kopek);
}
~~~

`impl Trait` parametrede bir trait bound'un kısa yazımıdır. Dönüşte impl Trait ise çağırana somut tipi göstermeden tek bir somut tür döndürmemizi sağlar.

~~~rust
use std::fmt::Display;
fn kaydet<T>(deger: &T)
where
    T: Display + Clone,
{
    let kopya = deger.clone();
    println!("{kopya}");
}
fn main() {
    kaydet(&String::from("not"));
}
~~~

`where` uzun trait sınırlarını okunur hale getirir. Plus işareti birden fazla davranış gerektiğini belirtir.

~~~rust
trait Alan {
    fn alan(&self) -> f64;
}
struct Kare(f64);
struct Daire(f64);
impl Alan for Kare {
    fn alan(&self) -> f64 { self.0 * self.0 }
}
impl Alan for Daire {
    fn alan(&self) -> f64 { std::f64::consts::PI * self.0.powi(2) }
}
fn main() {
    let sekiller: Vec<Box<dyn Alan>> = vec![Box::new(Kare(2.0)), Box::new(Daire(1.0))];
    let toplam: f64 = sekiller.iter().map(|s| s.alan()).sum();
    println!("{toplam:.2}");
}
~~~

`dyn Trait` trait object kullanır: çalışma zamanında hangi implementasyonun çağrılacağı belirlenir (dynamic dispatch). Box, sahipli trait object için bir seçenektir, &dyn Trait de kullanılabilir. Her trait dyn uyumlu değildir; örneğin generic metotlar kısıt yaratabilir.

Orphan rule: bir trait'i bir tür için implemente edebilmek genellikle trait veya türden en az birinin yerel olmasını gerektirir. Yabancı türü newtype içine sarmak yaygın çözümdür.

Alıştırma: Log trait'i yaz; konsola ve bellekte bir Vec'e kayıt yapan iki implementasyon geliştir.

---
[Önceki bölüm](19-generics.md) · [Sonraki bölüm](21-lifetime.md)
