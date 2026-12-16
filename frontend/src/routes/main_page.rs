use freya::{prelude::*};
use utils::C;

pub fn home() -> impl IntoElement {
    rect()
        .horizontal()
        .expanded()
        .child(
            rect()
                .child(
                    label()
                        .text("Welcome!")
                        .text_align(TextAlign::Center)
                        .font_size(25)
                        .line_height(Some(1.15))
                        .padding(Gaps::new(5., 0., 3., 0.))
                        .color(C::W.value())
                        .font_family("A Pompadour")
                )
                .background(C::AB950.with_opacity(0.80))
                .rounded_sm()
                .width(Size::Fill)
        ).padding(Gaps::new_all(3.5))
}