use dioxus::prelude::*;
use writ::data::{Project, SET_GAME};

use crate::pages::projects::custom::set_game::set_game;

use super::Render;

impl Render for Project {
    fn render(&self) -> Element {
        match self.id() {
            SET_GAME => set_game(),
            _ => self.desc.render()
        }
    }
}
