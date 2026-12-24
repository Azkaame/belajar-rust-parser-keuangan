//! Menampilkan jumlah uang dalam format Rupiah.

/// Mengubah jumlah rupiah menjadi teks seperti "Rp25.000".
///
/// Titik dipakai sebagai pemisah ribuan. Jumlah negatif diberi tanda minus
/// di depan, misalnya "-Rp5.000".
pub fn format_rupiah(jumlah: i64) -> String {
    // unsigned_abs supaya i64::MIN tidak overflow saat dibuat positif.
    let angka = jumlah.unsigned_abs().to_string();

    // Sisipkan titik setiap 3 digit, dihitung dari kanan.
    let mut hasil = String::new();
    for (i, digit) in angka.chars().enumerate() {
        if i > 0 && (angka.len() - i).is_multiple_of(3) {
            hasil.push('.');
        }
        hasil.push(digit);
    }

    let tanda = if jumlah < 0 { "-" } else { "" };
    format!("{tanda}Rp{hasil}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_rupiah_dengan_pemisah_ribuan() {
        assert_eq!(format_rupiah(0), "Rp0");
        assert_eq!(format_rupiah(500), "Rp500");
        assert_eq!(format_rupiah(999), "Rp999");
        assert_eq!(format_rupiah(25_000), "Rp25.000");
        assert_eq!(format_rupiah(1_500_000), "Rp1.500.000");
        assert_eq!(format_rupiah(-5_000), "-Rp5.000");
        assert_eq!(format_rupiah(i64::MIN), "-Rp9.223.372.036.854.775.808");
    }
}
