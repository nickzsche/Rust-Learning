# 17 — Vec ve dinamik listeler

[İçindekiler](../README.md)

Array sabit uzunlukluydu. `Vec<T>` büyüyüp küçülebilen, aynı türden elemanları ardışık tutan sahipli bir koleksiyon.

~~~rust
fn main() {
    let mut notlar = vec![75, 80, 92];
    notlar.push(100);
    assert_eq!(notlar.pop(), Some(100));
    assert_eq!(notlar.get(0), Some(&75));
    assert_eq!(notlar.get(99), None);
}
~~~

`push` sona ekler, `pop` son elemanı alır. `remove(i)` aradaki elemanı kaldırıp sonrakileri kaydırır; sıra önemli değilse swap_remove daha uygun olabilir.

~~~rust
fn main() {
    let mut v = vec![9, 2, 2, 4];
    v.sort_unstable();
    v.dedup();
    assert_eq!(v, [2, 4, 9]);
    v.retain(|n| *n > 2);
    assert_eq!(v, [4, 9]);
}
~~~

`dedup` yalnızca bitişik eşit elemanları siler, bu yüzden önce sıraladık. `retain` koşula uyanları tutar.

~~~rust
fn main() {
    let mut v = Vec::with_capacity(10);
    v.extend([1, 2, 3]);
    for x in &mut v {
        *x *= 2;
    }
    assert_eq!(v, [2, 4, 6]);
    let toplam: i32 = v.into_iter().sum();
    assert_eq!(toplam, 12);
}
~~~

Vec'i büyütmek yeniden bellek ayırmaya neden olabilir. İç referansları tutarken push yapmaya çalışırsan borrow checker buna engel olur. `into_iter` Vec'i tüketir.

Alıştırma: bir sepet listesi yap; negatif fiyatları sil, toplamını bul, en pahalı ürünü belirle.

---
[Önceki bölüm](16-result-ve-hata-yonetimi.md) · [Sonraki bölüm](18-hashmap-hashset.md)
