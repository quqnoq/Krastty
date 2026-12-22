#[cfg(feature = "web")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "web", derive(Serialize, Deserialize))]
pub struct Product {
    pub id: String,
    pub barcode: String,
    pub nama: String,
    pub harga: i64,
    pub stok: i64,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "web", derive(Serialize, Deserialize))]
pub struct Line {
    #[cfg_attr(feature = "web", serde(default))]
    pub id: String,
    pub nama: String,
    pub harga: i64,
    pub qty: i64,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "web", derive(Serialize, Deserialize))]
pub struct Transaction {
    pub id: String,
    pub waktu: String,
    pub items: Vec<Line>,
    pub total: i64,
    pub bayar: i64,
    pub kembalian: i64,
}

pub fn rupiah(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    let sign = if n < 0 { "-" } else { "" };
    format!("Rp {sign}{out}")
}

pub fn total(cart: &[Line]) -> i64 {
    cart.iter().map(|l| l.harga * l.qty).sum()
}

pub fn count(cart: &[Line]) -> i64 {
    cart.iter().map(|l| l.qty).sum()
}

pub fn change_qty(cart: &mut Vec<Line>, product: &Product, delta: i64) -> Result<(), String> {
    let index = cart.iter().position(|l| l.id == product.id);
    let next = index.map_or(0, |i| cart[i].qty) + delta;
    if delta > 0 && next > product.stok {
        return Err(if product.stok <= 0 {
            format!("Stok \"{}\" sedang habis.", product.nama)
        } else {
            format!("Stok \"{}\" hanya tersisa {}.", product.nama, product.stok)
        });
    }
    match index {
        Some(i) if next <= 0 => {
            cart.remove(i);
        }
        Some(i) => cart[i].qty = next,
        None if next > 0 => cart.push(Line {
            id: product.id.clone(),
            nama: product.nama.clone(),
            harga: product.harga,
            qty: next,
        }),
        None => {}
    }
    Ok(())
}

/// Uang bayar 0 dianggap uang pas.
pub fn checkout(
    products: &mut [Product],
    cart: &[Line],
    paid: i64,
    id: String,
    waktu: String,
) -> Result<Transaction, String> {
    if cart.is_empty() {
        return Err("Keranjang masih kosong.".into());
    }
    let total = total(cart);
    let bayar = if paid > 0 { paid } else { total };
    if bayar < total {
        return Err("Uang bayar kurang dari total belanja.".into());
    }
    for line in cart {
        if let Some(p) = products.iter_mut().find(|p| p.id == line.id) {
            p.stok = (p.stok - line.qty).max(0);
        }
    }
    Ok(Transaction {
        id,
        waktu,
        items: cart.to_vec(),
        total,
        bayar,
        kembalian: bayar - total,
    })
}

pub fn find<'a>(products: &'a [Product], query: &str) -> Option<&'a Product> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    products
        .iter()
        .find(|p| p.barcode.to_lowercase() == q)
        .or_else(|| products.iter().find(|p| p.nama.to_lowercase().contains(&q)))
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, hh] = v;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            v = [
                t1.wrapping_add(s0).wrapping_add(maj),
                a,
                b,
                c,
                d.wrapping_add(t1),
                e,
                f,
                g,
            ];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hasil: "s1$salt$hash".
pub fn hash_password(password: &str, salt: &str) -> String {
    let salt = hex(&sha256(salt.as_bytes())[..16]);
    derive(&salt, password)
}

fn derive(salt: &str, password: &str) -> String {
    let mut h = sha256(format!("{salt}{password}").as_bytes());
    for _ in 0..20_000 {
        let mut data = h.to_vec();
        data.extend_from_slice(password.as_bytes());
        h = sha256(&data);
    }
    format!("s1${salt}${}", hex(&h))
}

/// Menerima juga password polos dari versi lama.
pub fn password_matches(stored: &str, password: &str) -> bool {
    let mut parts = stored.split('$');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("s1"), Some(salt), Some(_)) if salt.len() == 32 => stored == derive(salt, password),
        _ => stored == password,
    }
}

/// Lebar 32 karakter untuk kertas struk 58 mm.
fn row(left: &str, right: &str) -> String {
    let gap = 32usize.saturating_sub(left.len() + right.len()).max(1);
    format!("{left}{}{right}", " ".repeat(gap))
}

pub fn receipt(store: &str, t: &Transaction) -> String {
    let line = "-".repeat(32);
    let mut out = vec![store.to_string(), t.waktu.clone(), line.clone()];
    for i in &t.items {
        out.push(i.nama.clone());
        out.push(row(
            &format!("  {} x {}", i.qty, rupiah(i.harga)),
            &rupiah(i.qty * i.harga),
        ));
    }
    out.push(line.clone());
    out.push(row("Total", &rupiah(t.total)));
    out.push(row("Bayar", &rupiah(t.bayar)));
    out.push(row("Kembali", &rupiah(t.kembalian)));
    out.push(line);
    out.push("Terima kasih".into());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kopi() -> Product {
        Product {
            id: "p1".into(),
            barcode: "899".into(),
            nama: "Kopi Susu".into(),
            harga: 5000,
            stok: 2,
        }
    }

    #[test]
    fn format_rupiah() {
        assert_eq!(rupiah(0), "Rp 0");
        assert_eq!(rupiah(13500), "Rp 13.500");
        assert_eq!(rupiah(1_000_000), "Rp 1.000.000");
    }

    #[test]
    fn keranjang_dibatasi_stok() {
        let mut cart = Vec::new();
        assert!(change_qty(&mut cart, &kopi(), 1).is_ok());
        assert!(change_qty(&mut cart, &kopi(), 1).is_ok());
        assert!(change_qty(&mut cart, &kopi(), 1).is_err());
        assert_eq!(total(&cart), 10000);
        change_qty(&mut cart, &kopi(), -2).unwrap();
        assert!(cart.is_empty());
    }

    #[test]
    fn transaksi_mengurangi_stok() {
        let mut products = vec![kopi()];
        let mut cart = Vec::new();
        change_qty(&mut cart, &kopi(), 1).unwrap();
        assert!(checkout(&mut products, &cart, 1000, "a".into(), "b".into()).is_err());
        assert_eq!(products[0].stok, 2);
        let t = checkout(&mut products, &cart, 10000, "a".into(), "b".into()).unwrap();
        assert_eq!(t.kembalian, 5000);
        assert_eq!(products[0].stok, 1);
        assert!(receipt("Toko", &t).contains("Kembali"));
    }

    #[test]
    fn hash_sha256() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(&[b'a'; 100])),
            "2816597888e4a0d3a36b82b83316ab32680eb8f00f8cd3b904d681246d285a0e"
        );
    }

    #[test]
    fn password_di_hash() {
        let h = hash_password("rahasia1", "a@b.c1");
        assert!(!h.contains("rahasia1"));
        assert!(password_matches(&h, "rahasia1"));
        assert!(!password_matches(&h, "rahasia2"));
        assert!(!password_matches(&h, &h));
        assert!(password_matches("lama123", "lama123"));
    }

    #[test]
    fn cari_barang() {
        let products = vec![kopi()];
        assert!(find(&products, "899").is_some());
        assert!(find(&products, "susu").is_some());
        assert!(find(&products, "teh").is_none());
        assert!(find(&products, " ").is_none());
    }
}
