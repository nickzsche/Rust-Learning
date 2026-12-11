# 32 — Async/await, Future ve Tokio

[İçindekiler](../README.md)

Bir ağ isteğinin sonucunu beklerken CPU'nun boşta kalması normal. Async Rust, bu bekleme sırasında başka görevlerin ilerlemesine izin verir. Async otomatik olarak paralellik veya daha hızlı CPU hesabı anlamına gelmez.

`Future`, henüz tamamlanmamış bir hesaplamayı temsil eder. async fn çağrısı future üretir. Executor (yürütücü) future'ı poll eder, hazır değilse waker ile daha sonra uyandırılmasını bekler. Runtime yürütücünün yanında zamanlayıcı ve I/O altyapısı sunabilir.

~~~bash
cargo add tokio --features macros,rt-multi-thread,time
~~~

~~~rust,ignore
use std::time::Duration;

async fn is(id: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    id * 2
}
#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(is(1), is(2));
    assert_eq!((a, b), (2, 4));
}
~~~

join!, iki future'ı aynı task içinde eşzamanlı ilerletir. CPU'yu bloke eden bir iş bu task'ın diğer kollarını da geciktirebilir.

~~~rust,ignore
#[tokio::main]
async fn main() {
    let veri = String::from("rapor");
    let gorev = tokio::spawn(async move { veri.len() });
    assert_eq!(gorev.await.unwrap(), 5);
}
~~~

spawn görev başlatır; çoğu kullanımda future'ın Send + 'static olması gerekir. `.await` tamamlanmaya kadar task'ın askıya alınabileceği noktadır. Bekleme sırasında std::sync::Mutex guard'ı tutmak tehlikeli olabilir.

~~~rust,ignore
use std::time::Duration;
#[tokio::main]
async fn main() {
    let sonuc = tokio::time::timeout(
        Duration::from_millis(10),
        tokio::time::sleep(Duration::from_secs(1))
    ).await;
    assert!(sonuc.is_err());
    let toplam = tokio::task::spawn_blocking(|| (1..=100).sum::<i32>())
        .await.unwrap();
    assert_eq!(toplam, 5050);
}
~~~

Timeout beklenen future'ı bırakabilir; dış dünyada başlamış yan etkileri otomatik geri almaz. spawn_blocking'e aktarılan başlamış işin iptali de her zaman mümkün değildir. Uzun CPU yükünde Rayon veya özel iş havuzu daha uygun olabilir.

Alıştırma: üç bağımsız bekleme görevi yaz; ardışık await ve join! sürelerini Instant ile ölç. [Tokio tutorial](https://tokio.rs/tokio/tutorial).

---
[Önceki bölüm](31-arc-mutex-ve-channel.md) · [Sonraki bölüm](33-makrolar.md)
