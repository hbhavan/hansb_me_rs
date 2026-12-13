use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use writ::data::skill::*;

pub mod main_layout;

use crate::layout::main_layout::MainLayout;
use crate::pages::*;

#[derive(Debug, Clone, Routable, PartialEq, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Route {
    #[layout(MainLayout)]
    #[route("/")]
    Home,

    #[route("/devlog")]
    DevLog,
    #[route("/devlog/:devlog_id")]
    DevLogContent { devlog_id: i32 },

    #[route("/projects")]
    ProjectSearch,
    #[route("/projects?:skill")]
    ProjectBySkill { skill: Option<Skill> },
    #[route("/projects/:project_id")]
    ProjectContent { project_id: String },

    #[route("/about")]
    About,

    #[route("/error")]
    ErrorPage 
}

impl Route {
    pub fn title(&self) -> Option<String> {
        use Route::*;

        match self {
            Home => None,
            DevLog => Some(String::from("Dev Log")),
            ProjectSearch | ProjectBySkill { .. } => Some(String::from("Projects")),
            About => Some(String::from("About")),
            ErrorPage => Some(String::from("Error")),
            _ => None
        }
    }
}
