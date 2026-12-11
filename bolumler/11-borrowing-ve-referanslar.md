# 11 — Borrowing ve referanslar

[İçindekiler](../README.md)

Bir kitabı okumak için kitabın sahibi olmak zorunda değilsin. Referans (`&T`) da buna benzer: sahibini değiştirmeden veriye erişirsin. Borrow (ödünç alma) derleyici tarafından izlenir.

~~~rust
fn uzunluk(metin: &str) -> usize {
    metin.len()
}

fn main() {
    let mesaj = String::from("rust");
    assert_eq!(uzunluk(&mesaj), 4);
    println!("{mesaj}");
}
~~~

`&String` gerektiğinde `&str` olarak kullanılabilir. Fonksiyon yalnızca okuma yapıyorsa çoğu zaman &str daha esnek.

~~~rust
fn ekle(metin: &mut String) {
    metin.push('!');
}

fn main() {
    let mut mesaj = String::from("merhaba");
    ekle(&mut mesaj);
    println!("{mesaj}");
}
~~~

`&mut T` özel (exclusive) erişim sağlar. Aynı verilere çakışan mutable ve shared referansların birlikte kullanılması yasaktır. Birden fazla shared referans olabilir.

~~~rust,compile_fail
fn main() {
    let mut s = String::from("a");
    let r1 = &s;
    let r2 = &mut s;
    r2.push('b');
    println!("{r1}");
}
~~~

Borrow checker (ödünç alma denetleyicisi) bu hatayı çalıştırmadan yakalar.

~~~rust
fn main() {
    let mut s = String::from("a");
    let r = &s;
    println!("{r}");
    // r'nin son kullanımı geçti.
    let w = &mut s;
    w.push('b');
    assert_eq!(s, "ab");
}
~~~

NLL (non-lexical lifetimes) sayesinde bir borrow her zaman bloğun sonuna kadar devam etmez. Çözüm önce borrow'un son kullanımını bulmak; gerekirse kapsamı küçültmek veya veriyi parçalara ayırmak.

Alıştırma: Vec'e sahipliğini devretmeden toplam hesapla; ayrı fonksiyonla bir eleman ekle.

---
[Önceki bölüm](10-ownership.md) · [Sonraki bölüm](12-string-ve-unicode.md)
