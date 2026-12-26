//! Mencatat, melihat, dan menghapus transaksi dari terminal:
//!
//! - `cargo run -- tambah "kopi 25rb"` mencatat transaksi ke `transaksi.json`.
//! - `cargo run -- list [file.json]` menampilkan semua transaksi, terbaru dulu.
//! - `cargo run -- hapus <nomor>` menghapus transaksi dengan nomor dari `list`.
//! - `cargo run -- "kopi 25rb"` hanya membaca kalimat, tanpa menyimpan.

use std::process::exit;

use chrono::{Local, NaiveDate};
use core_parser::{
    Jenis, format_rupiah, hapus, muat_atau_kosong, parse_pada, tabel, tambah, urut_terbaru,
};

/// File transaksi kalau tidak ada path lain.
const FILE_BAWAAN: &str = "transaksi.json";

/// Perintah yang diminta lewat argumen.
#[derive(Debug, PartialEq)]
enum Perintah {
    /// Mencatat teks ini ke file.
    Tambah(String),
    /// Menampilkan isi file ini.
    List(String),
    /// Menghapus transaksi dengan nomor ini.
    Hapus(usize),
    /// Membaca teks ini tanpa menyimpan.
    Coba(String),
    /// Argumen kosong atau kurang.
    Bantuan,
}

/// Menerjemahkan argumen (tanpa nama program) menjadi [`Perintah`].
fn baca_argumen(args: &[&str]) -> Perintah {
    let (perintah, teks): (fn(String) -> Perintah, String) = match args {
        ["list"] => return Perintah::List(FILE_BAWAAN.to_string()),
        ["list", path, ..] => return Perintah::List(path.to_string()),
        ["hapus", nomor] => {
            return nomor.parse().map_or(Perintah::Bantuan, Perintah::Hapus);
        }
        ["hapus", ..] => return Perintah::Bantuan,
        ["tambah", sisa @ ..] => (Perintah::Tambah, sisa.join(" ")),
        _ => (Perintah::Coba, args.join(" ")),
    };
    if teks.trim().is_empty() {
        return Perintah::Bantuan;
    }
    perintah(teks)
}

/// Tanggal hari ini menurut jam dan zona waktu komputer.
fn hari_ini() -> NaiveDate {
    Local::now().date_naive()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match baca_argumen(&args) {
        Perintah::Tambah(teks) => jalankan_tambah(&teks, FILE_BAWAAN),
        Perintah::List(path) => jalankan_list(&path),
        Perintah::Hapus(nomor) => jalankan_hapus(nomor, FILE_BAWAAN),
        Perintah::Coba(teks) => jalankan_coba(&teks),
        Perintah::Bantuan => {
            eprintln!("Pemakaian:");
            eprintln!("  cargo run -- tambah \"kopi 25rb\"");
            eprintln!("  cargo run -- list [{FILE_BAWAAN}]");
            eprintln!("  cargo run -- hapus <nomor dari list>");
            eprintln!("  cargo run -- \"kopi 25rb\"");
            exit(2);
        }
    }
}

/// Mencatat satu transaksi ke `path`.
fn jalankan_tambah(teks: &str, path: &str) {
    match tambah(teks, hari_ini(), path) {
        Ok(Some(t)) => {
            let jenis = match t.jenis {
                Jenis::Pemasukan => "pemasukan",
                Jenis::Pengeluaran => "pengeluaran",
            };
            println!(
                "Tercatat: {}  {}  {}  ({}, {jenis})",
                t.tanggal.as_deref().unwrap_or("-"),
                t.keterangan,
                format_rupiah(t.jumlah),
                t.kategori
            );
        }
        Ok(None) => {
            eprintln!("Tidak ada nominal di {teks:?}, jadi tidak dicatat.");
            exit(1);
        }
        Err(e) => {
            eprintln!("Gagal mencatat ke {path}: {e}");
            exit(1);
        }
    }
}

/// Menghapus transaksi nomor `nomor` dari `path`.
fn jalankan_hapus(nomor: usize, path: &str) {
    match hapus(nomor, path) {
        Ok(Some(t)) => println!(
            "Dihapus: {}  {}  {}",
            t.tanggal.as_deref().unwrap_or("-"),
            t.keterangan,
            format_rupiah(t.jumlah)
        ),
        Ok(None) => {
            eprintln!("Tidak ada transaksi nomor {nomor}. Lihat nomornya dengan `list`.");
            exit(1);
        }
        Err(e) => {
            eprintln!("Gagal menghapus dari {path}: {e}");
            exit(1);
        }
    }
}

/// Mencetak semua transaksi di `path`, dari yang terbaru.
fn jalankan_list(path: &str) {
    let mut daftar = match muat_atau_kosong(path) {
        Ok(daftar) => daftar,
        Err(e) => {
            eprintln!("Gagal membaca {path}: {e}");
            exit(1);
        }
    };

    if daftar.is_empty() {
        println!("Belum ada transaksi.");
        return;
    }

    urut_terbaru(&mut daftar);
    print!("{}", tabel(&daftar));
}

/// Mencetak hasil parse tanpa menyimpannya.
fn jalankan_coba(teks: &str) {
    match parse_pada(teks, hari_ini()) {
        Some(t) => println!(
            "keterangan: {:?}, jumlah: {}, tanggal: {}, kategori: {:?}, jenis: {:?}",
            t.keterangan,
            format_rupiah(t.jumlah),
            t.tanggal.as_deref().unwrap_or("-"),
            t.kategori,
            t.jenis
        ),
        None => {
            println!("(tidak ada nominal)");
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hapus_butuh_tepat_satu_nomor() {
        assert_eq!(baca_argumen(&["hapus", "2"]), Perintah::Hapus(2));
        for args in [
            &["hapus"][..],
            &["hapus", "kopi"],
            &["hapus", "-1"],
            &["hapus", "1", "2"],
        ] {
            assert_eq!(baca_argumen(args), Perintah::Bantuan, "{args:?}");
        }
    }

    /// Alur lengkap: argumen -> parse + kategori -> file JSON -> dimuat lagi.
    #[test]
    fn tambah_dari_argumen_sampai_tersimpan() {
        let path =
            std::env::temp_dir().join(format!("core-parser-tambah-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let hari_ini = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();

        // Argumen tanpa tanda kutip juga harus terbaca sebagai satu kalimat.
        // Kalimat tanpa nominal di tengah tidak boleh ikut tersimpan.
        for args in [
            &["tambah", "kopi 25rb"][..],
            &["tambah", "halo"],
            &["tambah", "bensin", "20rb", "kemarin"],
        ] {
            let Perintah::Tambah(teks) = baca_argumen(args) else {
                panic!("{args:?} seharusnya perintah tambah");
            };
            tambah(&teks, hari_ini, &path).unwrap();
        }

        let daftar = muat_atau_kosong(&path);
        let _ = std::fs::remove_file(&path);

        let ringkas: Vec<(String, i64, String, Option<String>)> = daftar
            .unwrap()
            .into_iter()
            .map(|t| (t.keterangan, t.jumlah, t.kategori, t.tanggal))
            .collect();
        assert_eq!(
            ringkas,
            [
                (
                    "kopi".to_string(),
                    25_000,
                    "makanan".to_string(),
                    Some("2026-12-15".to_string())
                ),
                (
                    "bensin".to_string(),
                    20_000,
                    "transport".to_string(),
                    Some("2026-12-14".to_string())
                ),
            ]
        );
    }
}
