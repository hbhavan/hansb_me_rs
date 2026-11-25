use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ProgrammingLanguage {
    CPlusPlus,
    CSharp,
    CSS,
    HTML,
    Rust,
    Javascript,
    SQL,
    Typescript,
    NoLang
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Technology {
    Azure,
    Docker,
    Dotnet,
    MongoDB,
    React,
    RestAPI,
}

pub mod programming_language;
pub mod technology;
