use freya::{prelude::*};
use freya_css::CssExt;
use utils::C;

pub fn settings() -> impl IntoElement {
    rect()
        .horizontal()
        .expanded()
        .child(
            rect()
                .child(
                    label()
                        .class("config")
                        .text("Config")
                        .font_family("A Pompadour")
                )
                .child(
                    rect()
                        .width(Size::px(180.))
                        .child(
                            rect()
                                .child(
                                    label()
                                        .text("Login")
                                        .class("login")
                                        .font_family("A Pompadour")
                                )
                        )
                        .child(
                            Button::new()
                                .child(
                                    label()
                                        .text("Microsoft Login")
                                        .font_size(20)
                                        .font_family("A Pompadour")
                                )
                                .cursor(Some(CursorIcon::Pointer))
                                .hover_background(C::AB600.value())
                                .background(C::AB600.value())
                                .border_fill(Color::TRANSPARENT)
                                .corner_radius(CornerRadius::new_all(4.))
                                .width(Size::fill())
                        )
                        .background(C::AB950.value())
                        .corner_radius(CornerRadius::new_all(4.))
                        .padding(Gaps::new_all(4.))
                )
                .background(C::D.with_opacity(0.80))
                .rounded_sm()
                .padding(Gaps::new_all(4.))
                .width(Size::Fill)
        ).padding(Gaps::new_all(3.5))
}