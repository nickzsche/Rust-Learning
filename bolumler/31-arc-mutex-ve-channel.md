# 31 — Arc, Mutex, atomics ve channel

[İçindekiler](../README.md)

İki thread aynı sayacı değiştirecekse yalnızca paylaşılmış sahiplik yetmez; erişimi de düzenlememiz gerekir.

~~~rust
use std::{sync::{Arc, Mutex}, thread};
fn main() {
    let sayac = Arc::new(Mutex::new(0u32));
    let mut isler = Vec::new();
    for _ in 0..4 {
        let sayac = Arc::clone(&sayac);
        isler.push(thread::spawn(move || {
            *sayac.lock().unwrap() += 1;
        }));
    }
    for is in isler { is.join().unwrap(); }
    assert_eq!(*sayac.lock().unwrap(), 4);
}
~~~

Arc atomik referans sayacı sağlar; içindeki veriyi kendiliğinden thread-safe yapmaz. Mutex karşılıklı dışlama sağlar. lock() guard döndürür, guard kapsamdan çıktığında kilit bırakılır. Poisoning, kilit tutulurken panic oluştuğunu bildirir.

~~~rust
use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::channel();
    let is = thread::spawn(move || {
        tx.send(String::from("hazır")).unwrap();
    });
    assert_eq!(rx.recv().unwrap(), "hazır");
    is.join().unwrap();
}
~~~

Channel (kanal), thread'ler arasında mesaj taşır. MPSC, multiple producer single consumer. Unbounded kanal üretici hızlıysa büyüyebilir; bounded sync_channel kapasiteyi sınırlar ve geri basınç (backpressure) sağlayabilir.

~~~rust
use std::{sync::atomic::{AtomicUsize, Ordering}, thread};
fn main() {
    let sayac = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| { sayac.fetch_add(1, Ordering::Relaxed); });
        }
    });
    assert_eq!(sayac.load(Ordering::Relaxed), 4);
}
~~~

Atomic işlemler belirli türlerde bölünmez güncelleme sağlar. Relaxed burada yalnızca sayaç için yeterli; başka veriyi yayımlamak için otomatik olarak yeterli değildir. Ordering bellek sıralamasını belirler, gerekçesini bilmeden atomics ile kilitleri taklit etme.

Deadlock (kilitlenme) iki iş birbirinin bırakamadığı kaynağı beklediğinde oluşabilir. Kilit kapsamını kısa tut, kilitleri tutarlı sırada al ve kilit altında bekleyen I/O yapma.

Alıştırma: üç üreticinin aynı alıcıya sayı gönderdiği bir sistem kur. Tüm göndericiler bırakılınca alıcının döngüsü bitsin.

---
[Önceki bölüm](30-threadler.md) · [Sonraki bölüm](32-async-await-ve-tokio.md)
