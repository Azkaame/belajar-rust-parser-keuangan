# Belajar Rust: Parser Transaksi Keuangan

Library Rust kecil untuk mengubah teks bebas menjadi transaksi keuangan.
Dibuat sebagai proyek belajar Rust. Crate eksternal hanya `serde` dan `serde_json`, untuk menyimpan transaksi sebagai JSON.

```rust
use core_parser::{parse, Jenis};

let t = parse("kopi 25rb").unwrap();
assert_eq!(t.keterangan, "kopi");
assert_eq!(t.jumlah, 25_000);
assert_eq!(t.jenis, Jenis::Pengeluaran);
```

## Format yang didukung

| Input | Keterangan | Nominal |
|---|---|---|
| `kopi 25rb` / `kopi 25 rb` | kopi | 25.000 |
| `makan 30k` | makan | 30.000 |
| `laptop 1jt` | laptop | 1.000.000 |
| `hp 1,5jt` / `hp 1.5jt` | hp | 1.500.000 |
| `Rp150.000 transfer ke budi` | transfer ke budi | 150.000 |
| `pulsa Rp 50.000` / `Rp.50.000 pulsa` | pulsa | 50.000 |
| `listrik Rp150.000,50` | listrik | 150.000 (sen dibuang) |
| `beli 2 kopi 50rb` / `beli 2 kopi 50.000` | beli 2 kopi | 50.000 |
| `parkir 5000` | parkir | 5.000 |
| `25rb` / `Rp25.000` | lainnya | 25.000 |
| `makan siang` / `makan 2 orang` | (tidak ada nominal, hasilnya `None`) | |

Akhiran yang dikenali: `k`, `rb`, `ribu` (×1.000) serta `jt`, `juta` (×1.000.000).

## Cara menjalankan

```bash
# Jalankan semua unit test
cargo test

# Coba parser secara interaktif
cargo run --example coba

# Coba satu kalimat langsung dari terminal
cargo run -- "kopi 25rb"
```

## Konsep Rust yang dipelajari

- `struct` dan `#[derive(Debug, PartialEq)]`
- `Option<T>` dan operator `?` untuk keluar lebih awal saat `None`
- Iterator: `split_whitespace`, `enumerate`, `filter_map`, `find`, `collect`
- `match` untuk memilih pengali dari akhiran
- Aritmetika aman dengan `checked_mul` / `checked_add`, supaya angka yang terlalu besar tidak crash
- Unit test dengan `#[cfg(test)]` dan `assert_eq!`
- Program contoh di folder `examples/`

## Struktur

```
src/lib.rs         # fn parse dan unit test
src/main.rs        # CLI: cargo run -- "kopi 25rb"
src/transaksi.rs   # struct Transaksi dan enum Jenis
src/kategori.rs    # fn tebak_kategori
src/laporan.rs     # fn total_bulan
src/penyimpanan.rs # fn simpan dan fn muat (file JSON)
src/rupiah.rs      # fn format_rupiah
examples/coba.rs   # program interaktif untuk mencoba parser
```
