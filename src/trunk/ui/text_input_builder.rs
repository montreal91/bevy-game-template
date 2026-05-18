use bevy::color::Color;
use bevy::prelude::default;
use bevy::prelude::BorderColor;
use bevy::prelude::Component;
use bevy::prelude::Node;
use bevy::prelude::UiRect;
use bevy::ui::Val;
use bevy_simple_text_input::TextInput;
use bevy_simple_text_input::TextInputInactive;
use bevy_simple_text_input::TextInputValue;

#[derive(Clone)]
pub struct TextInputBuilder<T: Component> {
    component: T,
    width: Val,
    height: Val,
    padding: Val,
    border: Val,
    border_color: Color,
}

impl<T: Component> TextInputBuilder<T> {
    pub fn new(component: T) -> Self {
        TextInputBuilder {
            component,
            width: Val::Px(0.0),
            height: Val::Px(0.0),
            padding: Val::Px(0.0),
            border: Val::Px(0.0),
            border_color: Color::BLACK,
        }
    }

    pub fn width(&mut self, width: Val) -> &mut Self {
        self.width = width;
        self
    }

    pub fn height(&mut self, height: Val) -> &mut Self {
        self.height = height;
        self
    }

    pub fn padding(&mut self, padding: Val) -> &mut Self {
        self.padding = padding;
        self
    }

    pub fn border(&mut self, border: Val) -> &mut Self {
        self.border = border;
        self
    }

    pub fn border_color(&mut self, border_color: Color) -> &mut Self {
        self.border_color = border_color;
        self
    }

    pub fn build(
        self,
    ) -> (
        TextInput,
        T,
        Node,
        BorderColor,
        TextInputInactive,
        TextInputValue,
    ) {
        (
            TextInput,
            self.component,
            Node {
                width: self.width,
                height: self.height,
                padding: UiRect::all(self.padding),
                border: UiRect::all(self.border),
                ..default()
            },
            BorderColor::all(self.border_color),
            TextInputInactive(true),
            TextInputValue("".to_string()),
        )
    }
}
