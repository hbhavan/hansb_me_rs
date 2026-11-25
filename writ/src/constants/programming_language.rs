use std::str::FromStr;
use std::fmt::Display;

use super::ProgrammingLanguage;

impl ProgrammingLanguage {
    pub fn get_languages() -> Vec<ProgrammingLanguage> {
        use ProgrammingLanguage::*;

        vec![
            CPlusPlus,
            CSharp,
            CSS,
            HTML,
            Javascript,
            Rust,
            SQL,
            Typescript
        ]
    }

    pub fn parse(s: &String) -> Option<Self> {
        use ProgrammingLanguage::*;

        match s.to_uppercase().replace(" ", "").as_str() {
            "C++" | "CPP" => Some(CPlusPlus),
            "C#" | "CSHARP" => Some(CSharp),
            "CSS" => Some(CSS),
            "HTML" => Some(HTML),
            "JS" | "JAVASCRIPT" => Some(Javascript),
            "RUST" => Some(Rust),
            "SQL" => Some(SQL),
            "TS" | "TYPESCRIPT" => Some(Typescript),
            _ => None
        }
    }

    pub fn parse_char(c: &[char]) -> Self {
        Self::parse(&c.iter().collect()).unwrap_or(ProgrammingLanguage::NoLang)
    }

    pub fn get_alias(&self) -> String {
        use ProgrammingLanguage::*;

        let alias = match self {
            CPlusPlus => "cpp",
            CSharp => "cs",
            CSS => "css",
            HTML => "html",
            Javascript => "js",
            Rust => "rs",
            SQL => "sql",
            Typescript => "ts",
            NoLang => ""
        };

        String::from(alias)
    }

    pub fn as_str<'a>(&self) -> &'a str {
        use ProgrammingLanguage::*;

        match self {
            CPlusPlus => "C++",
            CSharp => "C#",
            CSS => "CSS",
            HTML => "HTML",
            Javascript => "Javascript",
            Rust => "Rust",
            SQL => "SQL",
            Typescript => "Typescript",
            NoLang => ""
        }
    }
}

impl Display for ProgrammingLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.as_str();

        write!(f, "{s}")
    }
}

impl FromStr for ProgrammingLanguage {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match ProgrammingLanguage::parse(&s.to_string()) {
            Some(l) => Ok(l),
            None => Err(String::from("Invalid programming language"))
        }
    }
}

