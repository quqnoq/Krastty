mod bridge;
mod model;
mod pages;
mod state;

use dioxus::prelude::*;

use pages::{Auth, Shell};
use state::App;

fn main() {
    dioxus::launch(Root);
}

#[component]
fn Root() -> Element {
    let app = App::use_new();
    rsx! {
        if app.session.read().is_some() {
            Shell { app }
        } else {
            Auth { app }
        }
    }
}
