use dioxus::prelude::*;

use crate::bridge;
use crate::model::{self, rupiah};
use crate::state::{App, Page, Scan};

#[component]
pub fn Auth(app: App) -> Element {
    let mut register = use_signal(|| true);
    let mut store = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(String::new);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let result = if register() {
            app.register(&store.read(), &email.read(), &password.read())
        } else {
            app.login(&email.read(), &password.read())
        };
        if let Err(message) = result {
            error.set(message.into());
        }
    };

    rsx! {
        section { id: "auth-screen",
            div { class: "auth-card",
                div { class: "brand-row",
                    img { class: "brand-logo", src: "icon-192.png", alt: "" }
                    div {
                        h1 { class: "brand-title", "Krastty" }
                        p { class: "brand-sub", "Aplikasi kasir dan stok" }
                    }
                }
                div { class: "auth-tabs",
                    button {
                        class: if register() { "auth-tab" } else { "auth-tab active" },
                        onclick: move |_| {
                            register.set(false);
                            error.set(String::new());
                        },
                        "Masuk"
                    }
                    button {
                        class: if register() { "auth-tab active" } else { "auth-tab" },
                        onclick: move |_| {
                            register.set(true);
                            error.set(String::new());
                        },
                        "Daftar akun"
                    }
                }
                form { onsubmit: submit,
                    if register() {
                        label { class: "field",
                            "Nama toko / warung"
                            input {
                                placeholder: "Contoh: Warung Maju",
                                value: "{store}",
                                oninput: move |e| store.set(e.value()),
                            }
                        }
                    }
                    label { class: "field",
                        "Email"
                        input {
                            r#type: "email",
                            placeholder: "nama@email.com",
                            value: "{email}",
                            oninput: move |e| email.set(e.value()),
                        }
                    }
                    label { class: "field",
                        "Password"
                        input {
                            r#type: "password",
                            placeholder: "Minimal 6 karakter",
                            value: "{password}",
                            oninput: move |e| password.set(e.value()),
                        }
                    }
                    button { class: "btn-primary", r#type: "submit",
                        if register() { "Buat akun" } else { "Masuk" }
                    }
                    p { class: "auth-msg", "{error}" }
                }
            }
        }
    }
}

#[component]
pub fn Shell(app: App) -> Element {
    let page = *app.page.read();
    let session = app.session.cloned();
    let tab = |p: Page| {
        if p == page {
            "tab-page active"
        } else {
            "tab-page"
        }
    };
    let nav = |p: Page| {
        if p == page {
            "nav-btn active"
        } else {
            "nav-btn"
        }
    };

    rsx! {
        header { class: "topbar",
            if let Some(s) = session {
                div {
                    h2 { "{s.store}" }
                    span { "{s.email}" }
                }
            }
            button { class: "btn-logout", onclick: move |_| bridge::show_display_link(), "Layar pembeli" }
            button { class: "btn-logout", onclick: move |_| app.logout(), "Keluar" }
        }
        main { class: "container",
            div { class: tab(Page::Kasir), Kasir { app } }
            div { class: tab(Page::Stok), Stok { app } }
            div { class: tab(Page::Riwayat), Riwayat { app } }
        }
        nav { class: "bottom-nav",
            button { class: nav(Page::Kasir), onclick: move |_| app.go(Page::Kasir),
                svg { class: "nav-icon", view_box: "0 0 24 24",
                    path { d: "M6 3h12v18l-3-2-3 2-3-2-3 2z" }
                    path { d: "M9 8h6M9 12h6" }
                }
                "Kasir"
            }
            button { class: nav(Page::Stok), onclick: move |_| app.go(Page::Stok),
                svg { class: "nav-icon", view_box: "0 0 24 24",
                    path { d: "M3 7.5 12 3l9 4.5v9L12 21l-9-4.5z" }
                    path { d: "m3 7.5 9 4.5 9-4.5M12 12v9" }
                }
                "Stok"
            }
            button { class: nav(Page::Riwayat), onclick: move |_| app.go(Page::Riwayat),
                svg { class: "nav-icon", view_box: "0 0 24 24",
                    path { d: "M4 20V11M12 20V4M20 20v-6" }
                }
                "Riwayat"
            }
        }
    }
}

