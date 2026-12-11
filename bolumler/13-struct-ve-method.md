# 13 — Struct ve metotlar

[İçindekiler](../README.md)

Bir kullanıcıyı üç bağımsız değişkenle taşımak yerine ilgili alanları tek tipte birleştir. Struct (yapı) buna yarar.

~~~rust
#[derive(Debug)]
struct Kullanici {
    ad: String,
    yas: u8,
    aktif: bool,
}

fn main() {
    let mut kisi = Kullanici {
        ad: "Ada".into(),
        yas: 25,
        aktif: true,
    };
    kisi.aktif = false;
    println!("{}: {}", kisi.ad, kisi.yas);
    println!("{kisi:#?}");
}
~~~

`derive` attribute (öznitelik), burada Debug trait'i için otomatik kod üretiyor. `:#?` okunaklı Debug gösterimidir.

~~~rust
struct Dikdortgen {
    en: u32,
    boy: u32,
}

impl Dikdortgen {
    fn new(en: u32, boy: u32) -> Self {
        Self { en, boy }
    }
    fn alan(&self) -> u64 {
        u64::from(self.en) * u64::from(self.boy)
    }
    fn genislet(&mut self, en: u32) {
        self.en = en;
    }
}

fn main() {
    let mut d = Dikdortgen::new(3, 4);
    assert_eq!(d.alan(), 12);
    d.genislet(5);
    assert_eq!(d.alan(), 20);
}
~~~

`impl` implementation bloğu. `Self` mevcut tür, `self` mevcut nesne. `&self` okur, `&mut self` değiştirebilir, `self` sahipliği alır. new özel bir anahtar kelime değil, yaygın isimlendirmedir.

~~~rust
struct Metre(f64);
struct Kilometre(f64);

fn kilometreye(m: Metre) -> Kilometre {
    Kilometre(m.0 / 1000.0)
}
fn main() {
    assert_eq!(kilometreye(Metre(2500.0)).0, 2.5);
}
~~~

Tuple struct ile birbirine yanlışlıkla karışabilecek sayıları farklı türler haline getirdik (newtype pattern).

Alıştırma: bakiye ve para yatırma metodu olan Hesap struct'ı yaz. Negatif tutarı veya taşmayı nasıl önleyeceğini düşün.

---
[Önceki bölüm](12-string-ve-unicode.md) · [Sonraki bölüm](14-enum-ve-pattern-matching.md)
