# 36 — İleri tür sistemi: associated type, const generics ve GAT

[İçindekiler](../README.md)

Tür sistemi sadece değişkenlerin int veya String olduğunu anlamak için kullanılmaz. Bazen uygulamanın kurallarını derleyiciye taşıyabiliriz.

~~~rust
trait Depo {
    type Kayit;
    fn ilk(&self) -> Option<&Self::Kayit>;
}
struct Bellek(Vec<String>);
impl Depo for Bellek {
    type Kayit = String;
    fn ilk(&self) -> Option<&String> { self.0.first() }
}
fn main() {
    let d = Bellek(vec!["not".into()]);
    assert_eq!(d.ilk().map(String::as_str), Some("not"));
}
~~~

Associated type, bir implementasyonun bağlı türünü belirler. Generic parametre ise aynı tür için farklı implementasyonlara olanak verebilir.

~~~rust
struct Tampon<const N: usize> {
    veri: [u8; N],
}
impl<const N: usize> Tampon<N> {
    fn new() -> Self { Self { veri: [0; N] } }
    fn len(&self) -> usize { self.veri.len() }
}
fn main() {
    let t = Tampon::<32>::new();
    assert_eq!(t.len(), 32);
}
~~~

Const generics, tür parametresi yerine derleme zamanında bilinen değer parametresi taşır. Her karmaşık sabit ifade stable Rust'ta generic bağlamda kullanılabilir değildir.

~~~rust
trait Gorunum {
    type Parca<'a> where Self: 'a;
    fn parca(&self) -> Self::Parca<'_>;
}
impl Gorunum for String {
    type Parca<'a> = &'a str;
    fn parca(&self) -> &str { self.as_str() }
}
fn main() {
    let s = String::from("rust");
    assert_eq!(s.parca(), "rust");
}
~~~

GAT (generic associated type), ilişkili türün kendi parametrelerine sahip olmasıdır. Burada dönüş türü borrow'un lifetime'ına bağlı. HRTB (higher-ranked trait bound) ise örneğin for<'a> Fn(&'a str) ile her uygun lifetime için çalışmayı talep eder.

## Typestate

~~~rust
struct Kapali;
struct Acik;
struct Kapi<D> { durum: D }
impl Kapi<Kapali> {
    fn ac(self) -> Kapi<Acik> { Kapi { durum: Acik } }
}
impl Kapi<Acik> {
    fn kapat(self) -> Kapi<Kapali> { Kapi { durum: Kapali } }
}
fn main() {
    let k = Kapi { durum: Kapali };
    let _k = k.ac().kapat();
}
~~~

Kapalı kapıda kapat() çağrısı artık derlenmez. Typestate, geçersiz durum geçişlerini türle engelleme desenidir.

Alıştırma: Taslak ve Yayinlanmis durumları olan bir belge türü tasarla; sadece taslak düzenlenebilsin.

---
[Önceki bölüm](35-ffi-ve-c.md) · [Sonraki bölüm](37-pin-ve-future.md)