#[component]
fn Kasir(app: App) -> Element {
    let mut search = use_signal(String::new);
    let mut last = use_signal(|| (String::new(), 0.0_f64));
    let mut paid = app.paid;
    let mut scan = app.scan;

    let on_code = use_callback(move |code: String| {
        let code = code.trim().to_string();
        let now = bridge::now_millis();
        let repeated = {
            let previous = last.read();
            previous.0 == code && now - previous.1 < 1500.0
        };
        if repeated {
            return;
        }
        last.set((code.clone(), now));
        let id = app
            .products
            .read()
            .iter()
            .find(|p| p.barcode == code)
            .map(|p| p.id.clone());
        match id {
            Some(id) => {
                app.add(&id);
                bridge::vibrate();
            }
            None => app.say(false, format!("Barcode \"{code}\" belum ada di Stok.")),
        }
    });
    let on_error = use_callback(move |message: String| {
        app.stop_scan();
        app.say(false, message);
    });

    let toggle = move |_: MouseEvent| {
        if scan() == Scan::Kasir {
            app.stop_scan();
        } else {
            scan.set(Scan::Kasir);
            let code = bridge::js_callback(move |c| on_code.call(c));
            let error = bridge::js_callback(move |m| on_error.call(m));
            bridge::start_scanner("reader", &code, &error);
        }
    };

    let mut manual = move || {
        let query = search.cloned();
        if query.trim().is_empty() {
            return;
        }
        let id = model::find(&app.products.read(), &query).map(|p| p.id.clone());
        match id {
            Some(id) => {
                app.add(&id);
                search.set(String::new());
            }
            None => app.say(false, format!("Barang \"{query}\" tidak ditemukan.")),
        }
    };

    let query = search.read().trim().to_lowercase();
    let shown: Vec<_> = app
        .products
        .cloned()
        .into_iter()
        .filter(|p| p.nama.to_lowercase().contains(&query) || p.barcode.contains(&query))
        .collect();

    let cart = app.cart.cloned();
    let total = model::total(&cart);
    let count = model::count(&cart);
    let money = app.paid_amount();
    let short = money > 0 && money < total;
    let change = if money > 0 { (money - total).abs() } else { 0 };
    let (ok, message) = app.status.cloned();

    rsx! {
        div { class: if count > 0 { "card-stack has-cart" } else { "card-stack" },
            div { class: "card",
                h3 { class: "card-title", "Pilih barang" }
                button { class: "btn-scan", onclick: toggle,
                    if scan() == Scan::Kasir { "Tutup scanner" } else { "Scan barcode" }
                }
                div { id: "reader", class: "reader" }
                input {
                    class: "search",
                    r#type: "search",
                    placeholder: "Cari nama atau barcode...",
                    value: "{search}",
                    oninput: move |e| search.set(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            manual();
                        }
                    },
                }
                p { class: if ok { "status ok" } else { "status err" }, "{message}" }
                div { class: "product-grid",
                    if shown.is_empty() {
                        div { class: "empty-state", "Barang tidak ditemukan." }
                    }
                    for p in shown {
                        button {
                            key: "{p.id}",
                            class: "product-tile",
                            disabled: p.stok <= 0,
                            onclick: {
                                let id = p.id.clone();
                                move |_| app.add(&id)
                            },
                            b { "{p.nama}" }
                            span { {rupiah(p.harga)} }
                            small {
                                if p.stok <= 0 { "Habis" } else { "Stok {p.stok}" }
                            }
                        }
                    }
                }
            }

            div { class: "card",
                h3 { class: "card-title",
                    span {
                        "Keranjang "
                        span { class: "badge", "{count} item" }
                    }
                    button { class: "btn-del", onclick: move |_| app.clear_cart(), "Kosongkan" }
                }
                if cart.is_empty() {
                    div { class: "empty-state", "Keranjang kosong. Ketuk barang atau scan barcode." }
                }
                for line in cart {
                    div { key: "{line.id}", class: "list-item",
                        div { class: "item-info",
                            div { class: "item-name", "{line.nama}" }
                            div { class: "item-meta",
                                "{rupiah(line.harga)} × {line.qty} = {rupiah(line.harga * line.qty)}"
                            }
                        }
                        button {
                            class: "qty-btn",
                            onclick: {
                                let id = line.id.clone();
                                move |_| {
                                    app.change(&id, -1);
                                }
                            },
                            "−"
                        }
                        span { class: "qty-num", "{line.qty}" }
                        button {
                            class: "qty-btn",
                            onclick: {
                                let id = line.id.clone();
                                move |_| {
                                    app.change(&id, 1);
                                }
                            },
                            "+"
                        }
                    }
                }
            }

            div { class: "card", id: "pay-card",
                h3 { class: "card-title", "Pembayaran" }
                div { class: "total-row",
                    span { "Total" }
                    span { class: "total-value", {rupiah(total)} }
                }
                label { class: "field",
                    "Uang diterima"
                    input {
                        class: "pay-input",
                        r#type: "number",
                        inputmode: "numeric",
                        min: "0",
                        placeholder: "Kosongkan jika uang pas",
                        value: "{paid}",
                        oninput: move |e| paid.set(e.value()),
                    }
                }
                div { class: "cash-row",
                    button {
                        class: "chip",
                        onclick: move |_| paid.set(total.to_string()),
                        "Uang pas"
                    }
                    for amount in [10_000_i64, 20_000, 50_000, 100_000] {
                        button {
                            key: "{amount}",
                            class: "chip",
                            onclick: move |_| paid.set(amount.to_string()),
                            {rupiah(amount)}
                        }
                    }
                }
                div { class: if short { "change-box short" } else { "change-box" },
                    span { if short { "Uang kurang" } else { "Kembalian" } }
                    strong { {rupiah(change)} }
                }
                button { class: "btn-primary", onclick: move |_| app.checkout(), "Selesaikan Transaksi" }
            }

            if count > 0 {
                button { class: "total-bar", onclick: move |_| bridge::scroll_to("pay-card"),
                    span { "{count} item · {rupiah(total)}" }
                    span { "Bayar" }
                }
            }
        }
    }
}

