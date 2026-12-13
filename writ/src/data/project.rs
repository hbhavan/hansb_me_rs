use chrono::NaiveDate;

use crate::data::{
    brown_advisory::BrownAdvisory, canda_solutions::CandaSolutions, capgemini::Capgemini, cognizant::Cognizant, markdown::MarkdownContent, rpc_bot::RPCBot, rpc_gg::RPCGG, set_game::SetGame, skill::Skill, test::TestProject};

#[derive(Clone, PartialEq)]
pub struct ProjectId(pub &'static str);

#[derive(Clone)]
pub struct Project {
    project_id: ProjectId,
    pub title: String,
    pub link: Option<String>,
    pub project_type: ProjectType,
    pub skills: Vec<Skill>,
    pub status: Status,
    pub desc: MarkdownContent,
}

impl Project {
    pub fn id(&self) -> ProjectId {
        self.project_id.clone()
    }

    pub fn from_project_data(project_data: &dyn ProjectData) -> Self {
        let project_id = project_data.project_id();
        let title = project_data.title();
        let link = project_data.link();
        let project_type = project_data.project_type();
        let skills = project_data.skills();
        let status = project_data.status();
        let desc = MarkdownContent::from_string(&project_data.desc());

        Self {
            project_id,
            desc,
            title,
            link,
            project_type,
            skills,
            status,
        }
    }

    pub fn get_projects() -> Vec<Box<dyn ProjectData>> {
        vec![
            Box::new(BrownAdvisory),
            Box::new(CandaSolutions),
            Box::new(Capgemini),
            Box::new(Cognizant),
            Box::new(RPCBot),
            Box::new(RPCGG),
            Box::new(SetGame),
            Box::new(TestProject),
        ]
    }
}

impl PartialEq for Project {
    fn eq(&self, other: &Self) -> bool {
        self.project_id == other.project_id
    }
}

#[allow(dead_code)]
#[derive(Clone, PartialEq, Debug)]
pub enum ProjectType {
    Personal,
    Professional,
    WIP,
    Experiment,
    Misc,
}

#[allow(dead_code)]
#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    Ongoing(NaiveDate),
    Concluded(NaiveDate, NaiveDate),
    Unknown,
}

pub trait ProjectData {
    fn project_id(&self) -> ProjectId;

    fn title(&self) -> String;

    fn link(&self) -> Option<String> {
        None
    }

    fn project_type(&self) -> ProjectType;

    fn skills(&self) -> Vec<Skill> {
        vec![]
    }

    fn status(&self) -> Status;

    fn desc(&self) -> String;

    fn custom_render(&self) -> Option<()> {
        None
    }
}

impl Status {
    pub fn ongoing(year: i32, month: u32) -> Status {
        match NaiveDate::from_ymd_opt(year, month, 1) {
            Some(dt) => Status::Ongoing(dt),
            None => Status::Unknown,
        }
    }

    pub fn concluded(start: (i32, u32), end: (i32, u32)) -> Status {
        match (
            NaiveDate::from_ymd_opt(start.0, start.1, 1),
            NaiveDate::from_ymd_opt(end.0, end.1, 1),
        ) {
            (Some(dt1), Some(dt2)) => Status::Concluded(dt1, dt2),
            (Some(dt1), None) => Status::Ongoing(dt1),
            _ => Status::Unknown,
        }
    }
}

pub const BROWN_ADVISORY: ProjectId = ProjectId("brown_adviosry");
pub const CANDA_SOLUTIONS: ProjectId = ProjectId("canda_solutions");
pub const CAPGEMINI: ProjectId = ProjectId("capgemini");
pub const COGNIZANT: ProjectId = ProjectId("cognizant");
pub const RPC_BOT: ProjectId = ProjectId("rpc_bot");
pub const RPC_GG: ProjectId = ProjectId("rpc_gg");
pub const TEST_PROJECT: ProjectId = ProjectId("test");
pub const SET_GAME: ProjectId = ProjectId("set_game");

pub mod brown_advisory;
pub mod canda_solutions;
pub mod capgemini;
pub mod cognizant;
pub mod rpc_bot;
pub mod rpc_gg;
pub mod set_game;
pub mod test;
