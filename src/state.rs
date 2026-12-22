use dioxus::prelude::*;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::bridge;
use crate::model::{self, rupiah, Line, Product, Transaction};

const SESSION: &str = "krastty_user";
const USERS: &str = "krastty_users";
const PRODUCTS: &str = "krastty_products";
const HISTORY: &str = "krastty_history";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub store: String,
    pub email: String,
}

#[derive(Serialize, Deserialize)]
struct User {
    store: String,
    email: String,
    password: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Kasir,
    Stok,
    Riwayat,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Scan {
    Off,
    Kasir,
    Stok,
}

fn load<T: DeserializeOwned>(key: &str) -> Option<T> {
    bridge::storage_get(key).and_then(|s| serde_json::from_str(&s).ok())
}

fn save<T: Serialize + ?Sized>(key: &str, value: &T) {
    if let Ok(s) = serde_json::to_string(value) {
        bridge::storage_set(key, &s);
    }
}

fn account_key(base: &str, email: &str) -> String {
    format!("{base}:{email}")
}

// Data versi lama (tanpa akun) dipindahkan ke akun pertama yang membukanya.
fn load_account<T: DeserializeOwned + Serialize>(base: &str, email: &str) -> Option<T> {
    let key = account_key(base, email);
    if let Some(value) = load(&key) {
        return Some(value);
    }
    let old: T = load(base)?;
    save(&key, &old);
    bridge::storage_remove(base);
    Some(old)
}

fn products_of(session: Option<&Session>) -> Vec<Product> {
    session
        .and_then(|s| load_account(PRODUCTS, &s.email))
        .unwrap_or_else(default_products)
}

fn history_of(session: Option<&Session>) -> Vec<Transaction> {
    session
        .and_then(|s| load_account(HISTORY, &s.email))
        .unwrap_or_default()
}

fn default_products() -> Vec<Product> {
    [
        ("p1", "8991002101234", "Kopi Susu", 5000, 24),
        ("p2", "8992761136024", "Air Mineral 600ml", 4000, 30),
        ("p3", "8998866200578", "Mie Goreng", 3500, 40),
    ]
    .into_iter()
    .map(|(id, barcode, nama, harga, stok)| Product {
        id: id.into(),
        barcode: barcode.into(),
        nama: nama.into(),
        harga,
        stok,
    })
    .collect()
}

#[derive(Clone, Copy, PartialEq)]
pub struct App {
    pub session: Signal<Option<Session>>,
    pub products: Signal<Vec<Product>>,
    pub history: Signal<Vec<Transaction>>,
    pub cart: Signal<Vec<Line>>,
    pub paid: Signal<String>,
    pub page: Signal<Page>,
    pub scan: Signal<Scan>,
    pub status: Signal<(bool, String)>,
}

impl App {
    pub fn use_new() -> Self {
        let session: Signal<Option<Session>> = use_signal(|| load(SESSION));
        let cart: Signal<Vec<Line>> = use_signal(Vec::new);
        // Setiap keranjang berubah, layar pembeli ikut diperbarui.
        use_effect(move || {
            let cart = cart.read();
            if let Some(s) = session.read().as_ref() {
                let data = serde_json::json!({
                    "store": s.store,
                    "items": *cart,
                    "total": model::total(&cart),
                });
                bridge::publish_cart(&data.to_string());
            }
        });
        App {
            session,
            products: use_signal(|| products_of(session.peek().as_ref())),
            history: use_signal(|| history_of(session.peek().as_ref())),
            cart,
            paid: use_signal(String::new),
            page: use_signal(|| Page::Kasir),
            scan: use_signal(|| Scan::Off),
            status: use_signal(|| (true, String::new())),
        }
    }

    pub fn register(self, store: &str, email: &str, password: &str) -> Result<(), &'static str> {
        let store = store.trim();
        let email = email.trim().to_lowercase();
        if store.is_empty() {
            return Err("Isi nama toko atau warung terlebih dahulu.");
        }
        if email.is_empty() || password.chars().count() < 6 {
            return Err("Isi email dan password minimal 6 karakter.");
        }
        let mut users: Vec<User> = load(USERS).unwrap_or_default();
        if users.iter().any(|u| u.email == email) {
            return Err("Email sudah terdaftar. Silakan masuk.");
        }
        users.push(User {
            store: store.into(),
            email: email.clone(),
            password: model::hash_password(password, &format!("{email}{}", bridge::now_millis())),
        });
        save(USERS, &users);
        self.start(Session {
            store: store.into(),
            email,
        });
        Ok(())
    }

