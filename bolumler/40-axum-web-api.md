# 40 — Axum ile ilk web API

[İçindekiler](../README.md)

API, başka yazılımların uygulamana nasıl erişeceğini tarif eder. HTTP API'de route (yol), method ve handler (işleyici) temel kavramlardır. Bu örnek yerel bir geliştirme sunucusudur; veritabanı veya kimlik doğrulama içermez.

~~~bash
cargo add axum@0.8
cargo add tokio@1 --features macros,rt-multi-thread,net
cargo add serde@1 --features derive
~~~

~~~rust,ignore
use axum::{Json, Router, extract::Path, http::StatusCode, routing::{get, post}};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Saglik { durum: &'static str }

#[derive(Deserialize, Serialize)]
struct Gorev { baslik: String }

async fn saglik() -> Json<Saglik> {
    Json(Saglik { durum: "ok" })
}

async fn gorev(Path(id): Path<u64>) -> String {
    format!("Görev numarası: {id}")
}

async fn ekle(Json(g): Json<Gorev>) -> Result<(StatusCode, Json<Gorev>), StatusCode> {
    if g.baslik.trim().is_empty() || g.baslik.len() > 200 {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok((StatusCode::OK, Json(g)))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/health", get(saglik))
        .route("/tasks/{id}", get(gorev))
        .route("/validate", post(ekle));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await
}
~~~

~~~bash
curl http://127.0.0.1:3000/health
curl http://127.0.0.1:3000/tasks/42
curl -X POST http://127.0.0.1:3000/validate -H 'Content-Type: application/json' -d '{"baslik":"Rust öğren"}'
~~~

Extractor, HTTP isteğinden Path veya Json gibi türleri çıkarır. Yanıt türleri IntoResponse üzerinden HTTP cevabına dönüşür. Buradaki POST sadece doğrulayıp geri yansıtıyor, kayıt yapmadığı için 201 değil 200 döndürüyor.

Gerçek API'de state, yetkilendirme, veri tabanı, body limitleri, rate limit, yapılandırılmış log, TLS, graceful shutdown ve testler ayrıca gerekir. Axum sürümlerinde route sözdizimi değişebildiği için 0.8'i açıkça seçtik.

Alıştırma: GET /tasks ve POST /tasks ekle; state içinde Mutex<Vec<Gorev>> kullan, sonra kilit kapsamını ve veri kalıcılığını incele. [Axum dokümanı](https://docs.rs/axum/0.8/axum/).

---
[Önceki bölüm](39-http-ve-ag.md) · [Sonraki bölüm](41-sql-ve-veritabani.md)
