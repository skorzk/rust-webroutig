`curl` adalah command-line tool untuk mengirim request ke server melalui berbagai protokol, termasuk HTTP dan HTTPS.

Dalam proyek kita, `curl` digunakan untuk mengetes apakah HTTP server Axum benar-benar bekerja.

### Contoh

Pastikan server sedang berjalan:

```bash
cargo run
```

Buka terminal kedua, lalu jalankan:

```bash
curl http://127.0.0.1:3000
```

Alurnya:

```mermaid
flowchart LR
    A["curl"] -->|"HTTP GET /"| B["Axum Server"]
    B --> C["Handler home()"]
    C -->|"Response"| A
```

Hasil di terminal:

```text
Hello, Rust Web!
```

### Beberapa penggunaan curl

| Command          | Fungsi                                    |
| ---------------- | ----------------------------------------- |
| curl URL         | Mengirim GET request                      |
| curl -i URL      | Menampilkan response beserta HTTP headers |
| curl -X POST URL | Mengirim POST request                     |
| curl -v URL      | Menampilkan detail komunikasi             |
| curl -o file URL | Menyimpan response ke file                |

Kenapa kita pakai curl?

Karena kita sedang belajar backend. Kita bisa mengetes server tanpa perlu membuat frontend terlebih dahulu.

Anggap saja `curl` sebagai browser versi terminal. Bedanya, kita bisa mengontrol request HTTP dengan lebih bebas. 🦀

