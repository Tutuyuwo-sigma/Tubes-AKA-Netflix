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
<img width="447" height="321" alt="Best Case (1)" src="https://github.com/user-attachments/assets/02adc2d4-75c9-4a41-9b4f-3de2a6f06de2" />
### 2.2 Average Case
<img width="472" height="315" alt="Average Case (1)" src="https://github.com/user-attachments/assets/76dd225d-28bc-4904-b8e5-b1142e551da3" />
### 2.3
<img width="416" height="327" alt="Worst Case (1)" src="https://github.com/user-attachments/assets/a1e3c807-7d08-4676-acec-53dd2f2b1457" />
 Worst Case



