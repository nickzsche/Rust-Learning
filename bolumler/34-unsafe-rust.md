# 34 — Unsafe Rust ve güvenlik sözleşmeleri

[İçindekiler](../README.md)

Rust'ın safe kısmı bazı düşük seviyeli işlemlere izin vermez. Unsafe blok ile belirli işlemlerin güvenlik koşullarını programcı üstlenir. Bu, derleyicinin tüm kontrollerini kapatmaz.

~~~rust
fn main() {
    let n = 42;
    let p: *const i32 = &n;
    // SAFETY: p, hâlâ yaşayan ve doğru hizalanmış n'yi gösteriyor.
    let deger = unsafe { *p };
    assert_eq!(deger, 42);
}
~~~

Raw pointer (`*const T`, `*mut T`) oluşturmak tek başına unsafe değildir; dereference güvenlik şartlarına bağlıdır. Geçerli adres, hizalama, başlangıç durumu, provenance ve aliasing kuralları önemlidir. UB (undefined behavior), dilin hiçbir davranış garantisi vermediği durumdur.

~~~rust
fn ortadan_bol(s: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let orta = s.len() / 2;
    s.split_at_mut(orta)
}
fn main() {
    let mut sayilar = [1, 2, 3, 4];
    let (a, b) = ortadan_bol(&mut sayilar);
    a[0] = 9;
    b[0] = 8;
    assert_eq!(sayilar, [9, 2, 8, 4]);
}
~~~

Standart kütüphane, güvenli API ile düşük seviyeli uygulamayı saklayabilir. Aynı işi unsafe yazmak yerine bu yöntemi kullanmak daha doğru.

~~~rust
/// # Safety
/// p, okunabilir ve hizalı, geçerli bir i32'ye işaret etmeli.
/// Değer erişim boyunca canlı ve okuma veri yarışından uzak olmalı.
unsafe fn oku(p: *const i32) -> i32 {
    // SAFETY: çağıranın yukarıdaki sözleşmeyi sağladığı kabul ediliyor.
    unsafe { *p }
}
fn main() {
    let x = 7;
    // SAFETY: x canlı; shared referanstan pointer alındı.
    assert_eq!(unsafe { oku(&x) }, 7);
}
~~~

2024 edition, unsafe fn içindeki unsafe işlemler için açık blok kullanımını teşvik eden unsafe_op_in_unsafe_fn lint'ini varsayılan uyarı yapar. Her unsafe blokta neden güvenli olduğunu yaz. Miri, desteklenen yürütmelerde bazı UB türlerini yakalayabilen nightly aracıdır, tüm olasılıkları kanıtlamaz.

~~~bash
rustup +nightly component add miri
cargo +nightly miri test
~~~

Alıştırma: önce safe slice API'leriyle parçalama yap; hangi güvenlik garantilerini API'nin sağladığını not et. [Rustonomicon](https://doc.rust-lang.org/nomicon/).

---
[Önceki bölüm](33-makrolar.md) · [Sonraki bölüm](35-ffi-ve-c.md)
