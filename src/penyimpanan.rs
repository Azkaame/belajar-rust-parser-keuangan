//! Menyimpan dan memuat daftar transaksi sebagai file JSON.

use std::fs;
use std::io;
use std::path::Path;

use crate::Transaksi;

/// Menyimpan semua transaksi ke `path` sebagai JSON yang mudah dibaca.
///
/// File lama di `path` akan ditimpa.
pub fn simpan(daftar: &[Transaksi], path: impl AsRef<Path>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(daftar)?;
    fs::write(path, json)
}

/// Memuat daftar transaksi dari file JSON di `path`.
///
/// Mengembalikan error kalau file tidak ada atau isinya bukan JSON yang valid.
pub fn muat(path: impl AsRef<Path>) -> io::Result<Vec<Transaksi>> {
    let json = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&json)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Jenis;

    #[test]
    fn simpan_lalu_muat_hasilnya_sama() {
        let mut gaji = Transaksi::pengeluaran("gaji, bulan Desember", 5_000_000);
        gaji.tanggal = Some("2026-12-10".to_string());
        gaji.jenis = Jenis::Pemasukan;
        let daftar = vec![Transaksi::pengeluaran("kopi", 25_000), gaji];

        // Nama file memakai id proses supaya tidak bentrok dengan test lain,
        // dan disimpan di folder sementara supaya folder proyek tetap bersih.
        let path =
            std::env::temp_dir().join(format!("core-parser-test-{}.json", std::process::id()));

        simpan(&daftar, &path).unwrap();
        let hasil = muat(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(hasil.unwrap(), daftar);
    }
}
