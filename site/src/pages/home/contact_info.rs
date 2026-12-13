use dioxus::prelude::*;

use crate::components::{Heading, HeadingSize};

#[component]
pub fn ContactInfo() -> Element {
    rsx! {
        section { id: "home-contact-info",
            Heading { size: HeadingSize::MedSmall, text: "Contact" }
            ul {
                for contact in Contact::get_contacts() {
                    li {
                        a { href: contact.get_link(), {contact.to_string()} }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Contact {
    LinkedIn,
    Email,
    Resume,
    Github
}

impl Contact {
    pub fn get_contacts() ->  Vec<Contact> {
        use Contact::*;
        
        vec![LinkedIn, Email, Resume, Github]
    }

    pub fn _get_icon<'a>(&self) -> &'a str {
        use Contact::*;

        match self {
            LinkedIn => "",
            Email => "",
            Resume => "",
            Github => ""
        }
    }

    pub fn get_link(&self) -> String {
        use Contact::*;

        let resume = asset!("/assets/doc/Hans_Bhavan_Resume.pdf");

        match self {
            LinkedIn => String::from("https://www.linkedin.com/in/hans-b-0b6aa4103/"),
            Email => String::from("mailto:hbhavan@gmail.com"),
            Resume => resume.to_string(),
            Github => String::from("https://github.com/hbhavan")
        }
    }

    pub fn to_string<'a>(&self) -> &'a str {
        use Contact::*;

        match self {
            LinkedIn => "LinkedIn",
            Email => "Email",
            Resume => "Resume",
            Github => "GitHub"
        }
    }
}
