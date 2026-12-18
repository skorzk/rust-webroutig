// Mengambil TcpListener dari Tokio.
// TcpListener bertugas membuka koneksi TCP.
use tokio::net::TcpListener;

// Mengimpor fungsi create_routes dari modul routes.
use crate::routes::create_routes;

// Membuat fungsi untuk menjalankan HTTP server.
// pub membuat fungsi dapat diakses dari main.rs.
// async memungkinkan penggunaan .await.
pub async fn run() {

    // Membuat router aplikasi dengan memanggil create_routes().
    let app = create_routes();

    // Membuka TCP listener pada localhost port 6767.
    // bind() mencoba mengikat alamat IP dan port.
    // .await menunggu proses asynchronous.
    // .unwrap() mengambil hasil jika berhasil,
    // atau menghentikan program jika terjadi error.
    let listener = TcpListener::bind("127.0.0.1:6767")
        .await
        .unwrap();

    // Menampilkan alamat server ke terminal.
    println!("Server  : http://127.0.0.1:6767\nBerhenti: Ctrl+C");

    // Menjalankan HTTP server menggunakan Axum.
    // listener digunakan untuk menerima koneksi TCP.
    // app digunakan untuk memproses routing HTTP.
    // .await menunggu server berjalan.
    // .unwrap() menangani hasil dengan menghentikan program
    // apabila terjadi error.
    axum::serve(listener, app)
        .await
        .unwrap();
};
