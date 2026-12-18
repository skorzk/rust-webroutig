
// Mengambil komponen yang dibutuhkan dari Axum.
use axum::{routing::get, Router};

// Mengambil TCP listener dari Tokio.
use tokio::net::TcpListener;

// Handler untuk halaman utama.
// Fungsi ini akan dipanggil ketika server menerima GET /.
async fn home() -> &'static str {
    "Hello, Rust Web!"
}

// Tokio menjalankan asynchronous runtime untuk main().
#[tokio::main]
async fn main() {
    // Membuat router dan menghubungkan GET / ke handler home.
    let app = Router::new()
        .route("/", get(home));

    // Membuka TCP listener pada localhost port 3000.
    let listener = TcpListener::bind("127.0.0.1:6767")
        .await
        .unwrap();

    println!("Server berjalan di http://127.0.0.1:6767");

    // Menjalankan HTTP server menggunakan listener dan router.
    axum::serve(listener, app)
        .await
        .unwrap();
}

