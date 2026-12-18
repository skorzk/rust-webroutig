Kita pelajari `async` dari dasar dulu.

### 1\. Apa itu async?

`async` adalah konsep pemrograman asynchronous.

Sederhananya, program bisa memulai suatu pekerjaan yang membutuhkan waktu, lalu mengerjakan hal lain sambil menunggu pekerjaan tersebut selesai.

Contohnya:

Bayangkan server menerima tiga request:

* Request A sedang mengambil data dari database.

* Request B meminta halaman utama.

* Request C meminta data pengguna.

Dengan pendekatan asynchronous, server tidak harus diam menunggu Request A selesai sebelum menangani B dan C.

Ilustrasi synchronous

flowchart TD
    A["Task A (5 detik)"] --> B["Task B (2 detik)"]
    B --> C["Task C (1 detik)"]
    C --> D["Total: 8 detik"]

Total ilustrasi: 8 detik, jika dijalankan berurutan.

Ilustrasi asynchronous

flowchart TD
    A["Task A (5 detik)"]
    B["Task B (2 detik)"]
    C["Task C (1 detik)"]

    A --> D["Menunggu semua task selesai"]
    B --> D
    C --> D

    D --> E["Total: sekitar 5 detik"]

Ketiganya bisa saling tumpang tindih. Durasi idealnya sekitar 5 detik.

Ini ilustrasi penyederhanaan. Asynchronous bukan berarti semua pekerjaan otomatis berjalan bersamaan.

### 2\. Bagaimana Rust menggunakannya?

Perhatikan kode berikut:

```rust
async fn hello() {
    println!("Hello, Rust!");
}
```

Ada dua hal penting:

* `fn` mendefinisikan fungsi.

* `async` mengubah fungsi menjadi fungsi asynchronous yang menghasilkan sebuah `Future`.

Nah, apa itu `Future`?

Future adalah representasi pekerjaan yang hasilnya mungkin belum tersedia sekarang, tetapi bisa tersedia nanti.

Contohnya:

```rust
async fn get_data() -> String {
    String::from("Data berhasil diambil")
}
```

Ketika kamu memanggil:

```rust
let result = get_data();
```

Fungsi tersebut belum otomatis menjalankan seluruh pekerjaannya.

Kamu baru mendapatkan sebuah `Future`.

### 3\. Lalu apa fungsi `.await`?

`.await` digunakan untuk menunggu hasil dari sebuah Future.

```rust
async fn get_data() -> String {
    String::from("Data berhasil diambil")
}

#[tokio::main]
async fn main() {
    let result = get_data().await;

    println!("{result}");
}
```

Urutannya:

* `get_data()` menghasilkan Future.

* `.await` menunggu Future menghasilkan nilai.

* Hasilnya disimpan ke `result`.

* Program mencetak hasilnya.

Catatan: `.await` tidak memblokir seluruh thread seperti operasi blocking biasa. Executor dapat menjalankan task lain ketika Future belum siap.

### 4\. Kenapa perlu Tokio?

Rust menyediakan mekanisme `Future`, tetapi tidak menyediakan async runtime bawaan yang menjalankan Future secara otomatis.

Di sinilah Tokio berperan.

| Komponen   | Tanggung jawab                                  |
| ---------- | ----------------------------------------------- |
| Rust async | Menentukan fungsi asynchronous                  |
| Future     | Merepresentasikan pekerjaan                     |
| .await     | Menunggu hasil Future                           |
| Tokio      | Menjadwalkan dan menjalankan asynchronous tasks |

Makanya kita menambahkan Tokio sebagai dependency proyek.

