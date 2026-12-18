// import fungsi  render
use crate::templates::render;

// Handler halaman utama
pub async fn home() -> axum::response::Html<String> {

    // Menampilkan template home
    render("home")
}
