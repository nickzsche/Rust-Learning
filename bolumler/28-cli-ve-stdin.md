# 28 — Komut satırı uygulaması ve stdin

[İçindekiler](../README.md)

CLI (command-line interface), terminalden kullanılan uygulama. Kullanıcı argüman verebilir, standart girdiden yazabilir veya dosya aktarabilir.

~~~rust,no_run
use std::io::{self, Write};
fn main() -> io::Result<()> {
    print!("Adın: ");
    io::stdout().flush()?;
    let mut ad = String::new();
    io::stdin().read_line(&mut ad)?;
    println!("Merhaba, {}!", ad.trim());
    Ok(())
}
~~~

`stdin` standart girdi, `stdout` standart çıktı, `stderr` hata çıktısı. print! satır sonu koymadığından flush yaptık.

~~~rust,no_run
use std::{env, process::ExitCode};
fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().and_then(|s| s.parse::<i32>().ok()) {
        Some(n) => {
            println!("{}", i64::from(n) * 2);
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("Kullanım: cargo run -- <sayı>");
            ExitCode::FAILURE
        }
    }
}
~~~

~~~bash
cargo run -- 42
~~~

Exit code 0 başarıyı, sıfır dışı değer hatayı belirtir. env::args geçerli Unicode gerektirir; dosya yolları gibi OS değerleri için args_os tercih edilebilir.

## Clap ile büyütmek

~~~bash
cargo add clap --features derive
~~~

~~~rust,ignore
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    isim: String,
    #[arg(long, default_value_t = 1)]
    tekrar: u32,
}
fn main() {
    let args = Args::parse();
    for _ in 0..args.tekrar {
        println!("Merhaba {}", args.isim);
    }
}
~~~

~~~bash
cargo run -- --isim Ada --tekrar 3
cargo run -- --help
~~~

Alıştırma: bir dosya yolu ve aranacak kelime alan komut satırı aracı yaz; dosya yoksa anlaşılır hata ve sıfır dışı exit code döndür.

---
[Önceki bölüm](27-dosya-islemleri-ve-io.md) · [Sonraki bölüm](29-akilli-isaretciler.md)
