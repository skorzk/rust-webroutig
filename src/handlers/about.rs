// Import fungsi render lagi
use crate::templates::render;

// handler untuk halaman about
pub async fn me() -> axum::response::Html<String>{

    // Menampilkan template about
    render("about")

}