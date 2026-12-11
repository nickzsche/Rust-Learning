# 43 — WebAssembly, gömülü Rust ve oyun geliştirme

[İçindekiler](../README.md)

Artık Rust'ın temellerini biliyorsun. Hangi alana gideceğin, öğrenmen gereken araçları belirler.

## WebAssembly

Wasm, farklı ortamlarda çalıştırılabilen taşınabilir bir komut formatıdır. Tarayıcı entegrasyonunda wasm-bindgen, JavaScript ve Rust arasındaki sınırı kolaylaştırır.

~~~bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown
~~~

~~~rust
pub fn hasar(can: u32, miktar: u32) -> u32 {
    can.saturating_sub(miktar)
}
~~~

Bu fonksiyonu hem native hem Wasm hedefinde kullanabilirsin. Tarayıcıya JS export etmek için ayrıca uygun crate-type ve wasm-bindgen yapılandırması gerekir. wasm32-unknown-unknown, işletim sistemi dosya ve thread API'lerinin her zamanki biçimde çalışmasını garanti etmez.

## Gömülü sistem

no_std, standart kütüphane yerine core kullanılması anlamına gelir. Mikrodenetleyicide bir işletim sistemi veya heap allocator bulunmayabilir.

~~~rust
#![no_std]

pub fn led_acik_mi(durum: u8) -> bool {
    durum & 0b0000_0001 != 0
}
~~~

Bu bir library örneği; çalıştırılabilir firmware için hedef, HAL, başlangıç kodu, panic handler ve linker yapılandırması gerekir. [Embedded Rust Book](https://docs.rust-embedded.org/book/).

## Oyun geliştirme

ECS (entity component system), nesneleri veri bileşenleri ve bunları işleyen sistemler halinde modelleyen bir yaklaşımdır. Bevy bu yaklaşımı kullanan bir motor; sürümüne uygun dokümanını kullan.

~~~rust
struct Konum { x: f32, y: f32 }
struct Hiz { x: f32, y: f32 }
fn guncelle(k: &mut Konum, h: &Hiz, dt: f32) {
    k.x += h.x * dt;
    k.y += h.y * dt;
}
fn main() {
    let mut k = Konum { x: 0.0, y: 0.0 };
    guncelle(&mut k, &Hiz { x: 2.0, y: 0.0 }, 0.5);
    assert_eq!(k.x, 1.0);
}
~~~

dt, saniye cinsinden geçen süre. Gerçek oyunda fizik için sabit zaman adımı tercih edilebilir. Bu örnek motor kullanmadan veri ve davranışı ayırmayı gösteriyor.

Alıştırma: küçük bir savaş simülasyonunda konum, hız ve can bileşenleri tanımla; güncelleme fonksiyonlarını ayrı test et.

---
[Önceki bölüm](42-performans-ve-profiling.md) · [Sonraki bölüm](44-proje-mimarisi-ve-yayin.md)
