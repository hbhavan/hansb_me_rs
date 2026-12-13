use super::ProjectData;
use crate::constants::*;
use crate::data::*;

pub struct CandaSolutions;

impl ProjectData for CandaSolutions {
    fn project_id(&self) -> ProjectId {
        CANDA_SOLUTIONS
    }

    fn title(&self) -> String {
        "CANDA Solutions".into()
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;
        vec![
            Tech(Technology::Docker),
            Tech(Technology::Dotnet),
            Language(ProgrammingLanguage::SQL),
        ]
    }

    fn status(&self) -> super::Status {
        super::Status::concluded((2023, 9), (2026, 9))
    }

    fn project_type(&self) -> super::ProjectType {
        super::ProjectType::Professional
    }

    fn desc(&self) -> String {
        String::from("I worked as a full-stack senior software engineer at CANDA Solutions")
    }
}

