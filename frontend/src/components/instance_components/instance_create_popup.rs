use freya::{animation::{AnimColor, AnimNum, AnimatedValue, Ease, Function, OnChange, OnCreation, use_animation_with_dependencies}, prelude::*};
use freya_css::CssExt;
use utils::C;

// Disclaimer: A good majority of the following code has been taken from the provided Freya component: Popup. 
// It didn't have the customiziation I wanted so I copied everything I could.

#[derive(PartialEq)]
pub struct InstanceCreatePopup {
    show_popup: State<bool>,
    children: Vec<Element>,
    on_close_request: Option<EventHandler<()>>,
    close_on_escape_key: bool,
    key: DiffKey,
}

impl InstanceCreatePopup {
    pub fn new(show_popup: State<bool>) -> Self {
        Self {
            show_popup,
            children: vec![],
            on_close_request: None,
            close_on_escape_key: true,
            key: DiffKey::None
        }
    }

    pub fn on_close_request(mut self, on_close_request: impl Into<EventHandler<()>>) -> Self {
        self.on_close_request = Some(on_close_request.into());
        self
    }
}

impl KeyExt for InstanceCreatePopup {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl ChildrenExt for InstanceCreatePopup {
    fn children_mut(&mut self) -> &mut Vec<Element> {
        &mut self.children
    }
}

impl Component for InstanceCreatePopup {
    fn render(&self) -> impl IntoElement {
        let show = *self.show_popup.read();
        let background_animation = use_animation_with_dependencies(&show, |conf, show| {
            conf.on_creation(OnCreation::Finish);
            conf.on_change(OnChange::Rerun);
            let value = AnimColor::new((0, 0, 0, 0), (0, 0, 0, 150)).time(150);
            if *show { value } else { value.into_reversed() }
        });

        let content_animation = use_animation_with_dependencies(&show, |conf, _| {
            conf.on_creation(OnCreation::Finish);
            conf.on_change(OnChange::Rerun);
            (
                AnimNum::new(0.85, 1.)
                    .time(250)
                    .ease(Ease::Out)
                    .function(Function::Expo),
                AnimNum::new(0.2, 1.)
                    .time(250)
                    .ease(Ease::Out)
                    .function(Function::Expo)
            )
        });

        let background_color = background_animation.get().value();
        let should_render = show || background_color.a() > 0;

        let mut request_to_close = {
            let mut show_popup = self.show_popup;
            let handler = self.on_close_request.clone();
            move || {
                show_popup.set(false);
                if let Some(h) = &handler {
                    h.call(());
                }
            }
        };

        let on_global_key_down = {
            let close = self.close_on_escape_key;
            let mut req = request_to_close.clone();
            move |e: Event<KeyboardEventData>| {
                if close && e.key == Key::Named(NamedKey::Escape) {
                    req();
                }
            }
        };

        rect()
            .layer(Layer::Overlay)
            .position(Position::new_global())
            .maybe_child(should_render.then(|| {
                let (scale, opacity) = &*content_animation.read();
                let (scale, opacity) = if show {
                    (scale.value(), opacity.value())
                } else {
                    (1., 0.)
                };

                InstanceCreatePopupBackground::new(
                    rect()
                        .scale((scale, scale))
                        .opacity(opacity)
                        .corner_radius(4.)
                        .shadow(Shadow::new().y(4.).blur(5.).color((0, 0, 0, 30)))
                        .width(Size::px(250.))
                        .on_global_key_down(on_global_key_down)
                        .background(C::C600.value())
                        .child(
                            label()
                                .text("Instance Name")
                                .css("color: white; font-size: 28px;")
                                .font_family("A Pompadour")
                        )
                        .into(),
                    move |_| {
                        request_to_close();
                    },
                    background_color
                )
            }))
    }
}

#[derive(PartialEq)]
pub struct InstanceCreatePopupBackground {
    pub children: Element,
    pub on_press: EventHandler<Event<PressEventData>>,
    pub background: Color,
}

impl InstanceCreatePopupBackground {
    pub fn new(children: Element, on_press: impl Into<EventHandler<Event<PressEventData>>>, background: Color) -> Self {
        Self {
            children,
            on_press: on_press.into(),
            background,
        }
    }
}

impl Component for InstanceCreatePopupBackground {
    fn render(&self) -> impl IntoElement {
        let on_press = self.on_press.clone();

        rect()
            .child(
                rect()
                    .on_press(on_press)
                    .position(Position::new_global().top(0.).left(0.))
                    .height(Size::window_percent(100.))
                    .width(Size::window_percent(100.))
                    .background(self.background)
            )
            .child(
                rect()
                    .position(Position::new_global().top(0.).left(0.))
                    .height(Size::window_percent(100.))
                    .width(Size::window_percent(100.))
                    .center()
                    .child(self.children.clone())
            )
    }
}