use super::ProjectData;
use crate::constants::*;
use crate::data::*;

pub struct RPCGG;

impl ProjectData for RPCGG {
    fn project_id(&self) -> ProjectId {
        RPC_GG
    }

    fn title(&self) -> String {
        String::from("rpc.gg")
    }

    fn project_type(&self) -> ProjectType {
        ProjectType::Personal
    }

    fn skills(&self) -> Vec<Skill> {
        use Skill::*;
        vec![Tech(Technology::React), Tech(Technology::Dotnet), Language(ProgrammingLanguage::SQL), Language(ProgrammingLanguage::Typescript)]
    }

    fn status(&self) -> Status {
        Status::concluded((2023, 1), (2023, 12))
    }

    fn desc(&self) -> String {
        "
RPC.gg was a website to track *Friend Points*.
".into()
    }

}
