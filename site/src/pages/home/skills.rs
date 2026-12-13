use dioxus::prelude::*;
use writ::data::Skill;

use crate::{components::{Listing, ListingLink, Heading, HeadingSize}, layout::Route};

#[component]
pub fn SkillSet() -> Element {
    let skill_listings = Skill::all_skills()
        .iter()
        .enumerate()
        .map(|(i, x)| Listing::new(
            i.to_string(),
            x.to_string(),
            Route::ProjectBySkill { skill: Some(x.clone()) }
        ))
        .collect::<Vec<_>>();

    rsx! {
        section { id: "home-skillset",
            Heading { size: HeadingSize::MedSmall, text: "Skills" }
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
