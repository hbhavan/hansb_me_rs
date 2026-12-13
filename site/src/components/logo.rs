use dioxus::prelude::*;

use crate::layout::Route;

#[component]
pub fn Logo() -> Element {
    let nav = use_navigator();

    rsx! {
        button { class: "logo",
            onclick: move |_| {
                nav.push(Route::Home {});
            },
            span { class: "text-purple", "HB" }
            span { class: "text-blue", "." }
            span { class: "text-gold", "me" }
        }
    }
}
