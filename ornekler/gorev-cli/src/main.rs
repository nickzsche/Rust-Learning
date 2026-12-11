use std::{env, fs, io, path::Path, process::ExitCode};

fn oku(yol: &Path) -> io::Result<Vec<String>> {
    match fs::read_to_string(yol) {
        Ok(s) => Ok(s.lines().map(str::to_owned).collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn ekle(gorevler: &mut Vec<String>, baslik: &str) -> Result<(), &'static str> {
    let baslik = baslik.trim();
    if baslik.is_empty() || baslik.contains('\n') || baslik.contains('\r') {
        return Err("Başlık boş veya çok satırlı olamaz");
    }
    gorevler.push(baslik.to_owned());
    Ok(())
}

fn sil(gorevler: &mut Vec<String>, numara: usize) -> bool {
    match numara.checked_sub(1) {
        Some(i) if i < gorevler.len() => {
            gorevler.remove(i);
            true
        }
        _ => false,
    }
}

fn calistir() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let yol = Path::new("gorevler.txt");
    match args.next().as_deref() {
        Some("ekle") => {
            let mut gorevler = oku(yol)?;
            ekle(&mut gorevler, &args.collect::<Vec<_>>().join(" "))?;
            fs::write(yol, gorevler.join("\n") + "\n")?;
        }
        Some("liste") => {
            for (i, g) in oku(yol)?.iter().enumerate() {
                println!("{}: {g}", i + 1);
            }
        }
        Some("sil") => {
            let n: usize = args.next().ok_or("Numara gerekli")?.parse()?;
            let mut gorevler = oku(yol)?;
            if !sil(&mut gorevler, n) {
                return Err("Görev bulunamadı".into());
            }
            fs::write(yol, if gorevler.is_empty() { String::new() } else { gorevler.join("\n") + "\n" })?;
        }
        _ => return Err("Kullanım: ekle <başlık> | liste | sil <numara>".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match calistir() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Hata: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ekleme_ve_silme() {
        let mut v = Vec::new();
        assert!(ekle(&mut v, "  Rust  ").is_ok());
        assert_eq!(v, ["Rust"]);
        assert!(sil(&mut v, 1));
        assert!(v.is_empty());
    }

    #[test]
    fn gecersiz_girdi() {
        let mut v = Vec::new();
        assert!(ekle(&mut v, " ").is_err());
        assert!(ekle(&mut v, "a\nb").is_err());
        assert!(!sil(&mut v, 0));
        assert!(!sil(&mut v, 1));
    }
}
