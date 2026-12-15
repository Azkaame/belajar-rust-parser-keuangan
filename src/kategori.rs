//! Menebak kategori transaksi dari kata kunci di keterangan.

use crate::transaksi::KATEGORI_DEFAULT;

/// Pasangan (kata kunci, kategori). Urutan menentukan prioritas: kalau
/// keterangan cocok dengan beberapa aturan, aturan paling atas yang dipakai.
const ATURAN: &[(&str, &str)] = &[
    // Makanan
    ("kopi", "makanan"),
    ("makan", "makanan"),
    ("nasi", "makanan"),
    ("jajan", "makanan"),
    ("roti", "makanan"),
    // Transport
    ("bensin", "transport"),
    ("grab", "transport"),
    ("gojek", "transport"),
    ("ojek", "transport"),
    ("parkir", "transport"),
    // Tagihan
    ("pulsa", "tagihan"),
    ("listrik", "tagihan"),
    ("kos", "tagihan"),
];

/// Menebak kategori dari keterangan, misalnya "Kopi susu" -> "makanan".
///
/// Pencocokan per kata dan tidak peka huruf besar/kecil, jadi "makan siang"
/// cocok dengan "makan", tapi "makanan" tidak ikut cocok dengan "makan".
/// Kalau tidak ada yang cocok, hasilnya "lainnya".
pub fn tebak_kategori(ket: &str) -> String {
    let kata_kata: Vec<String> = ket.split_whitespace().map(str::to_lowercase).collect();

    ATURAN
        .iter()
        .find(|(kunci, _)| kata_kata.iter().any(|kata| kata == kunci))
        .map_or(KATEGORI_DEFAULT, |&(_, kategori)| kategori)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makanan_dari_kopi_atau_makan() {
        assert_eq!(tebak_kategori("kopi"), "makanan");
        assert_eq!(tebak_kategori("Makan siang warteg"), "makanan");
    }

    #[test]
    fn transport_dari_bensin_atau_grab() {
        assert_eq!(tebak_kategori("bensin pertamax"), "transport");
        assert_eq!(tebak_kategori("GRAB ke kampus"), "transport");
    }

    #[test]
    fn tidak_cocok_jadi_lainnya() {
        assert_eq!(tebak_kategori("beli buku"), "lainnya");
        assert_eq!(tebak_kategori("lainnya"), "lainnya");
    }
}
