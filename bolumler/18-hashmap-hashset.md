# 18 — HashMap, HashSet ve diğer koleksiyonlar

[İçindekiler](../README.md)

HashMap anahtar-değer eşleşmesi tutar. HashSet benzersiz değerler kümesidir. Hash fonksiyonu, anahtarın verimli aranmasına yardımcı olur; sıranın ekleme sırası olacağı garanti edilmez.

~~~rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();
    stok.insert("kalem", 5);
    *stok.entry("kalem").or_insert(0) += 3;
    assert_eq!(stok.get("kalem"), Some(&8));
    assert_eq!(stok.get("defter"), None);
}
~~~

`entry` anahtar yoksa oluşturma, varsa güncelleme işini aynı arama üzerinden yapmaya yarar.

~~~rust
use std::collections::HashMap;
fn main() {
    let mut frekans = HashMap::new();
    for kelime in "rust hızlı rust güvenli".split_whitespace() {
        *frekans.entry(kelime).or_insert(0u32) += 1;
    }
    assert_eq!(frekans["rust"], 2);
}
~~~

~~~rust
use std::collections::{HashSet, VecDeque, BTreeMap};

fn main() {
    let a = HashSet::from([1, 2, 3]);
    let b = HashSet::from([2, 3, 4]);
    assert_eq!(a.intersection(&b).count(), 2);
    let mut kuyruk = VecDeque::from(["ilk", "ikinci"]);
    assert_eq!(kuyruk.pop_front(), Some("ilk"));
    let sirali = BTreeMap::from([("z", 1), ("a", 2)]);
    assert_eq!(sirali.keys().next(), Some(&"a"));
}
~~~

VecDeque iki uçtan verimli işlem sağlar. BTreeMap/BTreeSet anahtar sırası gereken işlerde kullanışlı. HashMap'in ortalama arama maliyeti sabite yakın, BTreeMap'in logaritmiktir; gerçek ölçüm veri ve donanıma bağlı.

Alıştırma: cümledeki benzersiz kelimeleri ve her kelimenin kaç kez geçtiğini hesapla.

---
[Önceki bölüm](17-vektorler.md) · [Sonraki bölüm](19-generics.md)
