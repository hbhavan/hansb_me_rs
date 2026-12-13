use dioxus::prelude::*;
use writ::data::Project;
use std::ops::Deref;

use crate::utils::render::*;

#[component]
pub fn ProjectContent(project_id: String) -> Element {
    let project = get_project_by_id(project_id);

    if let Some(p) = project {
        //let menu = p.desc.to_menu();

        rsx! {
            article { class: "post-content",
                div {
                    //Menu { menu }
                }
                {p.render()}
                div {}
            }
        }
    } else {
        rsx! {
            {"Project not found"}
        }
    }
}

fn get_project_by_id(project_id: String) -> Option<Project> {
    Project::get_projects()
        .iter()
        .find(|x| x.project_id().0 == project_id.as_str())
        .map(|x| Project::from_project_data(x.deref()))
}

