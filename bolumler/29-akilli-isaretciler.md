# 29 — Box, Rc, RefCell ve Drop

[İçindekiler](../README.md)

Normal referans, bir veriye sahip değildir. Smart pointer (akıllı işaretçi), referansa benzer erişimin yanında sahiplik, sayaç veya dinamik borrow kontrolü sunan tiptir.

~~~rust
enum Liste {
    Eleman(i32, Box<Liste>),
    Son,
}
fn toplam(l: &Liste) -> i32 {
    match l {
        Liste::Eleman(n, kalan) => n + toplam(kalan),
        Liste::Son => 0,
    }
}
fn main() {
    let l = Liste::Eleman(4, Box::new(Liste::Eleman(5, Box::new(Liste::Son))));
    assert_eq!(toplam(&l), 9);
}
~~~

Box olmasaydı Liste'nin boyutu kendi boyutuna bağlı olurdu. Box sabit boyutlu bir dolaylı erişim sağlar.

~~~rust
use std::rc::Rc;
fn main() {
    let a = Rc::new(String::from("ortak"));
    let b = Rc::clone(&a);
    assert_eq!(Rc::strong_count(&a), 2);
    drop(b);
    assert_eq!(Rc::strong_count(&a), 1);
}
~~~

Rc (reference counting) aynı verinin sahipliğini tek thread içinde paylaşır. Döngüsel güçlü referanslar belleğin temizlenmemesine yol açabilir; üst bağlantılarda Weak kullanmayı düşün.

~~~rust
use std::{cell::RefCell, rc::Rc};
fn main() {
    let a = Rc::new(RefCell::new(vec![1]));
    let b = Rc::clone(&a);
    b.borrow_mut().push(2);
    assert_eq!(*a.borrow(), vec![1, 2]);
}
~~~

RefCell, borrow kurallarını çalışma zamanında kontrol eder. Çakışan borrow/borrow_mut çağrıları panic verebilir; try_borrow_mut ile sonucu kontrol et. İç değiştirilebilirlik (interior mutability) bu türlerin sağladığı bir desendir.

~~~rust
struct Kaynak;
impl Drop for Kaynak {
    fn drop(&mut self) { println!("Kaynak bırakıldı"); }
}
fn main() {
    let k = Kaynak;
    drop(k);
}
~~~

Drop, kaynak temizliğini özelleştirir. std::mem::drop sahipliği alarak erken bırakır. Drop'un her durumda çalışacağı garanti değildir (abort veya process::exit gibi).

Alıştırma: tek thread içinde paylaşılan sayaç yap. Sonra bir mutable borrow açıkken ikinci borrow iste ve try_borrow ile sonucu incele.

---
[Önceki bölüm](28-cli-ve-stdin.md) · [Sonraki bölüm](30-threadler.md)
