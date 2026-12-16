use freya::prelude::*;

#[derive(PartialEq, Clone)]
pub struct InstanceCreateButton;

impl Component for InstanceCreateButton {
    fn render(&self) -> impl IntoElement {
        rect()
    }
}