use dioxus::prelude::Element;

pub trait Listable {
    fn row(&self) -> Element;
}
