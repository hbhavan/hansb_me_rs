use dioxus::prelude::*;

#[component]
pub fn Bio() -> Element {
    rsx! {
        div { id: "home-bio",
            p { {bio()} }
        }
    }
}

fn bio<'a>() -> &'a str {
r#"Senior Software Engineer based in Columbia, MD. I primarily focus on full-stack web development"#
}
