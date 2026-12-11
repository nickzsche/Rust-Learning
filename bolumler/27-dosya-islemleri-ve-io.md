# 27 — Dosya, dizin ve I/O

[İçindekiler](../README.md)

I/O (input/output), programın dış dünyayla veri alışverişidir. Rust standart kütüphanesindeki fs, io ve path modülleri günlük işler için yeterli.

~~~rust,no_run
use std::{fs, io};
fn main() -> io::Result<()> {
    fs::write("notlar.txt", "Rust\nCargo\n")?;
    let icerik = fs::read_to_string("notlar.txt")?;
    println!("{icerik}");
    Ok(())
}
~~~

`write` mevcut dosyanın içeriğini değiştirir. `read_to_string` tüm dosyayı belleğe alır ve geçerli UTF-8 bekler; ham bayt gerekiyorsa fs::read.

~~~rust,no_run
use std::{fs::File, io::{self, BufRead, BufReader}};
fn main() -> io::Result<()> {
    let dosya = File::open("notlar.txt")?;
    let okuyucu = BufReader::new(dosya);
    for satir in okuyucu.lines() {
        println!("{}", satir?);
    }
    Ok(())
}
~~~

Buffer (tampon) küçük okumaları toplu hale getirir. lines() her satırda Result verir; hatayı atlamadan ele al.

~~~rust,no_run
use std::{fs::OpenOptions, io::{self, Write}, path::PathBuf};
fn main() -> io::Result<()> {
    let yol = PathBuf::from("logs").join("app.log");
    std::fs::create_dir_all(yol.parent().unwrap())?;
    let mut dosya = OpenOptions::new().create(true).append(true).open(yol)?;
    writeln!(dosya, "Uygulama başladı")?;
    dosya.flush()?;
    Ok(())
}
~~~

Path ve PathBuf işletim sistemine uygun yollarla çalışır. Kullanıcıdan gelen dosya yolunu güvenilir bir temel dizinle doğrulamadan kullanma; path traversal ile istenmeyen dosyalara erişilebilir. flush, diske fiziksel kalıcılık garantisi değildir; gereken yerde sync_all ve uygun atomik yazma stratejisi düşün.

Alıştırma: metin dosyasını satır satır okuyup boş olmayan satırları sayan araç yaz.

---
[Önceki bölüm](26-testler-ve-dokumantasyon.md) · [Sonraki bölüm](28-cli-ve-stdin.md)
