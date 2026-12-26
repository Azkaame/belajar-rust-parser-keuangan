//! Menebak apakah transaksi itu uang masuk atau keluar dari keterangannya.

use crate::Jenis;

/// Kata yang menandakan uang keluar, walaupun ada kata pemasukan.
/// Contohnya "bayar gaji tukang".
const KATA_KELUAR: &[&str] = &["bayar", "beli"];

/// Kata atau frasa yang menandakan uang masuk.
///
/// "masuk" sendirian sengaja tidak ada di sini, karena "tiket masuk" adalah
/// pengeluaran.
const FRASA_MASUK: &[&[&str]] = &[
    &["gaji"],
    &["gajian"],
    &["terima"],
    &["dapat"],
    &["dapet"],
    &["uang", "masuk"],
    &["transfer", "masuk"],
    &["transfer", "dari"],
];

/// Menebak [`Jenis`] dari keterangan. Kalau ragu, hasilnya `Pengeluaran`.
pub fn tebak_jenis(keterangan: &str) -> Jenis {
    let kecil = keterangan.to_lowercase();
    let kata_kata: Vec<&str> = kecil
        .split(|c: char| !c.is_alphanumeric())
        .filter(|kata| !kata.is_empty())
        .collect();

    let keluar = kata_kata.iter().any(|kata| KATA_KELUAR.contains(kata));
    let masuk = FRASA_MASUK
        .iter()
        .any(|frasa| kata_kata.windows(frasa.len()).any(|w| w == *frasa));

    if masuk && !keluar {
        Jenis::Pemasukan
    } else {
        Jenis::Pengeluaran
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pemasukan_dari_kata_kunci() {
        for teks in [
            "terima gaji",
            "Gajian Desember",
            "dapat bonus",
            "uang masuk",
            "transfer dari budi",
        ] {
            assert_eq!(tebak_jenis(teks), Jenis::Pemasukan, "{teks}");
        }
    }

    #[test]
    fn yang_mirip_pemasukan_tetap_pengeluaran() {
        for teks in [
            "kopi",
            "tiket masuk",
            "transfer ke budi",
            "bayar gaji tukang",
        ] {
            assert_eq!(tebak_jenis(teks), Jenis::Pengeluaran, "{teks}");
        }
    }
}
