# 37 — Pin, Future ve düşük seviyeli async

[İçindekiler](../README.md)

Async fonksiyonlar derlendiğinde durum makinesine (state machine) dönüşür. Bir await noktasında devam etmek için gerekli değerler saklanır. Bazı future'lar kendi içlerine referans tutabileceğinden, poll edilmeye başlandıktan sonra adreslerinin değişmemesi gerekebilir.

Pin<P>, uygun şekilde oluşturulduğunda P'nin işaret ettiği !Unpin değerin taşınmamasını güvence altına alan API'dir. P'nin kendisi, örneğin Box, taşınabilir. Unpin türler için bu kısıt gerekmez.

~~~rust
use std::pin::Pin;
fn main() {
    let p = Box::pin(String::from("rust"));
    let r: Pin<&String> = p.as_ref();
    assert_eq!(r.get_ref(), "rust");
}
~~~

String Unpin'dir; bu örnek yalnızca API şeklini tanıtıyor. Asıl anlamı !Unpin durumunda ortaya çıkar.

~~~rust
use std::{future::Future, pin::Pin, task::{Context, Poll}};
struct Hazir;
impl Future for Hazir {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        Poll::Ready(42)
    }
}
async fn hesap() -> u32 {
    Hazir.await
}
fn main() {
    let _future = hesap(); // henüz poll edilmedi
}
~~~

Pending döndüren gerçek bir future, ilerleyebileceği zaman executor'ı uyandırmak için Context içindeki Waker'ı kullanır. Körlemesine poll döngüsü yazmak CPU tüketir. Pin'i unsafe ile elle projekte etmek yerine iyi bilinen yardımcıları (pin-project gibi) tercih et.

~~~rust
use std::{future::Future, pin::Pin};
fn gorev() -> Pin<Box<dyn Future<Output = u32> + Send>> {
    Box::pin(async { 7 })
}
fn main() {
    let _f = gorev();
}
~~~

Boxed future, farklı somut future türlerini aynı API altında saklayabilir; tahsis ve dynamic dispatch maliyeti olabilir.

Alıştırma: Tokio bölümündeki async görevlerden birini boxed future döndüren fonksiyona çevir. Ne zaman buna ihtiyacın olduğunu açıklamaya çalış.

---
[Önceki bölüm](36-ileri-tur-sistemi.md) · [Sonraki bölüm](38-serde-ve-json.md)