#[component]
fn Stok(app: App) -> Element {
    let mut barcode = use_signal(String::new);
    let mut name = use_signal(String::new);
    let mut price = use_signal(String::new);
    let mut stock = use_signal(String::new);
    let mut scan = app.scan;

    let on_code = use_callback(move |code: String| {
        barcode.set(code.trim().to_string());
        bridge::vibrate();
        app.stop_scan();
    });
    let on_error = use_callback(move |message: String| {
        app.stop_scan();
        bridge::alert(&message);
    });

    let toggle = move |_: MouseEvent| {
        if scan() == Scan::Stok {
            app.stop_scan();
        } else {
            scan.set(Scan::Stok);
            let code = bridge::js_callback(move |c| on_code.call(c));
            let error = bridge::js_callback(move |m| on_error.call(m));
            bridge::start_scanner("stok-reader", &code, &error);
        }
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let code = barcode.read().trim().to_string();
        let title = name.read().trim().to_string();
        let harga = price.read().trim().parse::<i64>();
        let stok = stock.read().trim().parse::<i64>();
        match (harga, stok) {
            (Ok(h), Ok(s)) if h >= 0 && s >= 0 && !code.is_empty() && !title.is_empty() => {
                app.save_product(&code, &title, h, s);
                for mut field in [barcode, name, price, stock] {
                    field.set(String::new());
                }
                bridge::alert("Barang berhasil disimpan.");
            }
            _ => bridge::alert("Lengkapi barcode, nama, harga, dan stok."),
        }
    };

    let products = app.products.cloned();
    let total_products = products.len();

    rsx! {
        div { class: "card",
            h3 { class: "card-title", "Tambah Barang" }
            form { onsubmit: submit,
                label { class: "field",
                    "Barcode / Kode"
                    input {
                        placeholder: "Contoh: 8991002101234",
                        value: "{barcode}",
                        oninput: move |e| barcode.set(e.value()),
                    }
                }
                button { class: "btn-secondary", r#type: "button", onclick: toggle,
                    if scan() == Scan::Stok { "Tutup scanner" } else { "Scan barcode" }
                }
                div { id: "stok-reader", class: "reader" }
                label { class: "field",
                    "Nama Barang"
                    input {
                        placeholder: "Contoh: Kopi Susu",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                div { class: "two-cols",
                    label { class: "field",
                        "Harga (Rp)"
                        input {
                            r#type: "number",
                            min: "0",
                            value: "{price}",
                            oninput: move |e| price.set(e.value()),
                        }
                    }
                    label { class: "field",
                        "Stok"
                        input {
                            r#type: "number",
                            min: "0",
                            value: "{stock}",
                            oninput: move |e| stock.set(e.value()),
                        }
                    }
                }
                button { class: "btn-primary", r#type: "submit", "Simpan ke Stok" }
            }
        }
        div { class: "card",
            h3 { class: "card-title",
                "Daftar Stok"
                span { class: "badge", "{total_products} barang" }
            }
            if products.is_empty() {
                div { class: "empty-state", "Belum ada barang di stok." }
            }
            for p in products {
                div { key: "{p.id}", class: "list-item",
                    div { class: "item-info",
                        div { class: "item-name", "{p.nama}" }
                        div { class: "item-meta", "{p.barcode} · {rupiah(p.harga)}" }
                    }
                    span { class: if p.stok <= 5 { "badge low" } else { "badge" }, "Stok {p.stok}" }
                    button {
                        class: "btn-del",
                        onclick: {
                            let id = p.id.clone();
                            move |_| app.delete_product(&id)
                        },
                        "Hapus"
                    }
                }
            }
        }
    }
}

#[component]
fn Riwayat(app: App) -> Element {
    let history = app.history.cloned();
    let omzet: i64 = history.iter().map(|t| t.total).sum();
    let sold: i64 = history.iter().map(|t| model::count(&t.items)).sum();

    rsx! {
        div { class: "stat-grid",
            div { class: "stat",
                small { "Transaksi" }
                strong { "{history.len()}" }
            }
            div { class: "stat",
                small { "Barang terjual" }
                strong { "{sold}" }
            }
        }
        div { class: "card",
            h3 { class: "card-title",
                "Riwayat Transaksi"
                span { class: "badge", {rupiah(omzet)} }
            }
            button { class: "btn-secondary", onclick: move |_| app.print_all(), "Cetak semua riwayat" }
            if history.is_empty() {
                div { class: "empty-state", "Belum ada transaksi tercatat." }
            }
            for t in history {
                div { key: "{t.id}", class: "trx",
                    div { class: "trx-row",
                        span { class: "trx-id", "{t.id}" }
                        strong { {rupiah(t.total)} }
                    }
                    div { class: "item-meta", "{t.waktu}" }
                    div { class: "trx-row",
                        span { class: "item-meta",
                            {t.items.iter().map(|i| format!("{} ({}×)", i.nama, i.qty)).collect::<Vec<_>>().join(", ")}
                        }
                        button {
                            class: "btn-secondary",
                            onclick: {
                                let trx = t.clone();
                                move |_| app.print(&trx)
                            },
                            "Struk"
                        }
                    }
                }
            }
        }
    }
}
