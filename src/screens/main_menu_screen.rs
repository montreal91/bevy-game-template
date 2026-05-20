use crate::app_state::AppState;
use crate::game::save::SaveInfo;
use crate::game::save::SaveStore;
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
use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::prelude::default;
use bevy::prelude::in_state;
use bevy::prelude::AlignItems;
use bevy::prelude::BackgroundColor;
use bevy::prelude::ChildOf;
use bevy::prelude::Click;
use bevy::prelude::Commands;
use bevy::prelude::Component;
use bevy::prelude::Entity;
use bevy::prelude::FlexDirection;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::JustifyContent;
use bevy::prelude::NextState;
use bevy::prelude::On;
use bevy::prelude::OnEnter;
use bevy::prelude::Pointer;
use bevy::prelude::Query;
use bevy::prelude::Res;
use bevy::prelude::ResMut;
use bevy::prelude::Text;
use bevy::prelude::TextColor;
use bevy::prelude::TextFont;
use bevy::prelude::With;
use bevy::ui::BorderColor;
use bevy::ui::Node;
use bevy::ui::UiRect;
use bevy::ui::Val;
use chrono::Local;
use chrono::TimeZone;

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

#[derive(Component)]
struct ContinueButton;

#[derive(Component)]
struct LoadGameButton;

#[derive(Component)]
struct BackButton;

#[derive(Component)]
struct LeftPanel;

#[derive(Component)]
struct RightPanel;

#[derive(Component)]
struct RightPanelContent;

#[derive(Component)]
struct LoadGamePanel;

#[derive(Component)]
struct SaveGameButton {
    save_id: String,
}

fn setup(mut commands: Commands) {
    let root_node = make_root(SCREEN, Color::BLACK, FlexDirection::Row);
    let screen = make_screen(
        SCREEN,
        Color::linear_rgb(0.05, 0.05, 0.05),
        Color::BLACK,
        75.0,
        25.0,
    );

    commands
        .spawn((root_node, MainMenuRoot))
        .with_children(|parent| {
            parent.spawn((screen.left_col, LeftPanel));
            parent.spawn((screen.right_col, RightPanel)).with_children(|col| {
                spawn_main_menu_content(col);
            });
        });
}

