//! Model data untuk satu transaksi keuangan.

use serde::{Deserialize, Serialize};

/// Kategori yang dipakai kalau belum diketahui.
pub const KATEGORI_DEFAULT: &str = "lainnya";

/// Arah uang: masuk atau keluar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Jenis {
    Pemasukan,
    Pengeluaran,
}

/// Satu transaksi keuangan.
///
/// `jumlah` disimpan dalam rupiah sebagai `i64`, bukan `f64`, supaya tidak
/// ada galat pembulatan seperti 0.1 + 0.2 != 0.3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transaksi {
    /// Tanggal dalam format "YYYY-MM-DD", atau `None` kalau tidak disebut.
    pub tanggal: Option<String>,
    /// Jumlah uang dalam rupiah, selalu positif.
    pub jumlah: i64,
    pub kategori: String,
    pub keterangan: String,
    pub jenis: Jenis,
}

impl Transaksi {
    /// Membuat transaksi pengeluaran tanpa tanggal, dengan kategori "lainnya".
    pub fn pengeluaran(keterangan: &str, jumlah: i64) -> Self {
        Transaksi {
            tanggal: None,
            jumlah,
            kategori: KATEGORI_DEFAULT.to_string(),
            keterangan: keterangan.to_string(),
            jenis: Jenis::Pengeluaran,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pengeluaran_mengisi_nilai_bawaan() {
        let t = Transaksi::pengeluaran("kopi", 25_000);
        assert_eq!(
            t,
            Transaksi {
                tanggal: None,
                jumlah: 25_000,
                kategori: "lainnya".to_string(),
                keterangan: "kopi".to_string(),
                jenis: Jenis::Pengeluaran,
            }
        );

        // Clone + PartialEq: salinan bisa diubah tanpa mengubah aslinya.
        let mut gaji = t.clone();
        gaji.jenis = Jenis::Pemasukan;
        assert_ne!(gaji, t);
        assert_eq!(t.jenis, Jenis::Pengeluaran);
    }
}
