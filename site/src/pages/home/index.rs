use dioxus::prelude::*;


use super::*;

#[component]
pub fn Home() -> Element {
    rsx! {
         Bio {}
         Experience {} 
         SkillSet {}
         ContactInfo {}
    }
}
