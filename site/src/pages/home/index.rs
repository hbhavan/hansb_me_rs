use dioxus::prelude::*;

use crate::components::code_block::CodeBlock;

use super::*;

#[component]
pub fn Home() -> Element {
    let code = r#"let x = Some(y);
match x {
    Some(z) => println!("{}", z),
    None => eprintln("How did this even happen")
}
"#;

    rsx! {
        Headshot {}
        Bio {}

        CodeBlock { code, lang: "rust" }
        div { id: "home-info",
            div { Experience {} }
            div { id: "home-skills-contact",
                SkillSet {}
                ContactInfo {}
            }
        }
    }
}
