use dioxus::{core::use_before_render, prelude::*};
use crate::components::{heading::{Heading, HeadingSize}, logo::Logo, navbar::NavBar};
use super::Route;

#[component]
pub fn MainLayout() -> Element {
    rsx! {
        Banner {}

        Content {}
    }
}

#[component]
fn Banner() -> Element {
    rsx!{
        header {
            div { class: "banner", Logo {} }
            NavBar {}
        }
    }
}

#[component]
fn Content() -> Element {
    let route = use_route::<Route>();
    let title = route
        .title()
        .map(|text| rsx!{
            Heading { text, size: HeadingSize::Medium }
        });

    rsx! {
        main {
            div { class: "main-col" }
            article { class: "main-col",
                {title}

                Outlet::<Route> {}
            }
            div { class: "main-col" }
        }
    }
}


#[component]
fn Footer() -> Element {
    rsx! {
        footer {
            div { class: "footer-container", Logo {} }
        }
    }
}
