use freya::prelude::*;

#[derive(PartialEq)]
pub struct InstanceCreateButton {
    pub show_popup: State<bool>,
}

impl Component for InstanceCreateButton {
    fn render(&self) -> impl IntoElement {
        let add_icon: ImageSource = ("add_icon", include_bytes!("../../../assets/icons/add.svg")).into();
        let mut show_popup = self.show_popup;
        Button::new()
            .on_press(move |_| show_popup.set(true))
            .background(Color::BLACK.with_af32(0.30))
            .hover_background(Color::BLACK.with_af32(0.30))
            .border_fill(Color::BLACK)
            .cursor(CursorIcon::Pointer)
            .corner_radius(CornerRadius::new_all(4.))
            .child(SvgViewer::new(add_icon).width(Size::px(15.)).height(Size::px(15.)))
            .padding(Gaps::new(10., 80., 10., 80.))
    }
}