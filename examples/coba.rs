//! Program kecil untuk mencoba parser secara langsung.
//! Jalankan dengan: cargo run --example coba

use core_parser::{format_rupiah, parse};
use std::io::{self, BufRead, Write};

fn main() {
    println!("Ketik transaksi (contoh: kopi 25rb). Baris kosong untuk keluar.");

    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut baris = String::new();
        // read_line mengembalikan 0 kalau input sudah habis (EOF).
        if stdin.lock().read_line(&mut baris).unwrap() == 0 {
            break;
        }
        let baris = baris.trim();
        if baris.is_empty() {
            break;
        }

        match parse(baris) {
            Some(t) => println!(
                "  keterangan: {:?}, jumlah: {}, kategori: {:?}, jenis: {:?}",
                t.keterangan,
                format_rupiah(t.jumlah),
                t.kategori,
                t.jenis
            ),
            None => println!("  (tidak ada nominal)"),
        }
    }
}
