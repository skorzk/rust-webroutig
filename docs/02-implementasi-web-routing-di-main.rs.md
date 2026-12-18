Kita mulai implementasi HTTP server pertama di `rust-webroutig`.

Kita pertahankan pendekatan belajar:

* Implementasi bertahap, bukan langsung menumpuk kode.

* Setiap syntax penting diberi komentar.

* Pahami `async`, `Future`, dan `.await` sambil praktik.

* Dokumentasi tetap sederhana dalam `.md` dan `.mmd`.

* Jangan menambah dependency yang belum diperlukan.

Target pertama: Axum HTTP Server yang bisa menerima request dan mengembalikan response.

### 1\. Implementasikan `src/main.rs`

Buka terminal Termux di direktori repository:

```bash
nano src/main.rs
```

Ganti isinya dengan:

```rust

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
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server berjalan di http://127.0.0.1:3000");

    // Menjalankan HTTP server menggunakan listener dan router.
    axum::serve(listener, app)
        .await
        .unwrap();
}
```

### 2\. Jalankan server

Simpan file, lalu jalankan:

```bash
cargo run
```

Jika berhasil, terminal akan menampilkan:

```text
Server berjalan di http://127.0.0.1:3000
```

Buka terminal kedua dan tes:

```bash
curl http://127.0.0.1:3000
```

Hasil:

```text
Hello, Rust Web!
```

### 3\. Pahami bagian pentingnya

| Syntax         | Fungsi                                |
| -------------- | ------------------------------------- |
| async fn       | Membuat fungsi asynchronous           |
| #[tokio::main] | Menjalankan Tokio runtime             |
| TcpListener    | Membuka listener koneksi TCP          |
| .await         | Menunggu hasil Future                 |
| Router::new()  | Membuat router Axum                   |
| .route()       | Mendaftarkan endpoint                 |
| get(home)      | Menghubungkan HTTP GET dengan handler |
| axum::serve()  | Menjalankan HTTP server               |

Ada satu hal penting: `async fn home()` belum otomatis berjalan ketika didefinisikan. Axum yang akan memanggilnya ketika request cocok diterima.

### 4\. Alur program

```mermaid
flowchart TD
    A["Program dimulai"] --> B["Tokio Runtime"]
    B --> C["Membuat Router"]
    C --> D["Membuka TCP Listener"]
    D --> E["Menjalankan Axum Server"]
    E --> F["Menerima HTTP Request"]
    F --> G["GET /"]
    G --> H["Handler home()"]
    H --> I["Hello, Rust Web!"]
```

Jalankan `cargo run`, kemudian tes menggunakan `curl`.