    pub fn login(self, email: &str, password: &str) -> Result<(), &'static str> {
        let email = email.trim().to_lowercase();
        let mut users: Vec<User> = load(USERS).unwrap_or_default();
        let index = users
            .iter()
            .position(|u| u.email == email && model::password_matches(&u.password, password))
            .ok_or("Email atau password salah.")?;
        if !users[index].password.starts_with("s1$") {
            users[index].password =
                model::hash_password(password, &format!("{email}{}", bridge::now_millis()));
            save(USERS, &users);
        }
        let session = Session {
            store: users[index].store.clone(),
            email,
        };
        self.start(session);
        Ok(())
    }

    fn start(self, session: Session) {
        save(SESSION, &session);
        let mut products = self.products;
        let mut history = self.history;
        products.set(products_of(Some(&session)));
        history.set(history_of(Some(&session)));
        let mut current = self.session;
        current.set(Some(session));
    }

    pub fn logout(self) {
        self.go(Page::Kasir);
        self.clear_cart();
        bridge::storage_remove(SESSION);
        let mut session = self.session;
        session.set(None);
    }

    pub fn go(self, page: Page) {
        self.stop_scan();
        let mut current = self.page;
        current.set(page);
    }

    pub fn stop_scan(self) {
        bridge::stop_scanner();
        let mut scan = self.scan;
        scan.set(Scan::Off);
    }

    pub fn say(self, ok: bool, text: String) {
        let mut status = self.status;
        status.set((ok, text));
    }

    pub fn change(self, id: &str, delta: i64) -> bool {
        let product = self.products.read().iter().find(|p| p.id == id).cloned();
        let Some(product) = product else { return false };
        let mut cart = self.cart;
        let result = model::change_qty(&mut cart.write(), &product, delta);
        match result {
            Ok(()) => true,
            Err(message) => {
                bridge::alert(&message);
                false
            }
        }
    }

    pub fn add(self, id: &str) {
        if !self.change(id, 1) {
            return;
        }
        let qty = self.cart.read().iter().find(|l| l.id == id).map(|l| l.qty);
        let product = self.products.read().iter().find(|p| p.id == id).cloned();
        if let (Some(p), Some(qty)) = (product, qty) {
            let text = format!("{} · {} (di keranjang: {qty})", p.nama, rupiah(p.harga));
            self.say(true, text);
        }
    }

    pub fn clear_cart(self) {
        let mut cart = self.cart;
        let mut paid = self.paid;
        cart.write().clear();
        paid.set(String::new());
    }

    pub fn paid_amount(self) -> i64 {
        self.paid.read().trim().parse().unwrap_or(0)
    }

    pub fn checkout(self) {
        let mut products = self.products.cloned();
        let id = format!("trx-{}", bridge::now_millis() as u64);
        let result = model::checkout(
            &mut products,
            &self.cart.read(),
            self.paid_amount(),
            id,
            bridge::now_text(),
        );
        let trx = match result {
            Ok(trx) => trx,
            Err(message) => return bridge::alert(&message),
        };

        let mut stored = self.products;
        let mut history = self.history;
        save(&self.key(PRODUCTS), &products);
        stored.set(products);
        history.write().insert(0, trx.clone());
        save(&self.key(HISTORY), &*history.read());
        self.clear_cart();
        self.say(true, "Transaksi tersimpan.".into());

        let question = format!(
            "Transaksi berhasil!\nTotal: {}\nKembalian: {}\n\nCetak struk?",
            rupiah(trx.total),
            rupiah(trx.kembalian)
        );
        if bridge::confirm(&question) {
            self.print(&trx);
        }
    }

    pub fn save_product(self, barcode: &str, nama: &str, harga: i64, stok: i64) {
        let mut products = self.products;
        {
            let mut list = products.write();
            match list.iter_mut().find(|p| p.barcode == barcode) {
                Some(p) => {
                    p.nama = nama.into();
                    p.harga = harga;
                    p.stok = stok;
                }
                None => list.push(Product {
                    id: format!("p-{}", bridge::now_millis() as u64),
                    barcode: barcode.into(),
                    nama: nama.into(),
                    harga,
                    stok,
                }),
            }
        }
        save(&self.key(PRODUCTS), &*products.read());
    }

    pub fn delete_product(self, id: &str) {
        if !bridge::confirm("Hapus barang ini dari stok?") {
            return;
        }
        let mut products = self.products;
        let mut cart = self.cart;
        products.write().retain(|p| p.id != id);
        cart.write().retain(|l| l.id != id);
        save(&self.key(PRODUCTS), &*products.read());
    }

    fn key(self, base: &str) -> String {
        let session = self.session.peek();
        match session.as_ref() {
            Some(s) => account_key(base, &s.email),
            None => base.into(),
        }
    }

    fn store_name(self) -> String {
        self.session
            .read()
            .as_ref()
            .map(|s| s.store.clone())
            .unwrap_or_else(|| "Krastty".into())
    }

    pub fn print(self, trx: &Transaction) {
        bridge::print_text(&model::receipt(&self.store_name(), trx));
    }

    pub fn print_all(self) {
        let history = self.history.read();
        if history.is_empty() {
            return bridge::alert("Belum ada transaksi.");
        }
        let store = self.store_name();
        let mut parts: Vec<String> = history.iter().map(|t| model::receipt(&store, t)).collect();
        let omzet: i64 = history.iter().map(|t| t.total).sum();
        parts.push(format!("TOTAL OMZET  {}", rupiah(omzet)));
        bridge::print_text(&parts.join("\n\n"));
    }
}
