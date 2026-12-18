// Mendeklarasikan modul handlers.
// Modul ini berisi fungsi-fungsi yang menangani HTTP request.
mod handlers;

// Mendeklarasikan modul routes.
// Modul ini mengatur hubungan URL dengan handler.
mod routes;

// Mendeklarasikan modul server.
// Modul ini bertanggung jawab menjalankan HTTP server.
mod server;

// Mendeklarasikan modul templates
// Modul ini menjadi penghubung Html dan handler rust
mod templates;

// Macro dari Tokio untuk menyediakan asynchronous runtime.
// Dengan ini, fungsi main dapat menggunakan async dan .await.
#[tokio::main]

// Entry point atau titik awal program.
async fn main() {

    // Memanggil fungsi run dari modul server.
    // .await menunggu proses asynchronous selesai.
    server::run().await;
}
