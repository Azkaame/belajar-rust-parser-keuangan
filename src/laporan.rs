//! Ringkasan dari daftar transaksi.

use std::collections::BTreeMap;

use crate::{Jenis, Transaksi, format_rupiah};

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

/// Membuat teks dari hasil [`total_bulan`], satu baris per bulan, jumlah rata kanan.
pub fn tabel_total(total: &[(String, i64)]) -> String {
    let jumlah: Vec<String> = total.iter().map(|(_, n)| format_rupiah(*n)).collect();
    let lebar = jumlah.iter().map(String::len).max().unwrap_or(0);
    total
        .iter()
        .zip(&jumlah)
        .map(|((bulan, _), jml)| format!("{bulan}  {jml:>lebar$}\n"))
        .collect()
}

/// Mengurutkan transaksi dari yang terbaru.
///
/// Tanggal terbaru di atas, transaksi tanpa tanggal di paling bawah. Kalau
/// tanggalnya sama, yang dicatat paling akhir tampil duluan.
pub fn urut_terbaru(daftar: &mut [Transaksi]) {
    let urut: Vec<Transaksi> = posisi_terbaru(daftar)
        .into_iter()
        .map(|i| daftar[i].clone())
        .collect();
    daftar.clone_from_slice(&urut);
}

/// Posisi asli tiap transaksi, dalam urutan [`urut_terbaru`].
pub(crate) fn posisi_terbaru(daftar: &[Transaksi]) -> Vec<usize> {
    // Mulai dari yang terakhir dicatat. sort_by stabil, jadi urutan itu tetap
    // terjaga untuk tanggal yang sama.
    let mut posisi: Vec<usize> = (0..daftar.len()).rev().collect();
    // Untuk Option, None < Some(_), jadi urutan menurun menaruh None di bawah.
    posisi.sort_by(|&a, &b| daftar[b].tanggal.cmp(&daftar[a].tanggal));
    posisi
}

/// Membuat tabel teks, satu baris per transaksi, dengan kolom yang rata.
///
/// Kolom: nomor (dari 1, rata kanan), tanggal (atau "-"), keterangan, jumlah (rata kanan), kategori.
pub fn tabel(daftar: &[Transaksi]) -> String {
    let tanggal: Vec<&str> = daftar
        .iter()
        .map(|t| t.tanggal.as_deref().unwrap_or("-"))
        .collect();
    // Pemasukan diberi "+" supaya terbedakan dari pengeluaran.
    let jumlah: Vec<String> = daftar
        .iter()
        .map(|t| match t.jenis {
            Jenis::Pemasukan => format!("+{}", format_rupiah(t.jumlah)),
            Jenis::Pengeluaran => format_rupiah(t.jumlah),
        })
        .collect();

    // Lebar kolom dihitung dalam karakter, bukan byte, supaya huruf seperti
    // "é" tidak membuat kolom bergeser.
    let lebar =
        |teks: &mut dyn Iterator<Item = &str>| teks.map(|s| s.chars().count()).max().unwrap_or(0);
    let w_tgl = lebar(&mut tanggal.iter().copied());
    let w_ket = lebar(&mut daftar.iter().map(|t| t.keterangan.as_str()));
    let w_jml = lebar(&mut jumlah.iter().map(String::as_str));

    let w_no = daftar.len().to_string().len();

    let mut hasil = String::new();
    for (i, ((t, tgl), jml)) in daftar.iter().zip(&tanggal).zip(&jumlah).enumerate() {
        let baris = format!(
            "{no:>w_no$}  {tgl:<w_tgl$}  {ket:<w_ket$}  {jml:>w_jml$}  {kat}",
            no = i + 1,
            ket = t.keterangan,
            kat = t.kategori
        );
        hasil.push_str(baris.trim_end());
        hasil.push('\n');
    }
    hasil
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

    fn catat(keterangan: &str, jumlah: i64, tanggal: Option<&str>, kategori: &str) -> Transaksi {
        let mut t = Transaksi::pengeluaran(keterangan, jumlah);
        t.tanggal = tanggal.map(str::to_string);
        t.kategori = kategori.to_string();
        t
    }

    #[test]
    fn urut_terbaru_tanpa_tanggal_di_bawah_dan_tanggal_sama_terakhir_dulu() {
        let mut daftar = vec![
            catat("kopi", 25_000, Some("2026-12-07"), "makanan"),
            catat("parkir", 2_000, None, "transport"),
            catat("pulsa", 50_000, Some("2026-11-30"), "tagihan"),
            catat("bensin", 20_000, Some("2026-12-07"), "transport"),
            catat("roti", 10_000, Some("2026-12-21"), "makanan"),
        ];

        urut_terbaru(&mut daftar);

        let urutan: Vec<&str> = daftar.iter().map(|t| t.keterangan.as_str()).collect();
        assert_eq!(urutan, ["roti", "bensin", "kopi", "pulsa", "parkir"]);
    }

    #[test]
    fn tabel_kolomnya_rata() {
        let daftar = vec![
            catat("bensin", 20_000, Some("2026-12-07"), "transport"),
            catat("kopi susu", 1_500_000, None, "makanan"),
        ];

        assert_eq!(
            tabel(&daftar),
            "1  2026-12-07  bensin        Rp20.000  transport\n\
             2  -           kopi susu  Rp1.500.000  makanan\n"
        );
    }

    #[test]
    fn tabel_menandai_pemasukan() {
        let mut gaji = catat("gaji", 5_000_000, Some("2026-12-25"), "lainnya");
        gaji.jenis = Jenis::Pemasukan;
        assert_eq!(
            tabel(&[gaji]),
            "1  2026-12-25  gaji  +Rp5.000.000  lainnya\n"
        );
    }

    #[test]
    fn tabel_total_jumlahnya_rata_kanan() {
        let total = [
            ("2026-11".to_string(), 90_000),
            ("2026-12".to_string(), 1_386_300),
        ];
        assert_eq!(
            tabel_total(&total),
            "2026-11     Rp90.000\n2026-12  Rp1.386.300\n"
        );
    }

    #[test]
    fn tabel_kosong() {
        assert_eq!(tabel(&[]), "");
    }
}
