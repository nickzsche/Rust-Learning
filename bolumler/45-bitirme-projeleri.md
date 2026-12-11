# 45 — Bitirme projeleri ve bundan sonra ne yapmalı?

[İçindekiler](../README.md)

Bir dili gerçekten öğrenmek için sadece örnekleri okumak yetmiyor. Bu noktada üç projeyi kendi başına yazabilecek durumdasın. Her birinde önce çalışır en küçük sürümü yap, sonra iyileştir.

## Proje 1: grep benzeri CLI

Girdi: dosya yolu ve kelime. Çıktı: eşleşen satır numaraları. Önce yalnızca std kullan. Daha sonra ignore-case ve birden fazla dosya desteği ekle.

~~~rust
fn ara<'a>(metin: &'a str, sorgu: &str) -> Vec<(usize, &'a str)> {
    metin.lines().enumerate()
        .filter(|(_, satir)| satir.contains(sorgu))
        .map(|(i, satir)| (i + 1, satir))
        .collect()
}
fn main() {
    assert_eq!(ara("rust\npython\nrust cargo", "rust"), [(1, "rust"), (3, "rust cargo")]);
}
~~~

Bu fonksiyon aramanın çekirdeği. Dosya okuma, kullanıcı argümanı ve hata yönetimini kendin ekle.

## Proje 2: Görev yöneticisi

Görev ekleme, listeleme, tamamlama ve silme. Önce Vec, sonra JSON, ardından SQLite. UI değişse bile iş kuralları değişmesin.

~~~rust
#[derive(Debug, PartialEq)]
enum Durum { Acik, Tamam }
struct Gorev { id: u64, durum: Durum }
fn tamamla(gorevler: &mut [Gorev], id: u64) -> bool {
    if let Some(g) = gorevler.iter_mut().find(|g| g.id == id) {
        g.durum = Durum::Tamam;
        true
    } else {
        false
    }
}
fn main() {
    let mut g = [Gorev { id: 1, durum: Durum::Acik }];
    assert!(tamamla(&mut g, 1));
    assert_eq!(g[0].durum, Durum::Tamam);
    assert!(!tamamla(&mut g, 2));
}
~~~

Başarı ölçütleri: yanlış ID programı çökertmez, kayıtlar yeniden başlatınca kaybolmaz, hatalı dosya anlaşılır hata üretir.

## Proje 3: HTTP API

Axum ve SQLite ile görev yönetimini HTTP'ye aç. GET, POST, PATCH, DELETE rotaları; doğru HTTP durum kodları; istek doğrulaması; testler. Ardından istemci ve sunucu arasında ağ hatalarını deneyerek çöz.

Bitirince kendine şu soruları sor: Neden String yerine &str aldım? Neden clone kullandım? Bu hata neden Result? Hangi iş async, hangisi CPU-bound? Bu testi gerçekten ne koruyor?

Bir sonraki adım [Rust By Example](https://doc.rust-lang.org/rust-by-example/), [Rustlings](https://github.com/rust-lang/rustlings) ve [Rust Reference](https://doc.rust-lang.org/reference/). Bir dile tamamen hâkim olmak son bölümü okumakla değil, farklı projelerde kararlarının sonuçlarını görmekle olur.

---
[Önceki bölüm](44-proje-mimarisi-ve-yayin.md) · [İçindekiler](../README.md)
