// import fs(untuk membaca file) dan axum
use std::fs;
use axum::response::Html;

// Membuat fungsi publik untuk menanpikan halaman
pub fn render(page: &str) -> Html<String> {
    
    // Membaca file layout html
    let layout  = fs::read_to_string("templates/layout.html").unwrap();

    // Membaca file html berdasarkan namanya
    let konten = fs::read_to_string(format!("templates/{}.html", page)).unwrap();

    // ngegabungin konten halaman kedalam layout
    let html = layout.replace("{{content}}", &konten);

    Html(html)
}