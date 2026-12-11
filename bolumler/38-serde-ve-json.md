# 38 — Serde ve JSON

[İçindekiler](../README.md)

Serialization (serileştirme), bellekteki veriyi dosya veya ağ için uygun biçime dönüştürmek. Deserialization bunun tersidir. JSON, insan tarafından okunabilen metinsel bir veri formatı; Serde ise Rust türleriyle farklı formatlar arasında dönüşüm yapmayı kolaylaştıran ekosistemdir.

~~~bash
cargo add serde --features derive
cargo add serde_json
~~~

~~~rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Kullanici {
    id: u64,
    ad: String,
    #[serde(default)]
    aktif: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let girdi = r#"{"id":7,"ad":"Ada"}"#;
    let kisi: Kullanici = serde_json::from_str(girdi)?;
    assert!(!kisi.aktif);
    let cikti = serde_json::to_string_pretty(&kisi)?;
    println!("{cikti}");
    assert_eq!(serde_json::from_str::<Kullanici>(&cikti)?, kisi);
    Ok(())
}
~~~

Raw string (`r#"..."#`), iç tırnakları kaçış karakteri olmadan yazmaya yarar. serde(default) eksik alan için varsayılan değer kullanır. Bu, geçersiz alanın otomatik düzeltilmesi anlamına gelmez.

~~~rust,ignore
fn main() -> Result<(), serde_json::Error> {
    let v: serde_json::Value = serde_json::from_str(r#"{"skor":12}"#)?;
    assert_eq!(v.get("skor").and_then(|x| x.as_i64()), Some(12));
    Ok(())
}
~~~

Şemayı biliyorsan struct tercih et; Value dinamik JSON için yararlı. Dış girdinin parse edilmesi, iş kurallarına uygun olduğu anlamına gelmez. Boyut sınırı ve alan doğrulaması ayrıca gerekir.

Alıştırma: görev listesi için id, baslik ve tamamlandi alanları tasarla. JSON'a yaz, tekrar oku, hatalı JSON'u Result ile ele al.

---
[Önceki bölüm](37-pin-ve-future.md) · [Sonraki bölüm](39-http-ve-ag.md)
