// Mengambil fungsi get untuk membuat HTTP GET route.
// Mengambil Router untuk mengatur routing aplikasi.
use axum::{Router, routing::get};

// Mengambil ServeDir untuk menyajikan file statis.
use tower_http::services::ServeDir;

// Mengimpor fungsi dari modul handlers.
use crate::handlers::home::home;
use crate::handlers::about::me;

// Membuat fungsi untuk menghasilkan konfigurasi router.
// -> Router berarti fungsi mengembalikan objek Router.
pub fn create_routes() -> Router {

    // Membuat instance Router baru.
    Router::new()

        // Mendaftarkan route GET /.
        // Ketika URL / menerima HTTP GET,
        // Axum akan menjalankan fungsi home.
        .route("/", get(home))
        .route("/about", get(me))

        // Menyajikan file dari folder static.
        .nest_service("/static", ServeDir::new("static"))
}
