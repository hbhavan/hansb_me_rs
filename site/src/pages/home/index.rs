use dioxus::prelude::*;

use super::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        Headshot {}
        Bio {}
        div { id: "home-info",
            div { Experience {} }
            div { id: "home-skills-contact",
                SkillSet {}
                ContactInfo {}
            }
        }
    }
}
