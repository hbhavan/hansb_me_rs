use super::ProjectData;
use crate::constants::ProgrammingLanguage;
use crate::data::*;

pub struct SetGame;

impl ProjectData for SetGame {
    fn project_id(&self) -> ProjectId {
        SET_GAME
    }

    fn title(&self) -> String {
        String::from("Set")
    }

    fn link(&self) -> Option<String> {
        None
    }

    fn project_type(&self) -> ProjectType {
        ProjectType::Personal
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;

        vec![Language(ProgrammingLanguage::Rust)]
    }

    fn status(&self) -> Status {
        Status::concluded((2026, 7), (2026, 7))
    }

    fn desc(&self) -> String {
        String::from("This is set")
    }
}
