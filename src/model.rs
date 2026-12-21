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
    fn cari_barang() {
        let products = vec![kopi()];
        assert!(find(&products, "899").is_some());
        assert!(find(&products, "susu").is_some());
        assert!(find(&products, "teh").is_none());
        assert!(find(&products, " ").is_none());
    }
}
