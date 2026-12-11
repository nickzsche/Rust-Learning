# 30 — Thread, concurrency ve parallelism

[İçindekiler](../README.md)

Concurrency (eşzamanlılık), birden fazla işin ilerlemesini yönetmek; parallelism (paralellik), işlerin fiziksel olarak aynı anda yürütülmesidir. Birden fazla thread, CPU işini paralelleştirebilir ama hız garantisi yoktur.

~~~rust
use std::thread;
fn main() {
    let is = thread::spawn(|| {
        (1..=100).sum::<u32>()
    });
    let toplam = is.join().expect("thread panic");
    assert_eq!(toplam, 5050);
}
~~~

spawn yeni işletim sistemi thread'i başlatır. JoinHandle::join bitmesini bekler ve panic durumunu Result ile bildirir.

~~~rust
use std::thread;
fn main() {
    let v = vec![1, 2, 3];
    let sonuc = thread::spawn(move || v.iter().sum::<i32>())
        .join().unwrap();
    assert_eq!(sonuc, 6);
}
~~~

move closure, thread'e verinin sahipliğini taşır. Normal spawn edilen thread, çağıran fonksiyondan daha uzun yaşayabilir; kısa ömürlü referanslar bu yüzden uygun değildir.

~~~rust
use std::thread;
fn main() {
    let sayilar = [1, 2, 3, 4];
    let toplam = thread::scope(|s| {
        let sol = s.spawn(|| sayilar[..2].iter().sum::<i32>());
        let sag = s.spawn(|| sayilar[2..].iter().sum::<i32>());
        sol.join().unwrap() + sag.join().unwrap()
    });
    assert_eq!(toplam, 10);
}
~~~

Scoped threads, kapsam bitmeden tüm thread'lerin tamamlanmasını sağlar; böylece geçerli yerel referansları ödünç alabilir. `Send` türün thread'ler arasında taşınabilmesi, `Sync` &T'nin thread'ler arasında paylaşılabilmesi anlamına gelir.

Alıştırma: büyük bir diziyi iki parçaya ayırıp ayrı thread'lerde toplamını al. Tek thread ile aynı çıktıyı verdiğini test et.

---
[Önceki bölüm](29-akilli-isaretciler.md) · [Sonraki bölüm](31-arc-mutex-ve-channel.md)
