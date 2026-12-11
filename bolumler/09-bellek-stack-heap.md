# 09 — Bellek, stack ve heap

[İçindekiler](../README.md)

Ownership'i anlamadan önce bellek resmini kuralım. Stack (yığın), çağrı çerçeveleri ve boyutu bilinen birçok yerel değer için hızlı bir çalışma alanıdır. Heap, çalışma sırasında dinamik boyutlu verilerin ayrılabildiği alandır. Derleyici optimizasyonları fiziksel yerleşimi değiştirebilir; her yerel değişkenin mutlaka stack'te tutulduğunu varsayma.

~~~rust
fn main() {
    let x = 42i32;
    let kutu = Box::new(42i32);
    println!("{}", x);
    println!("{}", *kutu);
    println!("i32: {} bayt", std::mem::size_of::<i32>());
}
~~~

`Box<T>` heap'teki T değerine sahip olan akıllı işaretçidir. `*` dereference (işaret edilen değere erişim). i32 dört bayttır; Box'un kendisinin boyutu mimariye bağlıdır.

~~~rust
fn main() {
    let mut metin = String::from("merhaba");
    println!("len={}, capacity={}", metin.len(), metin.capacity());
    metin.push_str(" dünya");
    println!("len={}, capacity={}", metin.len(), metin.capacity());
}
~~~

String'in bir buffer'ı (tamponu) vardır. length mevcut bayt sayısı, capacity yeniden ayırma olmadan tutulabilecek bayt sayısı. Büyüme stratejisine güvenme.

## Neden bu kadar önemli?

C'deki free çağrısını iki kere yapmak veya boşaltılmış bellekten okumak çok tehlikelidir. Rust safe kodda sahipliği izleyip nesne kapsamdan çıkarken Drop ile kaynakları temizler. RAII, kaynak ömrünün nesne ömrüne bağlanmasıdır. GC yok demek hiç tahsis yok demek değildir.

Alıştırma: size_of ile u8, u64 ve [u8; 32] boyutlarını karşılaştır. String'in kapasitesi doldukça neler olduğuna bak.

---
[Önceki bölüm](08-fonksiyonlar-ve-scope.md) · [Sonraki bölüm](10-ownership.md)
