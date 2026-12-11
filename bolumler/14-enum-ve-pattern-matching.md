# 14 — Enum ve pattern matching

[İçindekiler](../README.md)

Enum (enumeration), bir değerin olası biçimlerini tarif eder. Rust enum'ları sadece isim listesi değil; her variant (varyant) farklı veri de taşıyabilir.

~~~rust
enum Siparis {
    Bekliyor,
    Hazirlaniyor { dakika: u32 },
    Kargoda(String),
}

fn mesaj(s: &Siparis) -> String {
    match s {
        Siparis::Bekliyor => "Sırada".into(),
        Siparis::Hazirlaniyor { dakika } => format!("{dakika} dk"),
        Siparis::Kargoda(kod) => format!("Takip: {kod}"),
    }
}
fn main() {
    assert_eq!(mesaj(&Siparis::Bekliyor), "Sırada");
    println!("{}", mesaj(&Siparis::Hazirlaniyor { dakika: 5 }));
    println!("{}", mesaj(&Siparis::Kargoda("ABC123".into())));
}
~~~

Düşünsene: sipariş hem bekliyor hem kargoda olamaz. Enum bu kuralı tür sistemine taşır. Yeni durum eklersen eksik match'leri derleyici gösterir.

~~~rust
fn main() {
    let konum = (3, 0);
    match konum {
        (0, 0) => println!("merkez"),
        (x, 0) => println!("x ekseni: {x}"),
        (_, y) => println!("y: {y}"),
    }
    let Some(n) = Some(7) else {
        return;
    };
    println!("{n}");
}
~~~

Pattern matching, verinin yapısını açarak bağlama yapar. `let ... else` başarısız desen durumunda mevcut akıştan çıkmalı.

~~~rust
fn main() {
    let mut deger = Some(10);
    if let Some(n) = deger.take() {
        println!("{n}");
    }
    assert!(deger.is_none());
}
~~~

`if let` tek durumla ilgilendiğinde match'i kısaltır. `while let` desen eşleşmeye devam ettiği sürece döngü çalıştırır.

Alıştırma: bir oyun karakterinin Canli, Yarali { can }, Olu durumlarını enum olarak modelle.

---
[Önceki bölüm](13-struct-ve-method.md) · [Sonraki bölüm](15-option.md)
