# 08 — Fonksiyonlar ve kapsam

[İçindekiler](../README.md)

Fonksiyon (function) bir işi isimlendirmemizi sağlar. Parametre aldığı değer, dönüş türü ürettiği değerdir.

~~~rust
fn kare(n: i32) -> i32 {
    n * n
}

fn alan(en: f64, boy: f64) -> f64 {
    en * boy
}

fn main() {
    assert_eq!(kare(7), 49);
    println!("{}", alan(2.0, 4.5));
}
~~~

Son satırda noktalı virgül yoksa değer dönebilir. Statement bir işlem bildirir, expression bir değer üretir. `return` erken çıkış için de kullanılabilir.

~~~rust
fn bol(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;
    }
    Some(a / b)
}

fn main() {
    assert_eq!(bol(10.0, 2.0), Some(5.0));
    assert_eq!(bol(1.0, 0.0), None);
}
~~~

## Scope (kapsam)

~~~rust
fn main() {
    let toplam = {
        let a = 12;
        let b = 8;
        a + b
    };
    println!("{toplam}");
    // a ve b burada artık erişilebilir değil.
}
~~~

Kapsam bir ismin nerede kullanılabileceğini belirler. Rust'ta fonksiyon parametrelerinin türlerini açıkça yazmak zorundayız. Fonksiyonlarda varsayılan parametre ve geleneksel overload yoktur; alternatif olarak farklı isimler, builder veya trait kullanılabilir.

Alıştırma: kilometreyi mile çeviren ve negatif uzaklığı reddeden fonksiyon yaz.

---
[Önceki bölüm](07-donguler.md) · [Sonraki bölüm](09-bellek-stack-heap.md)
