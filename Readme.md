# ADR-001: Pemilihan Algoritma Pengurutan Katalog Netflix Berdasarkan Klasifikasi Usia (rating)

![Status](https://img.shields.io/badge/Status-Accepted-success?style=flat-square)
![Language](https://img.shields.io/badge/Language-Rust-orange?style=flat-square&logo=rust)
![Pattern](https://img.shields.io/badge/Pattern-Strategy_Pattern-purple?style=flat-square)
![Dataset](https://img.shields.io/badge/Dataset-8%2C806_Titles-blue?style=flat-square)


| Atribut | Keterangan |
| :--- | :--- |
| **Penyusun / Anggota Tim** | 1. Maelridzky Kahidz Agdana<br>2. Ghifari Bima Adji |
| **NIM** | 1. 103022500085<br>2. 103022500117 |
| **Dosen Pengampu** | (OCH) Moch Nurul Indra Al Fauzan |
| **Mata Kuliah** | Analisis Kompleksitas Algoritma |
| **Bahasa Pemrograman** | Rust (Native) |
| **Tanggal** | 18 Desember 2026 |
| **Status** | `Accepted` (Disetujui) |

---

## 1. Konteks

Aplikasi katalog tontonan Netflix dibangun untuk mengurutkan **8.806 data** dari dataset `netflix_titles.csv` berdasarkan kolom `rating` (klasifikasi usia) secara alfabetis. Kedua algoritma diakses melalui satu kontrak antarmuka yang sama menggunakan **Strategy Pattern** (`trait Sorter` pada Rust) sehingga dapat saling ditukar tanpa mengubah kode pemanggil:

- **Shell Sort (Iteratif):** Menggunakan urutan gap $n/2$ dan dibagi 2 setiap iterasi. Bekerja secara *in-place* dengan kompleksitas ruang tambahan $O(1)$.
- **Merge Sort (Rekursif):** Menggunakan pendekatan *divide and conquer*. Bersifat *stable* (urutan judul dengan rating sama tetap terjaga) dengan kompleksitas waktu stabil $O(n \log n)$, namun membutuhkan memori tambahan $O(n)$ untuk buffer sementara (`Vec`).

> **Pertanyaan Utama:**
> *Apakah Shell Sort cukup layak dipakai dibanding Merge Sort jika jumlah data terus bertambah besar, dengan mempertimbangkan kompleksitas ruang?*

---

## 2. Perbandingan & Bukti Benchmark
Benchmark dijalankan pada 6 ukuran data ($n = 100, 200, 400, 600, 800, 1000$) dengan 3 skenario pengujian:
- Best Case: Data sudah terurut ascending.
- Average Case: Data diacak menggunakan Xorshift64 + Fisher-Yates shuffle.
- Worst Case: Data terurut descending.

### 2.1 Best Case
<img width="450" alt="Best Case" src="https://github.com/user-attachments/assets/02adc2d4-75c9-4a41-9b4f-3de2a6f06de2" />

### 2.2 Average Case
<img width="450" alt="Average Case" src="https://github.com/user-attachments/assets/76dd225d-28bc-4904-b8e5-b1142e551da3" />

### 2.3 Worst Case
<img width="450" alt="Worst Case" src="https://github.com/user-attachments/assets/a1e3c807-7d08-4676-acec-53dd2f2b1457" />

### 2.4 Analisis Temuan

Berdasarkan hasil pengujian benchmark pada $n = 100$ hingga $n = 1000$ untuk ketiga skenario (*best*, *average*, dan *worst case*):

- **Jumlah Perbandingan (`comparisons`):**  
  Merge Sort selalu jauh lebih efisien dibanding Shell Sort di seluruh skenario. Pada $n = 1000$:
  - *Best Case:* Merge Sort **4.932** vs Shell Sort **8.006**
  - *Average Case:* Merge Sort **8.546** vs Shell Sort **9.675**
  - *Worst Case:* Merge Sort **5.622** vs Shell Sort **8.717**

- **Waktu Eksekusi Nyata (`ms`):**  
  Pada rentang data kecil hingga $n = 1000$, **Shell Sort** justru lebih sering unggul (contoh pada $n = 1000$ *average case*: **1,83 ms** vs **2,31 ms**). Hal ini terjadi karena Shell Sort bekerja secara *in-place* tanpa alokasi *heap*, sedangkan Merge Sort pada Rust memiliki *overhead* alokasi buffer `Vec` sementara dan proses `clone()` string berulang kali pada `struct Show` selama rekursi.

---

## 3. Keputusan (Decision)

- **Untuk ukuran data kecil hingga menengah ($n \le 1000$) atau lingkungan dengan keterbatasan memori (RAM):**  
  **Shell Sort** sangat layak dan praktis digunakan karena hemat memori ($O(1)$) serta memiliki waktu eksekusi nyata yang lebih cepat pada rentang data ini.

- **Untuk skala produksi atau data yang terus bertambah besar ($n \gg 1000$):**  
  **Merge Sort** dipilih sebagai algoritma utama karena jaminan kompleksitas waktu $O(n \log n)$ yang stabil di seluruh skenario (*best*, *average*, dan *worst case*), serta sifatnya yang *stable* (tidak mengacak urutan judul pada `rating` yang sama).

---

## 4. Konsekuensi (Consequences)

- **Positif:** Performa tetap terprediksi di $O(n \log n)$ seiring pertumbuhan katalog Netflix dan hasil pengurutan tetap *stable*.
- **Negatif / Trade-off:** Kebutuhan memori sementara meningkat sebanding dengan ukuran data ($O(n)$), dan terdapat sedikit *overhead* alokasi pada data berukuran kecil dibandingkan Shell Sort.

---

## 5. Cara Menjalankan Program

Pastikan **Rust (Cargo)** sudah terinstal di perangkatmu, lalu jalankan perintah berikut di terminal:

```bash
cargo run --release
```

---

## 6. Kesimpulan

Berdasarkan hasil benchmark pada $n = 100$ hingga $1000$, **Shell Sort masih layak digunakan, tetapi terbatas pada kondisi tertentu.**

Untuk data kecil hingga menengah ($n \leq 1000$) atau lingkungan dengan memori terbatas, Shell Sort sudah memadai. Algoritma ini hemat memori (`O(1)`) dan lebih cepat pada 15 dari 18 pengukuran, misalnya pada $n = 1000$ *average case*: 1,83 ms vs 2,31 ms. Keunggulan ini terutama disebabkan oleh *overhead* alokasi `Vec` dan `clone()` string pada Merge Sort, bukan karena Shell Sort lebih baik secara teori.

Di sisi lain, Merge Sort selalu melakukan perbandingan lebih sedikit di semua skenario, dan mulai lebih cepat pada *worst case* $n = 1000$ (1,76 ms vs 1,99 ms). Dengan kompleksitas stabil `O(n log n)` serta sifatnya yang *stable*, Merge Sort lebih sesuai untuk data yang terus bertambah ($n \gg 1000$), dengan konsekuensi memori tambahan `O(n)`.

Perlu dicatat bahwa benchmark baru mencakup $n \leq 1000$, sedangkan dataset berisi 8.806 data. Untuk data yang lebih besar, kesimpulan ini masih bersandar pada analisis teoretis dan perlu dikonfirmasi dengan pengujian lanjutan.

