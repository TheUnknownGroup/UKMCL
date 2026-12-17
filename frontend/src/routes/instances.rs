use freya::{prelude::*};

use crate::components::instance_components::instance_list::InstanceShell;

pub fn instances() -> impl IntoElement {
    InstanceShell
}