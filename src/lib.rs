mod jenis;
mod kategori;
mod laporan;
mod penyimpanan;
mod rupiah;
mod tanggal;
mod transaksi;

pub use jenis::tebak_jenis;
pub use kategori::tebak_kategori;
pub use laporan::{tabel, tabel_total, total_bulan, urut_terbaru};
pub use penyimpanan::{hapus, muat, muat_atau_kosong, simpan, tambah};
pub use rupiah::format_rupiah;
pub use tanggal::parse_pada;
pub use transaksi::{Jenis, Transaksi};

/// Angka polos (tanpa Rp, akhiran, atau pemisah ribuan) di bawah batas ini
/// dianggap jumlah, bukan nominal.
const BATAS_ANGKA_POLOS: i64 = 100;

/// Kata satuan. Angka tanpa tanda uang di depannya adalah jumlah barang,
/// misalnya "150 lembar", jadi tidak dibaca sebagai nominal.
///
/// "jam" dan "hari" sengaja tidak ada, karena "parkir 5000 jam 8" dan
/// "parkir 5000 hari senin" menyebut waktu, bukan jumlah.
const SATUAN: &[&str] = &[
    "lembar", "pcs", "buah", "biji", "porsi", "bungkus", "botol", "gram", "gr", "kg", "ml",
    "liter", "meter", "km", "orang",
];

/// Keterangan yang dipakai kalau teks hanya berisi nominal, misalnya "25rb".
const KETERANGAN_DEFAULT: &str = "lainnya";

