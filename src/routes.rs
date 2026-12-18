// Mengambil fungsi get untuk membuat HTTP GET route.
// Mengambil Router untuk mengatur routing aplikasi.
use axum::{routing::get, Router};

// Mengimpor fungsi home dari modul handlers.
use crate::handlers::home::home;

// Membuat fungsi untuk menghasilkan konfigurasi router.
// -> Router berarti fungsi mengembalikan objek Router.
pub fn create_routes() -> Router {

    // Membuat instance Router baru.
    Router::new()

        // Mendaftarkan route GET /.
        // Ketika URL / menerima HTTP GET,
        // Axum akan menjalankan fungsi home.
        .route("/", get(home))
}
