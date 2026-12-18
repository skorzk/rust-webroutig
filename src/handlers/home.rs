    // Mendefinisikan fungsi handler untuk halaman utama.
// pub membuat fungsi ini dapat diakses dari modul lain.
// async menandakan bahwa fungsi ini bersifat asynchronous.
// -> &'static str berarti fungsi mengembalikan referensi string
// dengan lifetime static.
pub async fn home() -> &'static str {

    // Mengembalikan teks sebagai HTTP response.
    "Hello, Rust Web!"
}
