//! Mencoba parser dari terminal:
//!
//! - `cargo run -- "kopi 25rb"` membaca satu kalimat transaksi.
//! - `cargo run -- list [file.json]` menampilkan semua transaksi, terbaru dulu.

use std::io::ErrorKind;
use std::process::exit;

use core_parser::{format_rupiah, muat, parse, tabel, urut_terbaru};

/// File yang dibaca `list` kalau tidak ada path lain.
const FILE_BAWAAN: &str = "transaksi.json";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("list") {
        list(args.get(1).map_or(FILE_BAWAAN, String::as_str));
        return;
    }

    let teks = args.join(" ");
    if teks.trim().is_empty() {
        eprintln!("Pemakaian:");
        eprintln!("  cargo run -- \"kopi 25rb\"");
        eprintln!("  cargo run -- list [{FILE_BAWAAN}]");
        exit(2);
    }

    match parse(&teks) {
        Some(t) => println!(
            "keterangan: {:?}, jumlah: {}, kategori: {:?}, jenis: {:?}",
            t.keterangan,
            format_rupiah(t.jumlah),
            t.kategori,
            t.jenis
        ),
        None => {
            println!("(tidak ada nominal)");
            exit(1);
        }
    }
}

/// Mencetak semua transaksi di `path`, dari yang terbaru.
fn list(path: &str) {
    let mut daftar = match muat(path) {
        Ok(daftar) => daftar,
        // File yang belum ada artinya belum ada transaksi, bukan error.
        Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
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
