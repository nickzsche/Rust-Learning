# 39 — TCP, HTTP ve ağ programlama

[İçindekiler](../README.md)

TCP, sıralı bir bayt akışı sağlar; mesaj sınırlarını kendiliğinden korumaz. HTTP, istek ve yanıtları tanımlayan bir uygulama protokolüdür. HTTPS, HTTP iletişimini TLS ile korur.

~~~rust,no_run
use std::{io::{self, Read, Write}, net::TcpListener, time::Duration};
fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    for gelen in listener.incoming() {
        let mut akis = gelen?;
        akis.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut veri = [0u8; 1024];
        match akis.read(&mut veri) {
            Ok(n) if n > 0 => akis.write_all(&veri[..n])?,
            Ok(_) => {},
            Err(e) => eprintln!("Okuma: {e}"),
        }
    }
    Ok(())
}
~~~

Bu yerel echo sunucusu her bağlantıdan en fazla bir parça okur ve geri yollar. Tam bir protokol veya üretim sunucusu değil. Bir read çağrısının bütün mesajı döndüreceğini sanma; length prefix, delimiter veya başka framing kuralları gerekir.

HTTP istemcisi için reqwest:

~~~bash
cargo add reqwest --features blocking
~~~

~~~rust,ignore
use std::time::Duration;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let istemci = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    let yanit = istemci.get("https://example.com")
        .send()?.error_for_status()?;
    println!("HTTP {}", yanit.status());
    Ok(())
}
~~~

Timeout, TLS doğrulaması, durum kodu ve yanıt boyutu önemli. Üretimde sınırsız response body okuma, bilinmeyen URL'lere kontrolsüz istek atma veya sertifika doğrulamasını kapatma.

Alıştırma: bir HTTP adresine GET atan ve durum kodunu yazdıran CLI geliştir. Ağ hatasını ve 404 yanıtını ayrı şekilde ele al.

---
[Önceki bölüm](38-serde-ve-json.md) · [Sonraki bölüm](40-axum-web-api.md)
