//! Ringkasan dari daftar transaksi.

use std::collections::BTreeMap;

use crate::{Jenis, Transaksi};

/// Menjumlahkan pengeluaran per bulan (`"YYYY-MM"`), urut dari bulan terlama.
///
/// Transaksi tanpa tanggal dilewati, dan pemasukan tidak ikut dijumlahkan.
pub fn total_bulan(daftar: &[Transaksi]) -> Vec<(String, i64)> {
    // BTreeMap selalu urut berdasarkan kunci, dan "2026-11" < "2026-12".
    let mut per_bulan: BTreeMap<&str, i64> = BTreeMap::new();

    for t in daftar {
        if t.jenis != Jenis::Pengeluaran {
            continue;
        }
        // "2026-12-10" -> "2026-12". get(..7) aman untuk teks yang terlalu pendek.
        let Some(bulan) = t.tanggal.as_deref().and_then(|tgl| tgl.get(..7)) else {
            continue;
        };
        *per_bulan.entry(bulan).or_insert(0) += t.jumlah;
    }

    per_bulan
        .into_iter()
        .map(|(bulan, total)| (bulan.to_string(), total))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pada(tanggal: &str, mut t: Transaksi) -> Transaksi {
        t.tanggal = Some(tanggal.to_string());
        t
    }

    #[test]
    fn total_bulan_mengelompokkan_dan_melewati_pemasukan() {
        let mut gaji = Transaksi::pengeluaran("gaji", 5_000_000);
        gaji.jenis = Jenis::Pemasukan;

        let daftar = vec![
            pada("2026-12-10", Transaksi::pengeluaran("kopi", 25_000)),
            pada("2026-11-28", Transaksi::pengeluaran("makan", 40_000)),
            pada("2026-12-01", gaji),
        ];

        assert_eq!(
            total_bulan(&daftar),
            vec![
                ("2026-11".to_string(), 40_000),
                ("2026-12".to_string(), 25_000)
            ]
        );
    }
}
