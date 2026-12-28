# Belajar Rust: Parser Transaksi Keuangan

Catat pengeluaran dari terminal dengan kalimat biasa, misalnya `kopi 25rb kemarin`.
Jumlah, kategori, dan tanggalnya dibaca otomatis, lalu disimpan sebagai JSON.
Dibuat sebagai proyek belajar Rust.

## Install

Butuh [Rust](https://rustup.rs) versi stable terbaru.

```bash
git clone https://github.com/Azkaame/belajar-rust-parser-keuangan.git
cd belajar-rust-parser-keuangan
cargo install --path .
```

Setelah itu perintah `core-parser` bisa dipakai dari folder mana saja.
Tanpa install juga bisa: ganti `core-parser` dengan `cargo run --` di dalam folder proyek.

## Cara pakai CLI

### Mencatat: `tambah`

```console
$ core-parser tambah "kopi 25rb"
Tercatat: 2026-12-25  kopi  Rp25.000  (makanan, pengeluaran)

$ core-parser tambah "bensin 20rb kemarin"
Tercatat: 2026-12-24  bensin  Rp20.000  (transport, pengeluaran)

$ core-parser tambah "listrik Rp150.000 kemarin lusa"
Tercatat: 2026-12-23  listrik  Rp150.000  (tagihan, pengeluaran)
```

Pemasukan dikenali dari kata seperti `gaji`, `terima`, `dapat`, atau `transfer dari`, dan di `list` jumlahnya diawali `+`:

```console
$ core-parser tambah "terima gaji 5jt"
Tercatat: 2026-12-25  terima gaji  Rp5.000.000  (lainnya, pemasukan)
```

Tanpa kata waktu, tanggalnya hari ini. Kalimat tanpa nominal tidak dicatat:

```console
$ core-parser tambah "makan siang"
Tidak ada nominal di "makan siang", jadi tidak dicatat.
```

### Melihat: `list`

Menampilkan semua transaksi, dari yang terbaru:

```console
$ core-parser list
1  2026-12-25  kopi      Rp25.000  makanan
2  2026-12-24  bensin    Rp20.000  transport
3  2026-12-23  listrik  Rp150.000  tagihan
```

Untuk membaca file lain: `core-parser list lama.json`.

### Total per bulan: `total`

Menjumlahkan pengeluaran tiap bulan. Pemasukan tidak ikut dihitung:

```console
$ core-parser total
2026-11   Rp90.000
2026-12  Rp195.000
```

Untuk membaca file lain: `core-parser total lama.json`.

### Menghapus: `hapus`

Pakai nomor dari `list`:

```console
$ core-parser hapus 2
Dihapus: 2026-12-24  bensin  Rp20.000
```

Setelah menghapus, nomor transaksi di bawahnya bergeser. Jalankan `list` lagi sebelum menghapus yang berikutnya.

### Mencoba tanpa menyimpan

```console
$ core-parser "kopi 25rb"
keterangan: "kopi", jumlah: Rp25.000, tanggal: 2026-12-25, kategori: "makanan", jenis: Pengeluaran
```

### File `transaksi.json`

Dibuat di folder tempat perintah dijalankan, jadi pakai folder yang sama setiap kali mencatat.

| Kolom | Arti | Contoh |
|---|---|---|
| `tanggal` | Tanggal transaksi (`YYYY-MM-DD`), atau `null` kalau tidak diketahui | `"2026-12-25"` |
| `jumlah` | Nominal dalam rupiah, tanpa titik | `25000` |
| `kategori` | `makanan`, `transport`, `tagihan`, atau `lainnya` | `"makanan"` |
| `keterangan` | Sisa kalimat tanpa nominal dan kata waktu | `"kopi"` |
| `jenis` | `"Pengeluaran"` atau `"Pemasukan"` | `"Pengeluaran"` |

### Yang belum bisa

- Satu kalimat hanya untuk satu transaksi ([#24](https://github.com/Azkaame/belajar-rust-parser-keuangan/issues/24)).

## Dipakai sebagai library

```rust
use core_parser::{parse, Jenis};

let t = parse("kopi 25rb").unwrap();
assert_eq!(t.keterangan, "kopi");
assert_eq!(t.jumlah, 25_000);
assert_eq!(t.jenis, Jenis::Pengeluaran);
```

`parse` tidak mengisi tanggal. Untuk itu, pakai `parse_pada(teks, hari_ini)`.

Crate eksternal: `serde` dan `serde_json` (menyimpan JSON), serta `chrono` (tanggal).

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
| `beli 150 lembar 45000` | beli 150 lembar | 45.000 |
| `bensin 20.000,-` | bensin | 20.000 |
| `parkir 5000` | parkir | 5.000 |
| `25rb` / `Rp25.000` | lainnya | 25.000 |
| `makan siang` / `makan 2 orang` | (tidak ada nominal, hasilnya `None`) | |

Akhiran yang dikenali: `k`, `rb`, `ribu` (×1.000) serta `jt`, `juta` (×1.000.000).

## Pengembangan

```bash
# Jalankan semua unit test
cargo test

# Coba parser secara interaktif
cargo run --example coba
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
src/main.rs        # CLI: tambah, list, total, dan hapus
src/transaksi.rs   # struct Transaksi dan enum Jenis
src/jenis.rs       # fn tebak_jenis (pemasukan / pengeluaran)
src/kategori.rs    # fn tebak_kategori
src/laporan.rs     # fn total_bulan, urut_terbaru, dan tabel
src/penyimpanan.rs # fn simpan, muat, tambah, dan hapus (file JSON)
src/rupiah.rs      # fn format_rupiah
src/tanggal.rs     # fn parse_pada ("kemarin", "hari ini")
examples/coba.rs   # program interaktif untuk mencoba parser
```
