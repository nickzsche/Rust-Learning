# 05 — Tuple, array ve slice

[İçindekiler](../README.md)

Tuple farklı türde birden çok değeri birlikte saklar. Array (dizi) aynı türde sabit sayıda eleman taşır. Slice (dilim), bellekte ardışık elemanların bir bölümüne bakar; kendi başına bu elemanların sahibi değildir.

~~~rust
fn main() {
    let konum = (39.9_f64, 32.8_f64);
    let (enlem, boylam) = konum;
    println!("{enlem}, {boylam}");
    println!("{}", konum.0);
}
~~~

Tuple destructuring, bileşenleri isimlerle ayırmaktır.

~~~rust
fn main() {
    let notlar: [u32; 4] = [70, 80, 90, 100];
    let ilk_iki: &[u32] = &notlar[..2];
    assert_eq!(ilk_iki, &[70, 80]);
    assert_eq!(notlar.get(10), None);
    println!("{:?}", [0u8; 8]);
}
~~~

`[T; N]` sabit uzunluklu array türü, `&[T]` ödünç alınan slice. `[..2]` bitişi dahil etmez. `notlar[10]` sınır dışına çıkarsa panic verir; `get` ise Option döndürür.

~~~rust
fn ortalama(degerler: &[f64]) -> Option<f64> {
    if degerler.is_empty() {
        return None;
    }
    Some(degerler.iter().sum::<f64>() / degerler.len() as f64)
}

fn main() {
    assert_eq!(ortalama(&[2.0, 4.0]), Some(3.0));
    assert_eq!(ortalama(&[]), None);
}
~~~

Fonksiyonun array boyutundan bağımsız çalışması için slice alması yeterli. Option ve iterator konularına ileride döneceğiz.

Alıştırma: dört ürün fiyatı tut, ilk iki ürünü dilimle, toplamlarını hesapla.

---
[Önceki bölüm](04-veri-tipleri.md) · [Sonraki bölüm](06-operatorler-ve-kontrol-akisi.md)
