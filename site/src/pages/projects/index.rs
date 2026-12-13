use dioxus::prelude::*;
use writ::data::{Project, ProjectData, Skill};
use std::ops::Deref;

use crate::{
    components::*, layout::Route,
};

#[component]
pub fn ProjectSearch() -> Element {
    rsx! {
        ProjectBySkill { skill: None }
    }
}

#[component]
pub fn ProjectBySkill(skill: Option<Skill>) -> Element {
    let mut projects = use_signal(|| project_listings());

    use_effect(move || {
        by_skill(&mut projects.write(), &skill)
    });

    rsx! {
        div { class: "post-content",
            div {
                //Search { on_search_change: move |e| filter(&mut projects.write(), project_listings(), e) }
            }
            article {
                Listings { listings: projects.read().clone() }
            }
            div {}
        }
    }
}

impl Listable for (Listing, Vec<Skill>) {
    fn key(&self) -> String {
        self.0.key()
    }

    fn to_listing(&self) -> Listing {
        self.0.clone()
    }
}

fn project_listings() -> Vec<(Listing, Vec<Skill>)> {
    Project::get_projects()
        .iter()
        .map(|x| get_listing(x.deref()))
        .collect()
}

fn get_listing(project_data: &dyn ProjectData) -> (Listing, Vec<Skill>) {
    let project_id = String::from(project_data.project_id().0);
    let title = project_data.title();
    let skills = project_data.skills();
    let listing = Listing::new(
        project_id.clone(),
        title,
        Route::ProjectContent { project_id },
    );

    (listing, skills)
}

fn by_skill(projects: &mut Vec<(Listing, Vec<Skill>)>, skill: &Option<Skill>) {
    if let Some(s) = skill {
        *projects = projects
            .iter()
            .filter(|x| x.1.iter().any(|y| y == s))
            .map(|x| x.to_owned())
            .collect();
    }
}

fn _filter(projects: &mut Vec<(Listing, Vec<Skill>)>, listings: Vec<(Listing, Vec<Skill>)>, item: Event<FormData>) {
    *projects = listings
        .iter()
        .filter(|(x, _)| x.title.contains(&item.value()))
        .map(|x| x.to_owned())
        .collect();
}
