use std::str::FromStr;
use std::fmt::Display;

use super::Technology;

impl Technology {
    pub fn get_technologies() -> Vec<Self> {
        use Technology::*;

        vec![
            Azure,
            Docker,
            Dotnet,
            MongoDB,
            React,
            RestAPI
        ]
    }

    pub fn parse(s: &String) -> Option<Self> {
        use Technology::*;

        match s.to_uppercase().replace(" ", "").as_str() {
            "AZURE" => Some(Azure),
            "DOCKER" => Some(Docker),
            "DOTNET" => Some(Dotnet),
            "MONGODB" => Some(MongoDB),
            "REACT" => Some(React),
            "RESTAPI" => Some(RestAPI),
            _ => None
        }
    }

    pub fn as_str<'a>(&self) -> &'a str {
        use Technology::*;

        match self {
            Azure => "Azure",
            Docker => "Docker",
            Dotnet => ".NET",
            MongoDB => "MongoDB",
            React => "React",
            RestAPI => "Rest API"
        }
    }
}

impl Display for Technology {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.as_str();

        write!(f, "{s:?}")
    }
}

impl FromStr for Technology {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match Technology::parse(&s.to_string()) {
            Some(t) => Ok(t),
            None => Err(String::from("Invalid technology"))
        }
    }
}

