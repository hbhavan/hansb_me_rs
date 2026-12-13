use super::ProjectData;
use crate::constants::*;
use crate::data::*;

pub struct BrownAdvisory;

impl ProjectData for BrownAdvisory {
    fn project_id(&self) -> ProjectId {
        BROWN_ADVISORY
    }

    fn title(&self) -> String {
        "Brown Advisory".into()
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;
        vec![
            Tech(Technology::Azure),
            Tech(Technology::Docker),
            Tech(Technology::Dotnet),
            Tech(Technology::RestAPI),
            Language(ProgrammingLanguage::CSharp),
            Language(ProgrammingLanguage::SQL),
        ]
    }

    fn status(&self) -> super::Status {
        super::Status::ongoing(2026, 10)
    }

    fn project_type(&self) -> super::ProjectType {
        super::ProjectType::Professional
    }

    fn desc(&self) -> String {
        String::from("I am currently employed at Brown Advisory")
    }
}

