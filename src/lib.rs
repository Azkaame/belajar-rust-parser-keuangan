/// Satu transaksi hasil parsing dari teks bebas.
#[derive(Debug, PartialEq)]
pub struct Transaksi {
    pub keterangan: String,
    pub nominal: i64,
}

/// Mengubah teks bebas seperti "kopi 25rb" menjadi `Transaksi`.
///
/// Mengembalikan `None` kalau teks tidak mengandung nominal.
pub fn parse(teks: &str) -> Option<Transaksi> {
    let kata_kata: Vec<&str> = teks.split_whitespace().collect();

    // Baca setiap kata sebagai calon nominal: (posisi, nilai, bertanda).
    let calon: Vec<(usize, i64, bool)> = kata_kata
        .iter()
        .enumerate()
        .filter_map(|(i, kata)| {
            let (nilai, mut bertanda) = parse_nominal(kata)?;
            // "Rp 150.000" (dengan spasi): angka setelah kata "Rp" juga bertanda.
            if i > 0 && adalah_rp(kata_kata[i - 1]) {
                bertanda = true;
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
    let keterangan = kata_kata
        .iter()
        .enumerate()
        .filter(|(i, kata)| *i != posisi && !adalah_rp(kata))
        .map(|(_, kata)| *kata)
        .collect::<Vec<_>>()
        .join(" ");

    Some(Transaksi {
        keterangan,
        nominal,
    })
}

/// Apakah kata ini hanya "Rp" / "Rp." / "Rp:" tanpa angka?
fn adalah_rp(kata: &str) -> bool {
    let kata = kata.to_lowercase();
    kata.trim_end_matches(['.', ':']) == "rp"
}

/// Membaca satu kata sebagai nominal, misalnya "25rb", "1,5jt", "Rp.150.000".
///
/// Mengembalikan (nilai, bertanda). `bertanda` bernilai true kalau kata itu
/// jelas uang karena memakai "Rp" atau akhiran seperti "rb"/"jt".
fn parse_nominal(kata: &str) -> Option<(i64, bool)> {
    let kata = kata.to_lowercase();

    // Buang awalan "rp", juga variasi "rp." dan "rp:".
    let (kata, ada_rp) = match kata.strip_prefix("rp") {
        Some(sisa) => (sisa.trim_start_matches(['.', ':']), true),
        None => (kata.as_str(), false),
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

    let pengali: i64 = match akhiran {
        "" => 1,
        "k" | "rb" | "ribu" => 1_000,
        "jt" | "juta" => 1_000_000,
        _ => return None, // akhiran tidak dikenal, berarti bukan nominal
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

    Some((nilai, ada_rp || pengali > 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transaksi(keterangan: &str, nominal: i64) -> Option<Transaksi> {
        Some(Transaksi {
            keterangan: keterangan.to_string(),
            nominal,
        })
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
    fn angka_kebesaran_tidak_crash() {
        assert_eq!(parse("99999999999999jt"), None);
    }
}
