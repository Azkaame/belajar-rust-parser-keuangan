//! Membaca kata keterangan waktu seperti "kemarin" dan "hari ini".

use chrono::{Days, NaiveDate};

use crate::{Transaksi, buang_tanda_baca_akhir, parse};

/// Kata waktu dan selisih harinya dari hari ini.
///
/// Yang lebih panjang ditulis dulu, supaya "kemarin lusa" tidak terbaca
/// sebagai "kemarin".
const KATA_WAKTU: &[(&[&str], u64)] = &[
    (&["kemarin", "lusa"], 2),
    (&["kemarin"], 1),
    (&["hari", "ini"], 0),
];

/// Seperti [`parse`], tapi `tanggal` ikut diisi.
///
/// "kemarin", "kemarin lusa", dan "hari ini" dihitung dari `hari_ini`, lalu
/// dibuang dari keterangan. Tanpa kata waktu, tanggalnya `hari_ini`.
///
/// `hari_ini` jadi parameter supaya hasilnya tidak bergantung jam komputer.
pub fn parse_pada(teks: &str, hari_ini: NaiveDate) -> Option<Transaksi> {
    let (sisa, mundur) = pisahkan_kata_waktu(teks);
    let mut transaksi = parse(&sisa)?;
    let tanggal = hari_ini.checked_sub_days(Days::new(mundur))?;
    transaksi.tanggal = Some(tanggal.to_string());
    Some(transaksi)
}

/// Membuang kata waktu pertama dari teks dan mengembalikan selisih harinya.
fn pisahkan_kata_waktu(teks: &str) -> (String, u64) {
    let mut kata_kata: Vec<&str> = teks.split_whitespace().collect();
    let polos: Vec<String> = kata_kata
        .iter()
        .map(|kata| buang_tanda_baca_akhir(&kata.to_lowercase()).to_string())
        .collect();

    for (frasa, mundur) in KATA_WAKTU {
        if let Some(i) = polos.windows(frasa.len()).position(|w| w == *frasa) {
            kata_kata.drain(i..i + frasa.len());
            return (kata_kata.join(" "), *mundur);
        }
    }
    (teks.to_string(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mem-parse pada tanggal tertentu, lalu mengambil (keterangan, jumlah, tanggal).
    fn baca(teks: &str, hari_ini: &str) -> Option<(String, i64, String)> {
        let t = parse_pada(teks, hari_ini.parse().unwrap())?;
        Some((t.keterangan, t.jumlah, t.tanggal?))
    }

    fn hasil(keterangan: &str, jumlah: i64, tanggal: &str) -> Option<(String, i64, String)> {
        Some((keterangan.to_string(), jumlah, tanggal.to_string()))
    }

    #[test]
    fn kemarin_mengisi_tanggal_dan_dibuang_dari_keterangan() {
        let hari_ini = "2026-12-15";
        let kemarin = hasil("jajan", 15_000, "2026-12-14");
        assert_eq!(baca("jajan 15rb kemarin", hari_ini), kemarin);
        assert_eq!(baca("Kemarin, jajan 15rb", hari_ini), kemarin);
        assert_eq!(
            baca("jajan 15rb kemarin lusa", hari_ini),
            hasil("jajan", 15_000, "2026-12-13")
        );
    }

    #[test]
    fn hari_ini_dan_tanpa_kata_waktu_memakai_hari_ini() {
        let hari_ini = "2026-12-15";
        let sekarang = hasil("jajan", 15_000, "2026-12-15");
        assert_eq!(baca("jajan hari ini 15rb", hari_ini), sekarang);
        assert_eq!(baca("jajan 15rb", hari_ini), sekarang);
        // "hari" tanpa "ini" bukan kata waktu.
        assert_eq!(
            baca("parkir 2 hari 15rb", hari_ini),
            hasil("parkir 2 hari", 15_000, "2026-12-15")
        );
    }

    #[test]
    fn kemarin_melewati_batas_bulan_dan_tahun() {
        assert_eq!(
            baca("kopi 25rb kemarin", "2027-01-01"),
            hasil("kopi", 25_000, "2026-12-31")
        );
        // 2028 tahun kabisat.
        assert_eq!(
            baca("kopi 25rb kemarin", "2028-03-01"),
            hasil("kopi", 25_000, "2028-02-29")
        );
    }

    #[test]
    fn tanpa_nominal_tetap_none() {
        assert_eq!(baca("jajan kemarin", "2026-12-15"), None);
    }
}
