use freya::{borderless::BorderlessPlugin, prelude::*, router::*};
use utils::check;
use crate::routes::*;

pub mod components;
pub mod routes;
pub mod layout;
fn main() {
    let _ = check();
    
    launch(
        LaunchConfig::new()
            .with_font("A Pompadour", Bytes::from_static(include_bytes!("../assets/fonts/A_Pompadour/02_APompadourTextSample.ttf")))
            .with_font("Alata", Bytes::from_static(include_bytes!("../assets/fonts/Alata/alata-regular.ttf")))
            .with_font("Alegreya", Bytes::from_static(include_bytes!("../assets/fonts/Alegreya/AlegreyaSans-Regular.otf")))
            .with_plugin(BorderlessPlugin::new())
            .with_window(WindowConfig::new(app)
                .with_min_size(1366., 768.)
                .with_size(1366., 768.)
                .with_transparency(true)
                .with_decorations(false)
                .with_background(Color::TRANSPARENT)
                .with_title("UKMCL")
                .with_icon(LaunchConfig::window_icon(include_bytes!("../assets/icons/icon.png")))
            )
    );
}

fn app() -> impl IntoElement {   
    Router::<Pages>::new(|| RouterConfig::default())
}