fn spawn_main_menu_content(parent: &mut RelatedSpawnerCommands<ChildOf>) {
    parent
        .spawn((
            RightPanelContent,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|content| {
            content.spawn((
                Text::new("Das Spiel"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            let mut new_game_btn_builder = main_menu_button_builder();
            new_game_btn_builder.text("New Game");

            let mut continue_btn_builder = main_menu_button_builder();
            continue_btn_builder.text("Continue");

            let mut load_game_btn_builder = main_menu_button_builder();
            load_game_btn_builder.text("Load Game");

            let mut exit_btn_builder = main_menu_button_builder();
            exit_btn_builder.text("Exit");

            spawn_menu_button(
                content,
                &continue_btn_builder,
                ContinueButton,
                continue_click,
            );
            spawn_menu_button(content, &new_game_btn_builder, NewGameButton, new_game_click);
            spawn_menu_button(
                content,
                &load_game_btn_builder,
                LoadGameButton,
                load_game_click,
            );
            spawn_menu_button(content, &exit_btn_builder, ExitButton, exit_btn_click);
        });
}

fn main_menu_button_builder() -> ButtonBuilder {
    let mut builder = ButtonBuilder::new();
    builder
        .font_size(24.0)
        .width(Val::Px(200.0))
        .height(Val::Px(52.0))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .background_color(BackgroundColor(Color::srgb(0.15, 0.15, 0.15)))
        .border_color(BorderColor::all(Color::srgb(0.5, 0.5, 0.5)));
    builder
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

fn load_game_click(
    mut trigger: On<Pointer<Click>>,
    mut commands: Commands,
    save_store: Res<SaveStore>,
    left_panel: Query<Entity, With<LeftPanel>>,
    load_game_panel: Query<Entity, With<LoadGamePanel>>,
) {
    trigger.propagate(false);

    for entity in &load_game_panel {
        commands.entity(entity).despawn();
    }

    let saves = save_store.list_saves().unwrap_or_else(|error| {
        eprintln!("Failed to list saves: {error:?}");
        Vec::new()
    });

    for entity in &left_panel {
        spawn_save_list(&mut commands, entity, saves.clone());
    }
}

fn spawn_save_list(commands: &mut Commands, left_panel: Entity, saves: Vec<SaveInfo>) {
    commands.entity(left_panel).with_children(|panel| {
        panel
            .spawn((
                LoadGamePanel,
                Node {
                    width: Val::Percent(90.0),
                    height: Val::Percent(90.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    justify_content: JustifyContent::FlexStart,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.08, 0.08, 0.08)),
                BorderColor::all(Color::srgb(0.5, 0.5, 0.5)),
            ))
            .with_children(|content| {
                content.spawn((
                    Text::new("Load Game"),
                    TextFont {
                        font_size: 36.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

                if saves.is_empty() {
                    content.spawn((
                        Text::new("No saved games"),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.75, 0.75, 0.75)),
                    ));
                } else {
                    for save in saves {
                        spawn_save_button(content, save);
                    }
                }

                let mut back_btn_builder = main_menu_button_builder();
                back_btn_builder.text("Back");
                spawn_menu_button(content, &back_btn_builder, BackButton, back_click);
            });
    });
}

fn spawn_save_button(
    parent: &mut RelatedSpawnerCommands<ChildOf>,
    save: SaveInfo,
) {
    let mut save_btn_builder = ButtonBuilder::new();
    save_btn_builder
        .text(&format!(
            "{}\nUpdated: {}\nCreated: {}",
            short_save_id(&save.id),
            format_timestamp(save.last_updated_at),
            format_timestamp(save.created_at),
        ))
        .font_size(16.0)
        .width(Val::Px(500.0))
        .height(Val::Px(120.0))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .background_color(BackgroundColor(Color::srgb(0.15, 0.15, 0.15)))
        .border_color(BorderColor::all(Color::srgb(0.5, 0.5, 0.5)));

    spawn_menu_button(
        parent,
        &save_btn_builder,
        SaveGameButton { save_id: save.id },
        save_game_click,
    );
}

fn short_save_id(id: &str) -> String {
    id.chars().take(8).collect()
}

fn format_timestamp(timestamp_millis: i64) -> String {
    Local
        .timestamp_millis_opt(timestamp_millis)
        .single()
        .map(|timestamp| timestamp.format("%-d %B %Y %H:%M:%S").to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

fn back_click(
    mut trigger: On<Pointer<Click>>,
    mut commands: Commands,
    load_game_panel: Query<Entity, With<LoadGamePanel>>,
) {
    trigger.propagate(false);

    for entity in &load_game_panel {
        commands.entity(entity).despawn();
    }
}

fn continue_click(
    mut trigger: On<Pointer<Click>>,
    save_store: Res<SaveStore>,
    mut commands: Commands,
    mut game_context: ResMut<GameContextManager>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    trigger.propagate(false);

    match save_store.load_latest_game() {
        Ok(Some(loaded_game_entity)) => {
            let entity = commands.spawn(loaded_game_entity).id();
            game_context.save_current_game_entity(entity);
            next_state.set(AppState::GameScreen);
        }
        Ok(None) => eprintln!("Failed to continue game: no saves found"),
        Err(error) => eprintln!("Failed to continue game: {error:?}"),
    }
}

fn save_game_click(
    mut trigger: On<Pointer<Click>>,
    save_buttons: Query<&SaveGameButton>,
    save_store: Res<SaveStore>,
    mut commands: Commands,
    mut game_context: ResMut<GameContextManager>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    trigger.propagate(false);

    let Ok(save_button) = save_buttons.get(trigger.entity) else {
        return;
    };

    match save_store.load_game(&save_button.save_id) {
        Ok(Some(loaded_game_entity)) => {
            let entity = commands.spawn(loaded_game_entity).id();
            game_context.save_current_game_entity(entity);
            next_state.set(AppState::GameScreen);
        }
        Ok(None) => eprintln!("Failed to load game: save {} not found", save_button.save_id),
        Err(error) => eprintln!("Failed to load game: {error:?}"),
    }
}
