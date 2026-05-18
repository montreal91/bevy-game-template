use crate::app_state::AppState;
use crate::game::GameContextManager;
use crate::game::GameEntity;
use crate::trunk::exit_on_esc;
use crate::trunk::ui::button_builder::ButtonBuilder;
use crate::trunk::ui::exit_btn_click;
use crate::trunk::ui::make_root;
use crate::trunk::ui::spawn_menu_button;
use crate::trunk::ui::two_col_screen::make_screen;
use bevy::app::App;
use bevy::app::Update;
use bevy::color::Color;
use bevy::prelude::default;
use bevy::prelude::in_state;
use bevy::prelude::AlignItems;
use bevy::prelude::BackgroundColor;
use bevy::prelude::Click;
use bevy::prelude::Commands;
use bevy::prelude::Component;
use bevy::prelude::FlexDirection;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::JustifyContent;
use bevy::prelude::NextState;
use bevy::prelude::On;
use bevy::prelude::OnEnter;
use bevy::prelude::Pointer;
use bevy::prelude::ResMut;
use bevy::prelude::Text;
use bevy::prelude::TextColor;
use bevy::prelude::TextFont;
use bevy::ui::BorderColor;
use bevy::ui::Val;

const SCREEN: AppState = AppState::MainMenuScreen;

pub fn register(app: &mut App) {
    app.add_systems(OnEnter(SCREEN), setup);
    app.add_systems(Update, exit_on_esc.run_if(in_state(SCREEN)));
}

#[derive(Component)]
struct MainMenuRoot;

#[derive(Component)]
struct ExitButton;

#[derive(Component)]
struct NewGameButton;

fn setup(mut commands: Commands) {
    let root_node = make_root(SCREEN, Color::BLACK, FlexDirection::Row);
    let screen = make_screen(
        SCREEN,
        Color::linear_rgb(0.05, 0.05, 0.05),
        Color::BLACK,
        75.0,
        25.0,
    );

    let title_text = (
        Text::new("Das Spiel"),
        TextFont {
            font_size: 48.0,
            ..default()
        },
        TextColor(Color::WHITE),
    );

    let mut exit_btn_builder = ButtonBuilder::new();
    exit_btn_builder
        .text("Exit")
        .font_size(24.0)
        .width(Val::Px(200.0))
        .height(Val::Px(52.0))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .background_color(BackgroundColor(Color::srgb(0.15, 0.15, 0.15)))
        .border_color(BorderColor::all(Color::srgb(0.5, 0.5, 0.5)));

    let mut new_game_btn_builder = ButtonBuilder::new();
    new_game_btn_builder
        .text("New Game")
        .font_size(24.0)
        .width(Val::Px(200.0))
        .height(Val::Px(52.0))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .background_color(BackgroundColor(Color::srgb(0.15, 0.15, 0.15)))
        .border_color(BorderColor::all(Color::srgb(0.5, 0.5, 0.5)));

    commands
        .spawn((root_node, MainMenuRoot))
        .with_children(|parent| {
            parent.spawn(screen.left_col);
            parent.spawn(screen.right_col).with_children(|col| {
                col.spawn(title_text);
                spawn_menu_button(col, &new_game_btn_builder, NewGameButton, new_game_click);
                spawn_menu_button(col, &exit_btn_builder, ExitButton, exit_btn_click);
            });
        });
}

fn new_game_click(
    mut trigger: On<Pointer<Click>>,
    mut commands: Commands,
    mut game_context: ResMut<GameContextManager>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    trigger.propagate(false);
    let game_entity = commands.spawn(GameEntity::new()).id();
    game_context.save_current_game_entity(game_entity);
    next_state.set(AppState::GameScreen);
}
