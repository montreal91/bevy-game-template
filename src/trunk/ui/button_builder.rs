use bevy::prelude;
use bevy::prelude::Component;
use bevy::prelude::Text;
use bevy::text::TextColor;
use bevy::text::TextFont;
use bevy::ui::AlignItems;
use bevy::ui::BackgroundColor;
use bevy::ui::BorderColor;
use bevy::ui::JustifyContent;
use bevy::ui::Node;
use bevy::ui::Val;
use bevy::utils::default;

#[derive(Clone)]
pub struct ButtonBuilder {
    text: String,
    width: Val,
    height: Val,
    justify_content: JustifyContent,
    align_items: AlignItems,
    background_color: BackgroundColor,
    border_color: BorderColor,
    font_size: f32,
    text_color: TextColor,
}

impl ButtonBuilder {
    pub fn new() -> Self {
        ButtonBuilder {
            text: "".to_string(),
            width: Val::Auto,
            height: Val::Auto,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            background_color: BackgroundColor::DEFAULT,
            border_color: BorderColor::DEFAULT,
            font_size: 10.0,
            text_color: TextColor::WHITE,
        }
    }

    pub fn text(&mut self, text: &str) -> &mut Self {
        self.text = text.to_string();
        self
    }

    pub fn width(&mut self, width: Val) -> &mut Self {
        self.width = width;
        self
    }

    pub fn height(&mut self, height: Val) -> &mut Self {
        self.height = height;
        self
    }

    pub fn justify_content(&mut self, justify_content: JustifyContent) -> &mut Self {
        self.justify_content = justify_content;
        self
    }

    pub fn align_items(&mut self, align_items: AlignItems) -> &mut Self {
        self.align_items = align_items;
        self
    }

    pub fn background_color(&mut self, background_color: BackgroundColor) -> &mut Self {
        self.background_color = background_color;
        self
    }

    pub fn border_color(&mut self, border_color: BorderColor) -> &mut Self {
        self.border_color = border_color;
        self
    }

    pub fn font_size(&mut self, font_size: f32) -> &mut Self {
        self.font_size = font_size;
        self
    }

    pub fn build_btn_bundle<T: Component>(
        self,
        component: T,
    ) -> (T, prelude::Button, Node, BackgroundColor, BorderColor) {
        let node = Node {
            width: self.width,
            height: self.height,
            justify_content: self.justify_content,
            align_items: self.align_items,
            ..default()
        };

        (
            component,
            prelude::Button,
            node,
            self.background_color,
            self.border_color,
        )
    }

    pub fn build_text_bundle(self) -> (Text, TextFont, TextColor) {
        (
            Text::new(self.text.to_string()),
            TextFont {
                font_size: self.font_size,
                ..default()
            },
            self.text_color,
        )
    }
}
