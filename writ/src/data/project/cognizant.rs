use super::ProjectData;
use crate::constants::*;
use crate::data::*;

pub struct Cognizant;

impl ProjectData for Cognizant {
    fn project_id(&self) -> ProjectId {
        COGNIZANT
    }

    fn title(&self) -> String {
        "Congizant".into()
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;
        vec![
            Tech(Technology::Dotnet),
            Language(ProgrammingLanguage::SQL),
        ]
    }

    fn status(&self) -> super::Status {
        super::Status::concluded((2020, 10), (2021, 10))
    }

    fn project_type(&self) -> super::ProjectType {
        super::ProjectType::Professional
    }

    fn desc(&self) -> String {
        String::from("I worked as a technical analyst at Cognizant")
    }
}
