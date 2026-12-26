//! Menyimpan dan memuat daftar transaksi sebagai file JSON.

use std::fs;
use std::io;
use std::path::Path;

use chrono::NaiveDate;

use crate::laporan::posisi_terbaru;
use crate::{Transaksi, parse_pada};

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

/// Seperti [`muat`], tapi file yang belum ada dianggap daftar kosong.
pub fn muat_atau_kosong(path: impl AsRef<Path>) -> io::Result<Vec<Transaksi>> {
    match muat(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        hasil => hasil,
    }
}

/// Mem-parse `teks` (termasuk kategori dan tanggal, dihitung dari `hari_ini`),
/// lalu menambahkannya ke file JSON di `path`. File dibuat kalau belum ada.
///
/// Mengembalikan `Ok(None)` tanpa menyentuh file kalau teks tidak berisi
/// nominal. Kalau isi file rusak, hasilnya error dan file tidak ditimpa.
pub fn tambah(
    teks: &str,
    hari_ini: NaiveDate,
    path: impl AsRef<Path>,
) -> io::Result<Option<Transaksi>> {
    let Some(transaksi) = parse_pada(teks, hari_ini) else {
        return Ok(None);
    };
    let mut daftar = muat_atau_kosong(&path)?;
    daftar.push(transaksi.clone());
    simpan(&daftar, &path)?;
    Ok(Some(transaksi))
}

/// Menghapus satu transaksi dari file JSON di `path`, lalu mengembalikannya.
///
/// `nomor` dihitung dari 1 menurut urutan terbaru dulu, sama seperti nomor di
/// [`tabel`](crate::tabel). Urutan transaksi lain di file tidak berubah.
///
/// Mengembalikan `Ok(None)` tanpa menyentuh file kalau nomornya tidak ada.
pub fn hapus(nomor: usize, path: impl AsRef<Path>) -> io::Result<Option<Transaksi>> {
    let mut daftar = muat_atau_kosong(&path)?;
    let posisi = nomor
        .checked_sub(1)
        .and_then(|i| posisi_terbaru(&daftar).get(i).copied());
    let Some(posisi) = posisi else {
        return Ok(None);
    };
    let terhapus = daftar.remove(posisi);
    simpan(&daftar, &path)?;
    Ok(Some(terhapus))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Jenis;

    #[test]
    fn hapus_memakai_nomor_dari_urutan_terbaru() {
        let path =
            std::env::temp_dir().join(format!("core-parser-hapus-{}.json", std::process::id()));
        let catat = |keterangan: &str, tanggal: &str| {
            let mut t = Transaksi::pengeluaran(keterangan, 10_000);
            t.tanggal = Some(tanggal.to_string());
            t
        };
        // Urutan di list: 1 roti, 2 kopi, 3 bensin.
        let daftar = [
            catat("kopi", "2026-12-25"),
            catat("bensin", "2026-12-24"),
            catat("roti", "2026-12-25"),
        ];
        simpan(&daftar, &path).unwrap();

        let tidak_ada = [hapus(0, &path).unwrap(), hapus(4, &path).unwrap()];
        let utuh = muat(&path).unwrap();
        let terhapus = hapus(2, &path).unwrap();
        let sisa = muat(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(tidak_ada, [None, None]);
        assert_eq!(utuh, daftar);
        assert_eq!(terhapus.as_ref(), Some(&daftar[0]));
        assert_eq!(sisa, daftar[1..]);
    }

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
