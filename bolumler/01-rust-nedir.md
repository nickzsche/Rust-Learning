# 01 — Rust neden var?

[İçindekiler](../README.md)

Python'da birkaç satırla bir işi bitirebilirsin. C ile belleğe doğrudan hükmedebilirsin. Rust'ın iddiası bu ikisinin tam ortasında olmak değil; sistem seviyesinde kontrolü, bellek güvenliğiyle birlikte sunmak. Çöp toplayıcı (garbage collector) çalıştırmadan bunu yapabiliyor.

Rust derlenen bir dil. Kaynak kodu doğrudan işletim sistemine uygun makine koduna çevrilir. Derleyici, programı çalıştırmadan önce türleri ve belleğe erişim kurallarını kontrol eder. Safe Rust, bellek güvenliği ihlallerini engellemeyi hedefler; yanlış hesaplama, kilitlenme veya hatalı iş mantığı hâlâ mümkündür.

## İlk iki örnek

~~~rust
fn main() {
    println!("Merhaba Rust!");
}
~~~

`fn` fonksiyon demek. `main` programın giriş noktası. `println!` sonundaki ünlemden tanıdığımız bir macro (makro); satır sonuyla ekrana yazıyor.

~~~rust
fn main() {
    let fiyat = 120;
    let adet = 3;
    println!("Toplam: {} TL", fiyat * adet);
}
~~~

`let` bir isimle değer ilişkilendirir. `{}` biçimlendirme sırasında hesaplanan değerle değiştirilir.

## Nerede işimize yarar?

Komut satırı araçları, ağ servisleri, oyun motorları, gömülü yazılım, WebAssembly, performans gerektiren arka uçlar. Her probleme Rust dayatmak gerekmiyor: bir defalık veri temizliği için Python daha pratik olabilir.

İlk alıştırma: kendi adını ve öğrenmek istediğin üç konuyu üç ayrı satırda yazdır. Buradaki amaç sözdizimine alışmak, henüz mimari kurmak değil.

Kaynak: [Rust ana sayfası](https://www.rust-lang.org/), [resmi kitap](https://doc.rust-lang.org/book/).

---
[Önceki bölüm](../README.md) · [Sonraki bölüm](02-kurulum-ve-cargo.md)
