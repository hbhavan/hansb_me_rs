use chrono::NaiveDate;
use dioxus::prelude::*;
use writ::data::*;

use crate::components::{Heading, HeadingSize};

#[component]
pub fn Experience() -> Element {
    rsx !{
        section { id: "home-experience",
            Heading { size: HeadingSize::MedSmall, text: "Experience" }
            ol {
                for experience in get_professional_experience() {
                    li { key: "{experience.project_id.0}",
                        div {
                            strong { class:"text-purple-light",
                                "{experience.title}: "
                            }
                            span { "{experience.get_start_date()} => {experience.get_end_date()}" }
                        }
                    }
                }
            }
        }
    }
}

struct ProjessionalExperience {
    pub project_id: ProjectId,
    pub title: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>
}

impl ProjessionalExperience {
    const DATE_FMT: &str = "%B, %C%y";

    pub fn get_start_date(&self) -> String {
        self.start_date.format(Self::DATE_FMT).to_string()
    }

    pub fn get_end_date(&self) -> String {
        match self.end_date {
            Some(ed) => ed.format(Self::DATE_FMT).to_string(),
            None => String::from("PRESENT")
        }
    }
}

fn get_professional_experience() -> Vec<ProjessionalExperience> {
    let mut exp = Project::get_projects()
        .iter()
        .filter(|x| x.project_type() == ProjectType::Professional)
        .map(|x| {
            let (start_date, end_date) = match x.status() {
                Status::Ongoing(sd) =>  (sd.clone(), None),
                Status::Concluded(sd, ed) => (sd.clone(), Some(ed.clone())),
                Status::Unknown => (NaiveDate::MIN, None)
            };

            ProjessionalExperience {
                project_id: x.project_id(),
                title: x.title(),
                start_date: start_date.clone(),
                end_date: end_date
            }
        })
        .collect::<Vec<_>>();

    exp.sort_by(|x, y| {
        let end_date_x = x.end_date.unwrap_or(NaiveDate::MAX);
        let end_date_y = y.end_date.unwrap_or(NaiveDate::MAX);

        end_date_y.cmp(&end_date_x)
    });

    exp
}
