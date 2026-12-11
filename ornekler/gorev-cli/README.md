# Görev CLI

Standart kütüphane ile küçük bir görev listesi. Harici bağımlılık yok.

```bash
cd ornekler/gorev-cli
cargo run -- ekle Rust öğren
cargo run -- liste
cargo run -- sil 1
cargo test
```

Kayıtlar çalışma dizinindeki gorevler.txt dosyasında saklanır. Bu eğitim örneği eşzamanlı süreçlere, atomik yazmaya veya kalıcı görev ID'lerine sahip değildir; gerçek uygulamada bunları ayrıca tasarla. Bir sonraki adım olarak Result hata türlerini özelleştir ve SQLite depolama ekle.
