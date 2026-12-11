# 41 — SQLite ve veri tabanı mantığı

[İçindekiler](../README.md)

Bir Vec içindeki kayıtlar program kapanınca kaybolur. Veritabanı kalıcı depolama, sorgu ve işlem (transaction) desteği verir. SQLite, tek dosyalı uygulamalar için güzel bir başlangıç.

~~~bash
cargo add rusqlite --features bundled
~~~

~~~rust,ignore
use rusqlite::{Connection, params};
fn main() -> rusqlite::Result<()> {
    let mut db = Connection::open_in_memory()?;
    db.execute_batch("CREATE TABLE tasks (
        id INTEGER PRIMARY KEY,
        title TEXT NOT NULL
    );")?;
    let tx = db.transaction()?;
    tx.execute("INSERT INTO tasks(title) VALUES (?1)", params!["Rust öğren"])?;
    tx.commit()?;

    let mut sorgu = db.prepare("SELECT id, title FROM tasks ORDER BY id")?;
    let kayitlar = sorgu.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    for kayit in kayitlar {
        println!("{:?}", kayit?);
    }
    Ok(())
}
~~~

open_in_memory test için kullanışlıdır, dosyaya kaydetmez. Connection::open("tasks.db") kalıcı SQLite dosyası açar. Transaction, bir grup işlemi birlikte başarıyla tamamlamak veya geri almak için kullanılır. Parametreli sorgu, kullanıcı girdisini SQL metnine doğrudan eklemeyerek injection riskini azaltır.

~~~rust,ignore
use rusqlite::{Connection, OptionalExtension};
fn baslik_bul(db: &Connection, id: i64) -> rusqlite::Result<Option<String>> {
    db.query_row("SELECT title FROM tasks WHERE id = ?1", [id], |r| r.get(0))
        .optional()
}
~~~

optional, kayıt bulunamama durumunu None yapar; gerçek veri tabanı hatasını gizlemez. Async sunucuda blocking SQLite çağrılarını async executor üzerinde uzun süre çalıştırma; uygun blocking havuzu veya async destekli SQLx gibi bir yaklaşım seç.

Alıştırma: görev ekle, listele, sil ve tamamlandı olarak işaretle. SQL sorgularını parametreli yaz. Dosya kalıcılığını ve işlem geri almayı test et.

---
[Önceki bölüm](40-axum-web-api.md) · [Sonraki bölüm](42-performans-ve-profiling.md)
