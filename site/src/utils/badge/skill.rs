
impl BadgeItem for Skill {
    fn label(&self) -> String {
        self.as_str().to_string()
    }

    fn icon(&self) -> dioxus::prelude::Asset {
        use Skill::*;
        match self {
            Docker => asset!("../../assets/img/icon/skill/dotnet.png"),
            Dotnet => asset!("../../assets/img/icon/skill/dotnet.png"),
            Rust => asset!("../../assets/img/icon/skill/rust.png"),
            React => asset!("../../assets/img/icon/skill/react.png"),
            Typescript => asset!("../../assets/img/icon/skill/typescript.png"),
            SQL => asset!("../../assets/img/icon/skill/sql.png"),
            MongoDB => asset!("../../assets/img/icon/skill/mongodb.png"),
            Azure => asset!("../../assets/img/icon/skill/azure.png")
        }
    }
    
    fn style(&self) -> String {
        format!("color: {bg}", bg = "")
    }
}
