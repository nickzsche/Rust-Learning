# 42 — Performans, ölçüm ve optimizasyon

[İçindekiler](../README.md)

Rust hızlı olabilir ama kötü algoritmayı otomatik olarak düzeltmez. Önce doğru sonuç, sonra ölçüm. Big-O, girdi boyutu büyürken çalışma maliyetinin nasıl değiştiğini ifade eder.

~~~rust
use std::collections::HashSet;
fn main() {
    let a = vec![1, 2, 3, 4];
    let b = vec![3, 4, 5, 6];
    let yavas: Vec<_> = a.iter().filter(|x| b.contains(x)).copied().collect();
    let kume: HashSet<_> = b.into_iter().collect();
    let hizli: Vec<_> = a.iter().filter(|x| kume.contains(x)).copied().collect();
    assert_eq!(yavas, hizli);
}
~~~

İlk yaklaşım O(n*m), ikincisi iyi hash davranışında beklenen O(n+m) zaman kullanır; ayrıca bellek maliyeti vardır. Küçük girdilerde HashSet hazırlamak daha pahalı bile olabilir.

~~~rust
use std::{hint::black_box, time::Instant};
fn main() {
    let basla = Instant::now();
    let veri = black_box(1..=100_000u64);
    let toplam = black_box(veri.sum::<u64>());
    println!("{toplam} / {:?}", basla.elapsed());
}
~~~

Bu basit bir zaman ölçümü, güvenilir benchmark değil. Derleyici optimizasyonları, CPU frekansı, önbellek ve arka plan yükü sonucu değiştirir.

~~~bash
cargo run --release
cargo add criterion --dev
~~~

Cargo.toml:

~~~toml
[[bench]]
name = "hesap"
harness = false
~~~

benches/hesap.rs:

~~~rust,ignore
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    c.bench_function("vektor toplami", |b| {
        let v: Vec<u64> = (0..10_000).collect();
        b.iter(|| black_box(&v).iter().copied().sum::<u64>())
    });
}
criterion_group!(benches, bench);
criterion_main!(benches);
~~~

~~~bash
cargo bench
~~~

Profiling (profilleme) zamanın ve belleğin nerede harcandığını gösterir. Linux perf, Windows profilleyicileri, flamegraph ve heap araçları seçeneklerdir. Gereksiz clone, tekrar tahsis, O(n²) döngü ve kilit çekişmesine bak; ölçmeden unsafe'e geçme.

Alıştırma: aynı metindeki kelime frekanslarını iki farklı algoritmayla hesapla, sonuç eşitliğini test et ve release performansını ölç.

---
[Önceki bölüm](41-sql-ve-veritabani.md) · [Sonraki bölüm](43-ileri-ekosistem.md)
