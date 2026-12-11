# Derleyici hatalarını okumak

Rust hata mesajında önce error[E...] koduna, sonra dosya ve satıra, ardından help ve note kısımlarına bak. Hata gösterilen satır, sebebin başladığı satır olmayabilir.

## E0382 — moved value

~~~rust,compile_fail
fn main() {
    let a = String::from("rust");
    let b = a;
    println!("{a} {b}");
}
~~~

Çözüm: sahipliği gerçekten devretmek gerekmiyorsa ödünç al.

~~~rust
fn main() {
    let a = String::from("rust");
    let b = &a;
    println!("{a} {b}");
}
~~~

## E0502 — immutable ve mutable borrow çakışması

~~~rust,compile_fail
fn main() {
    let mut v = vec![1, 2];
    let ilk = &v[0];
    v.push(3);
    println!("{ilk}");
}
~~~

Çözüm: referansı push'tan önce kullan veya i32 değerini kopyala.

~~~rust
fn main() {
    let mut v = vec![1, 2];
    let ilk = v[0];
    v.push(3);
    println!("{ilk}");
}
~~~

## E0597 — borrowed value does not live long enough

~~~rust,compile_fail
fn main() {
    let r;
    {
        let s = String::from("geçici");
        r = &s;
    }
    println!("{r}");
}
~~~

Çözüm: sahipli değeri daha geniş kapsamda tut ya da sahipliği dışarı taşı.

## E0308 — mismatched types

~~~rust,compile_fail
fn main() {
    let n: u8 = 3u16;
    println!("{n}");
}
~~~

Dönüşümü gerekçelendir: u8::try_from(3u16) taşmayı hata olarak ifade eder.

## E0277 — trait bound sağlanmıyor

~~~rust,compile_fail
struct Veri;
fn main() {
    println!("{:?}", Veri);
}
~~~

Debug implementasyonu ekle veya bu biçimlendirmeyi kullanma.

~~~rust
#[derive(Debug)]
struct Veri;
fn main() {
    println!("{:?}", Veri);
}
~~~

Hata kodu için `rustc --explain E0382` gibi komutları kullan. Ayrıca [Rust error index](https://doc.rust-lang.org/error_codes/error-index.html) var.

[İçindekiler](README.md)
