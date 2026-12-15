//! Mencoba parser dari terminal: cargo run -- "kopi 25rb"

use core_parser::{format_rupiah, parse};

fn main() {
    let teks = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if teks.trim().is_empty() {
        eprintln!("Pemakaian: cargo run -- \"kopi 25rb\"");
        std::process::exit(2);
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
            std::process::exit(1);
        }
    }
}
