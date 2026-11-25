use dioxus::prelude::*;

#[component]
pub fn Logo() -> Element {
    rsx! {
        div { class: "logo",
            span { class: "text-purple", "HB" }
            span { class: "text-blue", "." }
            span { class: "text-gold", "me" }
        }
    }
}
