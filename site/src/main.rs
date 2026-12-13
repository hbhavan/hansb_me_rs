use crate::layout::Route;
use dioxus::prelude::*;
use dotenv::dotenv;


pub mod components;
pub mod layout;
pub mod pages;
pub mod utils;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const SITE_CSS: Asset = asset!("/assets/css/site.css");
const COMPONENT_CSS: Asset = asset!("/assets/css/components.css");
const CUSTOM_CSS: Asset = asset!("/assets/css/custom.css");

pub fn main() {
    println!("Starting up");

    println!("Reading .env");
    dotenv().ok();

    #[cfg(feature = "server")]
    {
        println!("Migrating");
        let _ = match services::entities::migrate() {
            Ok(_) => println!("Migrations successfully ran"),
            Err(e) => println!("Migrations failed: {}", e)
        };
    }

    println!("Launching app");
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }

        Fonts { }
        Scripts { }
        Styles { }

        Router::<Route> {}
    }
}

#[component]
fn Fonts() -> Element {
    rsx! {
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com" }
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=Hibur+Mono&family=IBM+Plex+Serif:ital,wght@0,100;0,200;0,300;0,400;0,500;0,600;0,700;1,100;1,200;1,300;1,400;1,500;1,600;1,700&family=Martel:wght@200;300;400;600;700;800;900&display=swap"
        }
    }
}

#[component]
fn Scripts() -> Element {
    rsx! {
        document::Link {
            rel: "stylesheet",
            href: "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/styles/base16/horizon-dark.min.css",
        }
        document::Script { src: "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js" }
    }
}

#[component]
fn Styles() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: SITE_CSS }
        document::Link { rel: "stylesheet", href: COMPONENT_CSS }
        document::Link { rel: "stylesheet", href: CUSTOM_CSS }
    }
}
