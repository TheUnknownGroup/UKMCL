use freya::prelude::*;

use crate::components::instance_components::{instance_create_button::InstanceCreateButton, instance_create_popup::InstanceCreatePopup};

#[derive(PartialEq)]
pub struct InstanceShell;
#[derive(PartialEq)]
pub struct Instance {
    name: String,
    version: String,
    loader: String,
    id: usize,
}

impl Component for InstanceShell {
    fn render(&self) -> impl IntoElement {
        let show_popup = use_state(|| false);
        rect()
            .expanded()
            .horizontal()
            .padding(Gaps::new_all(3.5))
            .child(InstanceCreateButton {
                show_popup
            })
            .child(InstanceCreatePopup::new(show_popup))
            .child(ScrollView::new())
    }
}