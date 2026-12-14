use dioxus::prelude::*;
use writ::data::Skill;

use crate::{components::{Listing, ListingLink, Heading, HeadingSize}, layout::Route};

#[component]
pub fn SkillSet() -> Element {
    let languages = Skill::languages();
    let technologies = Skill::technologies();

    rsx! {
        section { id: "home-skills",
            Heading { size: HeadingSize::MedSmall, text: "Skills" },
            div { id: "home-skill-set",
                SkillList { title: "Languages", skills: languages, color: "text-blue-light" },
                SkillList { title: "Technologies", skills: technologies, color: "text-gold-light" }
            }
        }
    }
}

#[component]
fn SkillList(title: String, skills: Vec<Skill>, color: String) -> Element {
    let skill_listings = skills
        .iter()
        .enumerate()
        .map(|(i, x)| Listing::new(
            i.to_string(),
            x.to_string(),
            Route::ProjectBySkill { skill: Some(x.clone()) }
        ))
        .collect::<Vec<_>>();

    let class = format!("home-skill-list {}", color);

    rsx! {
        div { class: class,
            Heading { size: HeadingSize::Tiny, text: title },
            hr { }
            ul { 
                for skill_listing in skill_listings.iter() {
                    li {
                        ListingLink { listing: skill_listing.clone() }
                    }
                }
            }
        }
    }
}
