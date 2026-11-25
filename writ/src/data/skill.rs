use std::{fmt::Display, str::FromStr};

use crate::constants::{ProgrammingLanguage, Technology};
use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Skill {
    Tech(Technology),
    Language(ProgrammingLanguage),
    NoSkill
}

impl Skill {
    pub fn all_skills() -> Vec<Skill> {
        vec![Skill::technologies(), Self::languages()].concat()
    }

    pub fn technologies() -> Vec<Skill> {
        Technology::get_technologies()
            .iter()
            .map(|x| Skill::Tech(x.clone()))
            .collect()
    }

    pub fn languages() -> Vec<Skill> {
        ProgrammingLanguage::get_languages()
            .iter()
            .map(|x| Skill::Language(x.clone()))
            .collect()
    }

    pub fn as_str<'a>(&self) -> &'a str {
        use Skill::*;

        match self {
            Tech(tech) => tech.as_str(),
            Language(lang) => lang.as_str(),
            _ => ""
        }
    }
}

impl Default for Skill {
    fn default() -> Self {
        Skill::NoSkill
    }
}

impl Display for Skill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.as_str();

        write!(f, "{s}")
    }
}

impl FromStr for Skill {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        if let Some(t) = Technology::parse(&s.to_string()) {
            return Ok(Skill::Tech(t))
        };

        if let Some(l) = ProgrammingLanguage::parse(&s.to_string()) {
            return Ok(Skill::Language(l))
        };

        Err(String::from("Invalid skill"))
    }
}
