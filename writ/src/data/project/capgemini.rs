use super::ProjectData;
use crate::constants::*;
use crate::data::*;

pub struct Capgemini;

impl ProjectData for Capgemini {
    fn project_id(&self) -> ProjectId {
        CAPGEMINI
    }

    fn title(&self) -> String {
        "Capgemini".into()
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;
        vec![
            Tech(Technology::React),
            Tech(Technology::Dotnet),
            Language(ProgrammingLanguage::Typescript),
            Language(ProgrammingLanguage::SQL)
        ]
    }

    fn status(&self) -> super::Status {
        super::Status::concluded((2021, 11), (2023, 9))
    }

    fn project_type(&self) -> super::ProjectType {
        super::ProjectType::Professional
    }

    fn desc(&self) -> String {
        String::from("I worked as a front-end developer at Capgemini")
    }
}
