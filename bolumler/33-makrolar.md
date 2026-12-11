# 33 — Macro: kod üreten kod

[İçindekiler](../README.md)

println!, vec! ve format! kullandık. Ünlem bunların normal fonksiyon olmadığını gösteriyordu. Makrolar derleme sırasında Rust sözdiziminden yeni kod üretebilir.

~~~rust
macro_rules! iki_kat {
    ($ifade:expr) => {{
        let deger = $ifade;
        deger * 2
    }};
}
fn main() {
    assert_eq!(iki_kat!(3 + 4), 14);
}
~~~

`macro_rules!` declarative macro (bildirimsel makro) tanımlar. `$ifade:expr` bir expression yakalar. Çift blok, yerel isimlerin kapsamını sınırlar. İfadeyi iki kez çalıştırmamak için önce değişkene atadık.

~~~rust
macro_rules! toplam {
    ($($n:expr),* $(,)?) => {
        0 $(+ $n)*
    };
}
fn main() {
    assert_eq!(toplam!(1, 2, 3,), 6);
    assert_eq!(toplam!(), 0);
}
~~~

`$() *` tekrarlanan desen, `$(,)?` isteğe bağlı son virgül. Macro hygiene, makronun bazı isimlerinin çağrı kapsamıyla yanlışlıkla çakışmasını önler.

~~~rust
macro_rules! hata_yaz {
    ($($arg:tt)*) => {
        eprintln!("[HATA] {}", format_args!($($arg)*))
    };
}
fn main() {
    hata_yaz!("{} bulunamadı", "dosya");
}
~~~

Procedural macro (prosedürel makro) ayrı proc-macro crate'inde TokenStream üzerinde çalışır. Derive, attribute ve function-like çeşitleri vardır. serde'nin derive özelliği buna örnektir. syn ve quote sık kullanılan araçlardır.

Fonksiyon aynı işi rahatça yapıyorsa önce fonksiyon yaz. Makro, gerçekten sözdizimsel tekrar veya kod üretimi gerektiğinde değerlidir.

Alıştırma: anahtar ve değerlerden HashMap oluşturan küçük macro_rules! makrosu tasarla; aynı anahtar tekrar gelirse davranışı belgele.

---
[Önceki bölüm](32-async-await-ve-tokio.md) · [Sonraki bölüm](34-unsafe-rust.md)
