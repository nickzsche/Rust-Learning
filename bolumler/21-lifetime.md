# 21 — Lifetime: referanslar ne kadar geçerli?

[İçindekiler](../README.md)

Lifetime (yaşam süresi), referansın geçerli kalabileceği bölgeyi ifade eder. Belleği canlı tutan sihirli bir etiket değildir. Rust referansların işaret ettikleri veriden daha uzun yaşamasına izin vermez.

~~~rust
fn ilk_kelime(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
fn main() {
    let mesaj = String::from("rust öğren");
    println!("{}", ilk_kelime(&mesaj));
}
~~~

Burada lifetime yazmadık. Lifetime elision (örtük yaşam süresi çıkarımı), tek girdi referansının lifetime'ını dönüşe bağlayabiliyor.

~~~rust
fn uzun<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
fn main() {
    let a = String::from("cargo");
    let b = String::from("rust");
    assert_eq!(uzun(&a, &b), "cargo");
}
~~~

`'a`, iki girdinin ortak geçerlilik süresiyle dönüşün ilişkisini ifade eder. Bu imza iki String'in aynı anda yok edilmesi gerektiği anlamına gelmez.

~~~rust,compile_fail
fn main() {
    let r;
    {
        let s = String::from("geçici");
        r = &s;
    } // s burada bırakılır
    println!("{r}");
}
~~~

Derleyici dangling reference (artık geçerli olmayan referans) oluşmasını önler. Çözüm, owned String döndürmek veya verinin daha geniş kapsamda yaşamasını sağlamaktır.

~~~rust
struct Satir<'a> {
    icerik: &'a str,
}
fn main() {
    let metin = String::from("ilk satır");
    let s = Satir { icerik: &metin };
    println!("{}", s.icerik);
    let sabit: &'static str = "program boyunca geçerli";
    println!("{sabit}");
}
~~~

`'static` referansın program boyunca geçerli olabileceğini ifade eder. `T: 'static` bound'u ise T'nin kısa ömürlü dış referanslara bağlı olmamasıdır; nesnenin sonsuza dek yaşayacağı anlamına gelmez.

Alıştırma: iki String arasından kısa olanı referans olarak döndür. Sonra yalnızca ilk girdiden veri döndürüyorsan imzayı iki bağımsız lifetime ile nasıl yazacağını dene.

---
[Önceki bölüm](20-traitler.md) · [Sonraki bölüm](22-closure.md)
