use dioxus::prelude::*;

use crate::components::{Heading, HeadingSize};

#[component]
pub fn Headshot() -> Element {
    let headshot = asset!("assets/img/Hans_Bhavan_Headshot.png");

    rsx! {
        div { id: "home-headshot",
            img { src: headshot, alt: "hans-bhavan" }
            div {
                Heading { size: HeadingSize::Big, text: "Hans Bhavan" }
                Heading {
                    size: HeadingSize::Medium,
                    text: "Senior Software Engineer",
                }
            }
        }
    }
}

