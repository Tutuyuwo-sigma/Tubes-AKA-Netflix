# ADR-001: Pemilihan Algoritma Pengurutan Katalog Netflix Berdasarkan Klasifikasi Usia (`rating`)

![Status](https://img.shields.io/badge/Status-Accepted-success?style=flat-square)
![Language](https://img.shields.io/badge/Language-Rust-orange?style=flat-square&logo=rust)
![Dataset](https://img.shields.io/badge/Dataset-8%2C806_Titles-blue?style=flat-square)
![Pattern](https://img.shields.io/badge/Pattern-Strategy_Pattern-purple?style=flat-square)

---

### 📋 Informasi Dokumen

| Atribut | Keterangan |
| :--- | :--- |
| **Penyusun / Tim** | [Maelridzky Kahidz Agdana] | [Ghifari Bima Adji]
| **NIM** | [103022500085] | [103022500117]
| **Dosen Pengampu** | [(OCH) MOCH NURUL INDRA AL FAUZAN] 
| **Mata Kuliah** | [Analisis Kompleksitas Algoritma] 
| **Bahasa Pemrograman** | Rust (Native) |
| **Tanggal** | 18 Desember 2026 |
| **Status** | `Accepted` (Disetujui) |

---

## 1. Konteks

Aplikasi katalog tontonan Netflix dibangun untuk mengurutkan **8.806 data** dari dataset `netflix_titles.csv` berdasarkan kolom `rating` (klasifikasi usia) secara alfabetis. Kedua algoritma diakses melalui satu kontrak antarmuka yang sama menggunakan **Strategy Pattern** (`trait Sorter` di Rust) sehingga dapat saling ditukar tanpa mengubah kode pemanggil:

* **Shell Sort (Iteratif):** Menggunakan urutan gap $n/2$ dan dibagi 2 setiap iterasi. Bekerja secara *in-place* dengan kompleksitas ruang tambahan $O(1)$.
* **Merge Sort (Rekursif):** Menggunakan pendekatan *divide and conquer*. Bersifat *stable* (urutan judul dengan rating sama tetap terjaga) dengan kompleksitas waktu stabil $O(n \log n)$, namun membutuhkan memori tambahan $O(n)$ untuk buffer sementara (`Vec`).

> **Pertanyaan Utama:**
> *Apakah Shell Sort cukup layak dipakai dibanding Merge Sort jika jumlah data terus bertambah besar, dengan mempertimbangkan kompleksitas ruang?*

---

## 2. Perbandingan & Bukti Benchmark

Pengujian dilakukan dalam mode *release* menggunakan perintah:
```bash
cargo run --release
