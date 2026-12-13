use crate::components::heading::*;
use dioxus::prelude::*;

#[component]
pub fn Bio() -> Element {
    rsx! {
        section { id: "home-bio",
            Heading { size: HeadingSize::Big, text: "Hans Bhavan" }
            Heading { size: HeadingSize::MedBig, text: "Software Engieneering" }
            p { {bio()} }
        }
    }
}

fn bio<'a>() -> &'a str {
r#"Senior Software Engineer based in Columbia, MD. I primarily focus on full-stack web development"#
}