/// Mengubah teks bebas seperti "kopi 25rb" menjadi `Transaksi`.
///
/// Mengembalikan `None` kalau teks tidak mengandung nominal. `tanggal` selalu
/// kosong; pakai [`parse_pada`] untuk mengisinya.
pub fn parse(teks: &str) -> Option<Transaksi> {
    // Gabungkan akhiran yang terpisah spasi dengan angka sebelumnya,
    // supaya "kopi 25 rb" dibaca sama seperti "kopi 25rb".
    let mut kata_kata: Vec<String> = Vec::new();
    for kata in teks.split_whitespace() {
        if let Some(sebelum) = kata_kata.last_mut()
            && pengali_akhiran(buang_tanda_baca_akhir(&kata.to_lowercase())).is_some()
            && sebelum.ends_with(|c: char| c.is_ascii_digit())
        {
            sebelum.push_str(kata);
            continue;
        }
        kata_kata.push(kata.to_string());
    }

    // Baca setiap kata sebagai calon nominal: (posisi, nilai, bertanda).
    let calon: Vec<(usize, i64, bool)> = kata_kata
        .iter()
        .enumerate()
        .filter_map(|(i, kata)| {
            let (nilai, mut bertanda) = parse_nominal(kata)?;
            // "Rp 150.000" (dengan spasi): angka setelah kata "Rp" juga bertanda.
            if i > 0 && adalah_rp(&kata_kata[i - 1]) {
                bertanda = true;
            }
            // Angka polos yang kecil ("makan 2 orang") lebih mungkin jumlah
            // barang/orang daripada uang, karena tidak ada harga di bawah Rp100.
            if !bertanda && nilai < BATAS_ANGKA_POLOS {
                return None;
            }
            // "beli 150 lembar 45000": 150 adalah jumlah barang.
            if !bertanda && kata_kata.get(i + 1).is_some_and(|kata| adalah_satuan(kata)) {
                return None;
            }
            Some((i, nilai, bertanda))
        })
        .collect();

    // Utamakan angka yang jelas-jelas uang (pakai Rp / rb / k / jt),
    // supaya "beli 2 kopi 50rb" mengambil 50rb, bukan 2.
    let (posisi, nominal, _) = calon
        .iter()
        .find(|(_, _, bertanda)| *bertanda)
        .or_else(|| calon.first())
        .copied()?;

    // Sisa kata (selain nominal dan "Rp" yang berdiri sendiri) jadi keterangan.
    let mut keterangan = kata_kata
        .iter()
        .enumerate()
        .filter(|(i, kata)| *i != posisi && !adalah_rp(kata))
        .map(|(_, kata)| kata.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    if keterangan.is_empty() {
        keterangan = KETERANGAN_DEFAULT.to_string();
    }

    let mut transaksi = Transaksi::pengeluaran(&keterangan, nominal);
    transaksi.kategori = tebak_kategori(&keterangan);
    transaksi.jenis = tebak_jenis(&keterangan);
    Some(transaksi)
}

/// Apakah kata ini hanya "Rp" / "Rp." / "Rp:" tanpa angka?
fn adalah_rp(kata: &str) -> bool {
    let kata = kata.to_lowercase();
    kata.trim_end_matches(['.', ':']) == "rp"
}

/// Apakah kata ini satuan seperti "lembar" atau "kg"?
fn adalah_satuan(kata: &str) -> bool {
    SATUAN.contains(&buang_tanda_baca_akhir(&kata.to_lowercase()))
}

/// Membuang tanda baca di ujung kata, misalnya "25rb." -> "25rb" dan
/// "20.000,-" -> "20.000".
fn buang_tanda_baca_akhir(kata: &str) -> &str {
    kata.trim_end_matches(['.', ',', '!', '?', ';', ':', '-'])
}

/// Pengali untuk akhiran nominal (huruf kecil), misalnya "rb" -> 1.000.
fn pengali_akhiran(akhiran: &str) -> Option<i64> {
    match akhiran {
        "k" | "rb" | "ribu" => Some(1_000),
        "jt" | "juta" => Some(1_000_000),
        _ => None,
    }
}

/// Membaca satu kata sebagai nominal, misalnya "25rb", "1,5jt", "Rp.150.000".
///
/// Mengembalikan (nilai, bertanda). `bertanda` bernilai true kalau kata itu
/// jelas uang karena memakai "Rp" atau akhiran seperti "rb"/"jt".
fn parse_nominal(kata: &str) -> Option<(i64, bool)> {
    let kata = kata.to_lowercase();
    // "kopi 25rb." -> titik di akhir kalimat bukan bagian dari nominal.
    let kata = buang_tanda_baca_akhir(&kata);

    // Buang awalan "rp", juga variasi "rp." dan "rp:".
    let (kata, ada_rp) = match kata.strip_prefix("rp") {
        Some(sisa) => (sisa.trim_start_matches(['.', ':']), true),
        None => (kata, false),
    };

    // Nominal harus diawali angka.
    if !kata.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }

    // Pisahkan bagian angka di depan dan akhiran huruf di belakang.
    let batas = kata
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(kata.len());
    let (bagian_angka, akhiran) = kata.split_at(batas);

    // Akhiran tidak dikenal berarti kata ini bukan nominal.
    let pengali: i64 = if akhiran.is_empty() {
        1
    } else {
        pengali_akhiran(akhiran)?
    };

    // Pecah berdasarkan titik/koma: "1.250.000" -> ["1", "250", "000"].
    let mut kelompok: Vec<&str> = bagian_angka.split(['.', ',']).collect();

    // Kelompok terakhir yang panjangnya bukan 3 digit dianggap desimal:
    // "1,5jt" -> 1 koma 5, "150.000,50" -> 150000 koma 50.
    // Sedangkan "150.000" -> semua kelompok 3 digit, jadi pemisah ribuan.
    let desimal = if kelompok.len() > 1 && kelompok.last()?.len() != 3 {
        kelompok.pop()
    } else {
        None
    };

    let bulat: String = kelompok.concat();
    let bulat: i64 = bulat.parse().ok()?;
    let mut nilai = bulat.checked_mul(pengali)?;

    // Tambahkan bagian desimal, dibulatkan ke bawah ke rupiah terdekat.
    if let Some(d) = desimal.filter(|d| !d.is_empty()) {
        let pembagi = 10_i64.checked_pow(d.len() as u32)?;
        let pecahan: i64 = d.parse().ok()?;
        nilai = nilai.checked_add(pecahan.checked_mul(pengali)? / pembagi)?;
    }

    // Pemisah ribuan ("50.000") juga tanda jelas bahwa angka itu uang.
    let ada_pemisah_ribuan = kelompok.len() > 1;

    Some((nilai, ada_rp || pengali > 1 || ada_pemisah_ribuan))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transaksi(keterangan: &str, jumlah: i64) -> Option<Transaksi> {
        let mut t = Transaksi::pengeluaran(keterangan, jumlah);
        t.kategori = tebak_kategori(keterangan);
        Some(t)
    }

    #[test]
    fn ribuan_dengan_rb() {
        assert_eq!(parse("kopi 25rb"), transaksi("kopi", 25_000));
    }

    #[test]
    fn ribuan_dengan_k() {
        assert_eq!(parse("makan 30k"), transaksi("makan", 30_000));
    }

    #[test]
    fn variasi_akhiran_k() {
        assert_eq!(parse("kopi 25k"), transaksi("kopi", 25_000));
        assert_eq!(parse("kopi 25K"), transaksi("kopi", 25_000));
        assert_eq!(parse("kopi 25 k"), transaksi("kopi", 25_000));
    }

    #[test]
    fn jutaan_dengan_jt() {
        assert_eq!(parse("laptop 1jt"), transaksi("laptop", 1_000_000));
    }

    #[test]
    fn format_rupiah_di_depan() {
        assert_eq!(
            parse("Rp150.000 transfer ke budi"),
            transaksi("transfer ke budi", 150_000)
        );
    }

    #[test]
    fn tanpa_nominal_menghasilkan_none() {
        assert_eq!(parse("makan siang"), None);
    }

    #[test]
    fn desimal_dengan_koma_dan_titik() {
        assert_eq!(parse("hp 1,5jt"), transaksi("hp", 1_500_000));
        assert_eq!(parse("hp 1.5jt"), transaksi("hp", 1_500_000));
        assert_eq!(parse("bensin 2,25rb"), transaksi("bensin", 2_250));
    }

    #[test]
    fn rp_dengan_titik_atau_spasi() {
        assert_eq!(parse("Rp.50.000 pulsa"), transaksi("pulsa", 50_000));
        assert_eq!(parse("pulsa Rp 50.000"), transaksi("pulsa", 50_000));
    }

    #[test]
    fn sen_dibuang() {
        assert_eq!(parse("listrik Rp150.000,50"), transaksi("listrik", 150_000));
    }

    #[test]
    fn angka_bertanda_lebih_diutamakan() {
        assert_eq!(parse("beli 2 kopi 50rb"), transaksi("beli 2 kopi", 50_000));
    }

    #[test]
    fn angka_polos_tetap_terbaca() {
        assert_eq!(parse("parkir 5000"), transaksi("parkir", 5_000));
    }

    #[test]
    fn akhiran_terpisah_spasi() {
        assert_eq!(parse("kopi 25 rb"), transaksi("kopi", 25_000));
        assert_eq!(parse("makan 30 ribu"), transaksi("makan", 30_000));
        assert_eq!(parse("laptop 5 jt"), transaksi("laptop", 5_000_000));
    }

    #[test]
    fn tanda_baca_di_akhir_diabaikan() {
        assert_eq!(parse("kopi 25rb."), transaksi("kopi", 25_000));
        assert_eq!(parse("kopi 25rb!"), transaksi("kopi", 25_000));
        assert_eq!(parse("kopi 25 rb."), transaksi("kopi", 25_000));
        assert_eq!(parse("pulsa Rp50.000,"), transaksi("pulsa", 50_000));
    }

    #[test]
    fn harga_dengan_koma_strip() {
        assert_eq!(parse("bensin 20.000,-"), transaksi("bensin", 20_000));
        assert_eq!(parse("bensin Rp20.000,-"), transaksi("bensin", 20_000));
        assert_eq!(parse("kopi 25rb - es"), transaksi("kopi - es", 25_000));
    }

    #[test]
    fn angka_ribuan_dengan_titik_lebih_diutamakan() {
        assert_eq!(
            parse("beli 2 kopi 50.000"),
            transaksi("beli 2 kopi", 50_000)
        );
        assert_eq!(
            parse("beli 100 lembar 50.000"),
            transaksi("beli 100 lembar", 50_000)
        );
    }

    #[test]
    fn angka_polos_kecil_bukan_nominal() {
        assert_eq!(parse("makan 2 orang"), None);
        assert_eq!(
            parse("beli 3 porsi 45000"),
            transaksi("beli 3 porsi", 45_000)
        );
        // Kalau memakai Rp, angka kecil tetap dianggap uang.
        assert_eq!(parse("tip Rp 50"), transaksi("tip", 50));
    }

    #[test]
    fn angka_sebelum_satuan_bukan_nominal() {
        assert_eq!(
            parse("beli 150 lembar 45000"),
            transaksi("beli 150 lembar", 45_000)
        );
        assert_eq!(
            parse("gula 500 Gram, 9000"),
            transaksi("gula 500 Gram,", 9_000)
        );
        assert_eq!(parse("parkir 2000 2 jam"), transaksi("parkir 2 jam", 2_000));
        assert_eq!(parse("beli 150 lembar"), None);
        // Yang jelas uang tetap terbaca walaupun diikuti satuan.
        assert_eq!(parse("kain 50rb meter"), transaksi("kain meter", 50_000));
    }

    #[test]
    fn angka_sebelum_kata_waktu_tetap_nominal() {
        assert_eq!(parse("parkir 5000 jam 8"), transaksi("parkir jam 8", 5_000));
        assert_eq!(
            parse("parkir 5000 hari senin"),
            transaksi("parkir hari senin", 5_000)
        );
    }

    #[test]
    fn gaji_jadi_pemasukan() {
        let gaji = parse("terima gaji 5jt").unwrap();
        assert_eq!(gaji.jumlah, 5_000_000);
        assert_eq!(gaji.jenis, Jenis::Pemasukan);
        assert_eq!(parse("kopi 25rb").unwrap().jenis, Jenis::Pengeluaran);
    }

    #[test]
    fn tanpa_keterangan_jadi_lainnya() {
        assert_eq!(parse("25rb"), transaksi("lainnya", 25_000));
    }

    #[test]
    fn angka_kebesaran_tidak_crash() {
        assert_eq!(parse("99999999999999jt"), None);
    }
}
