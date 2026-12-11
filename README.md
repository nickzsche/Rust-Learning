# Rust Learning — Türkçe Rust rehberi (2026)

Rust öğrenmeye nereden başlayacağını bilmiyorsan doğru yerdesin. Burada amaç anahtar kelimeleri ezberlemek değil, Rust'ın neden böyle tasarlandığını ve günlük bir projede hangi aracı ne zaman kullanacağını anlamak.

Hiç programlama bilmeyen biri ilk bölümlerden başlayabilir. Python veya C/C++ geçmişin varsa temel bölümler hızlı gelecektir; yine de ownership ve borrowing konularını atlama. Rust'ın farklılığı en çok orada ortaya çıkıyor.

**Dil edition'ı:** 2024. **Araç zinciri:** stable. 2026, rehberin hazırlanma yılıdır; Rust edition adı değildir.

## Nasıl çalışmalı?

Her Rust kod bloğunu ayrı bir Cargo projesinde dene. Birden fazla main fonksiyonu bulunan örnekleri tek dosyaya yapıştırma. `compile_fail` bilerek hata veren, `ignore` ayrı kurulum/dosya gerektiren, `no_run` dosya veya ağ gibi yan etkileri olan örnekleri gösterir. Alıştırmaları önce kendin çöz. Hata mesajı aldığında hemen clone eklemek yerine derleyicinin hangi sahiplik kuralını anlattığını araştır.

~~~bash
cargo new rust-pratik
cd rust-pratik
cargo run
~~~

## İçindekiler

### Temeller

1. [Rust neden var?](bolumler/01-rust-nedir.md)
2. [Kurulum, rustup ve Cargo](bolumler/02-kurulum-ve-cargo.md)
3. [Değişkenler, mut ve shadowing](bolumler/03-degiskenler-ve-sabitler.md)
4. [Veri tipleri ve dönüşümler](bolumler/04-veri-tipleri.md)
5. [Tuple, array ve slice](bolumler/05-tuple-array-ve-slice.md)
6. [Operatörler, if ve match](bolumler/06-operatorler-ve-kontrol-akisi.md)
7. [Döngüler](bolumler/07-donguler.md)
8. [Fonksiyonlar ve kapsam](bolumler/08-fonksiyonlar-ve-scope.md)

### Bellek ve veri modelleme

9. [Bellek, stack ve heap](bolumler/09-bellek-stack-heap.md)
10. [Ownership](bolumler/10-ownership.md)
11. [Borrowing ve referanslar](bolumler/11-borrowing-ve-referanslar.md)
12. [String ve Unicode](bolumler/12-string-ve-unicode.md)
13. [Struct ve metotlar](bolumler/13-struct-ve-method.md)
14. [Enum ve pattern matching](bolumler/14-enum-ve-pattern-matching.md)
15. [Option](bolumler/15-option.md)
16. [Result ve hata yönetimi](bolumler/16-result-ve-hata-yonetimi.md)
17. [Vec](bolumler/17-vektorler.md)
18. [HashMap ve HashSet](bolumler/18-hashmap-hashset.md)

### Soyutlama ve uygulama geliştirme

19. [Generics](bolumler/19-generics.md)
20. [Trait](bolumler/20-traitler.md)
21. [Lifetime](bolumler/21-lifetime.md)
22. [Closure](bolumler/22-closure.md)
23. [Iterator](bolumler/23-iteratorler.md)
24. [Modüller ve crate](bolumler/24-moduller-ve-crate.md)
25. [Cargo ve bağımlılıklar](bolumler/25-cargo-ve-bagimliliklar.md)
26. [Test ve dokümantasyon](bolumler/26-testler-ve-dokumantasyon.md)
27. [Dosya ve I/O](bolumler/27-dosya-islemleri-ve-io.md)
28. [CLI ve stdin](bolumler/28-cli-ve-stdin.md)

### Eşzamanlılık ve ileri Rust

29. [Akıllı işaretçiler](bolumler/29-akilli-isaretciler.md)
30. [Thread](bolumler/30-threadler.md)
31. [Arc, Mutex ve channel](bolumler/31-arc-mutex-ve-channel.md)
32. [Async/await ve Tokio](bolumler/32-async-await-ve-tokio.md)
33. [Makrolar](bolumler/33-makrolar.md)
34. [Unsafe Rust](bolumler/34-unsafe-rust.md)
35. [FFI ve C](bolumler/35-ffi-ve-c.md)
36. [İleri tür sistemi: associated type, const generics ve GAT](bolumler/36-ileri-tur-sistemi.md)
37. [Pin, Future ve düşük seviyeli async](bolumler/37-pin-ve-future.md)

### Gerçek projeler

38. [Serde ve JSON](bolumler/38-serde-ve-json.md)
39. [TCP, HTTP ve ağ programlama](bolumler/39-http-ve-ag.md)
40. [Axum ile ilk web API](bolumler/40-axum-web-api.md)
41. [SQLite ve veri tabanı mantığı](bolumler/41-sql-ve-veritabani.md)
42. [Performans, ölçüm ve optimizasyon](bolumler/42-performans-ve-profiling.md)
43. [WebAssembly, gömülü Rust ve oyun geliştirme](bolumler/43-ileri-ekosistem.md)
44. [Proje mimarisi, CI ve yayınlama](bolumler/44-proje-mimarisi-ve-yayin.md)
45. [Bitirme projeleri ve bundan sonra ne yapmalı?](bolumler/45-bitirme-projeleri.md)

## Ek materyal

- [Terimler sözlüğü](sozluk.md)
- [Sık karşılaşılan derleyici hataları](hatalar.md)
- [Çalıştırılabilir örnek proje](ornekler/gorev-cli/README.md)
- [Katkıda bulunma](CONTRIBUTING.md)

## Kaynaklar

[Rust Book](https://doc.rust-lang.org/book/) · [Standard Library](https://doc.rust-lang.org/std/) · [Edition Guide](https://doc.rust-lang.org/edition-guide/) · [Rust Reference](https://doc.rust-lang.org/reference/) · [Cargo Book](https://doc.rust-lang.org/cargo/) · [Rustonomicon](https://doc.rust-lang.org/nomicon/) · [Tokio](https://tokio.rs/tokio/tutorial)

Bu rehber bağımsız bir Türkçe eğitim çalışmasıdır; resmi Rust dokümantasyonu değildir. Örnekleri güncel stable Rust ile denemek ve hatalı gördüğün yerleri issue olarak bildirmek katkı sağlar.
