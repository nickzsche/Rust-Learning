# 07 — loop, while ve for

[İçindekiler](../README.md)

Üç döngünün farkı kullanım niyetidir. Ne zaman biteceği içeride belli olacaksa loop; koşul doğru kaldığı sürece while; bir koleksiyonu dolaşmak için for.

~~~rust
fn main() {
    let mut hak = 3;
    while hak > 0 {
        println!("Kalan hak: {hak}");
        hak -= 1;
    }
    for i in 1..=3 {
        println!("Tur {i}");
    }
}
~~~

~~~rust
fn main() {
    let mut sayac = 0;
    let sonuc = loop {
        sayac += 1;
        if sayac == 5 {
            break sayac * 2;
        }
    };
    assert_eq!(sonuc, 10);
}
~~~

`break` döngüden çıkar; loop'a değer de döndürebilir. `continue` o turu atlar.

~~~rust
fn main() {
    let sayilar = [1, 2, 3, 4, 5];
    for (indeks, sayi) in sayilar.iter().enumerate() {
        if sayi % 2 != 0 {
            continue;
        }
        println!("{indeks}: {sayi}");
    }
    'dis: for x in 0..3 {
        for y in 0..3 {
            if x + y == 2 {
                break 'dis;
            }
        }
    }
}
~~~

Etiket (label) iç içe döngülerde hangi döngüden çıkacağını belirtir. Çok kullanmaya gerek yok ama gördüğünde tanı.

Alıştırma: 1–100 arasındaki üçün ve beşin katlarını ayrı ayrı yazdır. Sonra klasik FizzBuzz yap.

---
[Önceki bölüm](06-operatorler-ve-kontrol-akisi.md) · [Sonraki bölüm](08-fonksiyonlar-ve-scope.md)
