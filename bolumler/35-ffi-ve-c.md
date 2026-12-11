# 35 — FFI ve C ile haberleşmek

[İçindekiler](../README.md)

FFI (Foreign Function Interface), Rust ile başka dillerin fonksiyonlarının birlikte çağrılmasına izin verir. ABI (Application Binary Interface), parametre ve dönüşlerin makine seviyesinde nasıl aktarılacağını tanımlar.

Rust'tan C tarafına çağrı örneği (standart C kütüphanesindeki abs):

~~~rust
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(n: c_int) -> c_int;
}
fn main() {
    // SAFETY: abs C ABI ile çağrılıyor; -5 temsil edilebilir.
    // c_int::MIN gibi mutlak değeri temsil edilemeyen girdiyi vermiyoruz.
    let sonuc = unsafe { abs(-5) };
    assert_eq!(sonuc, 5);
}
~~~

Bu örnek yaygın platformların C runtime bağlantısına dayanır. Her C fonksiyonu için doğru platform kütüphanesini ve link ayarını kontrol et.

~~~rust
use std::ffi::CString;
fn main() -> Result<(), std::ffi::NulError> {
    let metin = CString::new("rust")?;
    let p = metin.as_ptr();
    assert!(!p.is_null());
    // p, metin canlı kaldığı sürece kullanılabilir;
    // C tarafının bu pointer'ı saklamasına izin verilmemeli.
    Ok(())
}
~~~

C string sonu NUL baytıyla belirlenir, Rust String ise uzunluk bilgisi taşır. CString iç NUL'u reddeder. CStr::from_ptr unsafe'dir; geçerli NUL sonlu bellek şartı vardır.

Rust fonksiyonunu C'ye açmak:

~~~rust
#[repr(C)]
pub struct Nokta {
    pub x: i32,
    pub y: i32,
}

// SAFETY: rust_learning_topla sembolü için çakışma olmaması gerekir.
#[unsafe(no_mangle)]
pub extern "C" fn rust_learning_topla(a: i32, b: i32) -> i32 {
    a.saturating_add(b)
}
~~~

~~~toml
[lib]
crate-type = ["cdylib"]
~~~

`repr(C)` C uyumlu yerleşim için kullanılır; tüm Rust türlerini FFI uyumlu yapmaz. 2024 edition unsafe(no_mangle) ister. Sembol çakışmalarını, bellek tahsis ve serbest bırakma tarafını açık belirle; panic'in FFI sınırını kontrolsüz aşmasına izin verme.

Alıştırma: iki sayının saturating toplamını dışa açan library kur, cdylib çıktısını gözlemle. C başlığını elle yaz veya cbindgen'i araştır.

---
[Önceki bölüm](34-unsafe-rust.md) · [Sonraki bölüm](36-ileri-tur-sistemi.md)
