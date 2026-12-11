# 16 — Result, panic ve hata yönetimi

[İçindekiler](../README.md)

Bir dosyanın bulunmaması, hatalı kullanıcı girdisi veya başarısız ağ isteği programın çökmesini gerektirmez. `Result<T, E>` başarıda Ok(T), hatada Err(E) taşır.

~~~rust
use std::num::ParseIntError;

fn puan(girdi: &str) -> Result<i32, ParseIntError> {
    let sayi = girdi.trim().parse::<i32>()?;
    Ok(sayi)
}

fn main() {
    match puan(" 42 ") {
        Ok(n) => println!("{n}"),
        Err(e) => eprintln!("Geçersiz sayı: {e}"),
    }
    assert!(puan("abc").is_err());
}
~~~

`?` Ok içindeki değeri çıkarır; Err ise hatayı uyumlu dönüş türüne çevirip erken döner.

~~~rust
use std::{fs, io};

fn ayar_oku(yol: &str) -> io::Result<String> {
    let metin = fs::read_to_string(yol)?;
    Ok(metin.trim().to_owned())
}

fn main() {
    match ayar_oku("ayar.txt") {
        Ok(s) => println!("{s}"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("Ayar dosyası bulunamadı");
        }
        Err(e) => eprintln!("{e}"),
    }
}
~~~

`panic!` beklenmeyen bir invariant ihlali için kullanılabilir; yapılandırmaya göre stack unwind veya abort olur. Kullanıcı girdisini unwrap etmek kötü alışkanlık. Testlerde expect ve unwrap kullanımı ise çoğu zaman uygundur.

~~~rust
use std::{error::Error, fmt};

#[derive(Debug)]
struct GecersizPuan;

impl fmt::Display for GecersizPuan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Puan 0 ile 100 arasında olmalı")
    }
}
impl Error for GecersizPuan {}

fn kontrol(n: i32) -> Result<u8, GecersizPuan> {
    if (0..=100).contains(&n) { Ok(n as u8) } else { Err(GecersizPuan) }
}

fn main() {
    assert!(kontrol(101).is_err());
}
~~~

Kütüphanelerde typed error (özel hata türü) yararlıdır; uygulamalarda farklı hataları birleştirmek için Box<dyn Error>, anyhow; kütüphane hata tiplerinde thiserror kullanılabilir. Hatanın kaynağını kaybetme.

Alıştırma: kullanıcıdan alınan iki tamsayıyı parse edip sıfıra bölmeyi özel hatayla engelle.

---
[Önceki bölüm](15-option.md) · [Sonraki bölüm](17-vektorler.md)
