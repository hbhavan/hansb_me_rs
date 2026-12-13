use dioxus::prelude::*;

use crate::components::{heading::*, code_block::CodeBlock};

use super::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        Heading { size: HeadingSize::Big, text: "Hans Bhavan" }
        Heading { size: HeadingSize::MedBig, text: "Software Engieneering" }
        Bio {}

        div { id: "home-info",
             Experience {} 
             SkillSet {}
             ContactInfo {}
        }
    }
}
