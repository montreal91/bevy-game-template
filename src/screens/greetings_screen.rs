use crate::app_state::AppState;
use crate::trunk::ui::make_root;
use bevy::color::Color;
use bevy::input::ButtonInput;
use bevy::prelude::default;
use bevy::prelude::in_state;
use bevy::prelude::App;
use bevy::prelude::Commands;
use bevy::prelude::Component;
use bevy::prelude::FlexDirection;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::KeyCode;
use bevy::prelude::NextState;
use bevy::prelude::OnEnter;
use bevy::prelude::Res;
use bevy::prelude::ResMut;
use bevy::prelude::Text;
use bevy::prelude::TextColor;
use bevy::prelude::TextFont;
use bevy::prelude::Update;

const SCREEN: AppState = AppState::GreetingsScreen;

pub fn register(app: &mut App) {
    app.add_systems(OnEnter(AppState::GreetingsScreen), setup)
       .add_systems(
           Update,
           continue_on_enter.run_if(in_state(AppState::GreetingsScreen)),
       );
}

#[derive(Component)]
struct GreetingsRoot;

fn setup(mut commands: Commands) {
    let root_node = make_root(SCREEN, Color::BLACK, FlexDirection::Column);

    let hello_text = (
        Text::new("Hello Darkness My Old Friend"),
        TextFont {
            font_size: 48.0,
            ..default()
        },
        TextColor(Color::WHITE),
    );

    let continue_text = (
        Text::new("Press Enter to start"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::WHITE),
    );

    commands
        .spawn((root_node, GreetingsRoot))
        .with_children(|parent| {
            parent.spawn(hello_text);
            parent.spawn(continue_text);
        });
}

fn continue_on_enter(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(AppState::LoginScreen);
    }
}
