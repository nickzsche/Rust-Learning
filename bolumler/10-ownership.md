# 10 — Ownership (sahiplik)

[İçindekiler](../README.md)

Burası Rust'ın merkezidir. Başta derleyici sana gereksiz yere itiraz ediyor gibi gelebilir. Aslında kaynağı kimin temizleyeceği konusunda belirsizliği ortadan kaldırıyor.

Bir owned (sahipli) değer genellikle tek bir sahip tarafından yönetilir. Değer taşındığında eski binding artık kullanılamaz. Kapsam bitince değer bırakılır; paylaşılmış sahiplik için ileride Rc ve Arc göreceğiz.

~~~rust
fn main() {
    let a = String::from("selam");
    let b = a; // move: sahiplik b'ye geçti
    println!("{b}");
}
~~~

Şu örnek bilerek derlenmez:

~~~rust,compile_fail
fn main() {
    let a = String::from("selam");
    let b = a;
    println!("{a} {b}"); // E0382: taşınmış değer
}
~~~

Move her zaman bellek içeriğinin fiziksel olarak başka bir yere kopyalanması demek değildir. String gibi değerlerde aktarım, buffer sahipliğinin değişmesidir.

~~~rust
fn main() {
    let a = String::from("selam");
    let b = a.clone(); // bağımsız bir kopya
    let x = 42;
    let y = x; // i32: Copy
    println!("{a} {b} {x} {y}");
}
~~~

`Copy` örtük olarak kopyalanabilen türlerin trait'idir. `Clone` açıkça kopyalama ister; maliyeti türe bağlıdır. Clone'u her hata mesajında refleks olarak kullanmak gereksiz tahsis yaratabilir.

~~~rust
fn teslim_al(s: String) -> String {
    println!("{s}");
    s
}
fn main() {
    let not = String::from("rapor");
    let not = teslim_al(not);
    println!("{not}");
}
~~~

Fonksiyon da sahiplik alabilir ve geri döndürebilir. Her seferinde geri döndürmek yerine bir sonraki bölümde ödünç alma kullanacağız.

Alıştırma: bir Vec oluştur, başka değişkene taşı; ilk değişkeni kullanınca çıkan hatayı oku. Clone ile çöz, ardından neden pahalı olabileceğini düşün.

---
[Önceki bölüm](09-bellek-stack-heap.md) · [Sonraki bölüm](11-borrowing-ve-referanslar.md)
