use crate::app_state::AppState;
use crate::game::add_click;
use crate::game::save::SaveStore;
use crate::game::GameContextManager;
use crate::game::GameEntity;
use crate::trunk::ui::button_builder::ButtonBuilder;
use crate::trunk::ui::spawn_menu_button;
use bevy::app::AppExit;
use bevy::app::App;
use bevy::app::Update;
use bevy::color::Color;
use bevy::input::ButtonInput;
use bevy::mesh::Meshable;
use bevy::prelude::default;
use bevy::prelude::in_state;
use bevy::prelude::Assets;
use bevy::prelude::Camera3d;
use bevy::prelude::Click;
use bevy::prelude::Commands;
use bevy::prelude::Component;
use bevy::prelude::Cuboid;
use bevy::prelude::DespawnOnExit;
use bevy::prelude::Entity;
use bevy::prelude::FlexDirection;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::JustifyContent;
use bevy::prelude::KeyCode;
use bevy::prelude::Mesh;
use bevy::prelude::Mesh3d;
use bevy::prelude::MeshMaterial3d;
use bevy::prelude::MessageWriter;
use bevy::prelude::MouseButton;
use bevy::prelude::NextState;
use bevy::prelude::Node;
use bevy::prelude::On;
use bevy::prelude::OnEnter;
use bevy::prelude::Plane3d;
use bevy::prelude::PointLight;
use bevy::prelude::Pointer;
use bevy::prelude::Query;
use bevy::prelude::Res;
use bevy::prelude::ResMut;
use bevy::prelude::Resource;
use bevy::prelude::StandardMaterial;
use bevy::prelude::Text;
use bevy::prelude::TextColor;
use bevy::prelude::TextFont;
use bevy::prelude::Transform;
use bevy::prelude::Vec3;
use bevy::prelude::With;
use bevy::ui::AlignItems;
use bevy::ui::BackgroundColor;
use bevy::ui::BorderColor;
use bevy::ui::PositionType;
use bevy::ui::UiRect;
use bevy::ui::Val;

pub fn register(app: &mut App) {
    app.init_resource::<PauseMenuState>();
    app.add_systems(OnEnter(SCREEN), setup);
    app.add_systems(Update, toggle_pause_menu.run_if(in_state(SCREEN)));
    app.add_systems(Update, process_keyboard_input.run_if(in_state(SCREEN)));
    app.add_systems(Update, process_save_load_input.run_if(in_state(SCREEN)));
    app.add_systems(Update, process_mouse_input.run_if(in_state(SCREEN)));
    app.add_systems(Update, update_game_stats_ui.run_if(in_state(SCREEN)));
}

const SCREEN: AppState = AppState::GameScreen;

#[derive(bevy::prelude::Component)]
struct GameStatsText;

#[derive(Resource, Default)]
struct PauseMenuState {
    is_paused: bool,
}

#[derive(Component)]
struct PauseMenuRoot;

#[derive(Component)]
struct ContinueButton;

#[derive(Component)]
struct BackToMainMenuButton;

#[derive(Component)]
struct BackToDesktopButton;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pause_menu_state: ResMut<PauseMenuState>,
) {
    pause_menu_state.is_paused = false;

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(16.0, 16.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.50, 0.25))),
        DespawnOnExit(SCREEN),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.65, 0.65, 0.65))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        DespawnOnExit(SCREEN),
    ));

    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
        DespawnOnExit(SCREEN),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-3.0, 3.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(SCREEN),
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Px(24.0),
                padding: UiRect::all(Val::Px(16.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
            DespawnOnExit(SCREEN),
        ))
        .with_children(|parent| {
            parent.spawn((
                GameStatsText,
                Text::new("Game ID: -\nClicks: 0"),
                TextFont {
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn toggle_pause_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut pause_menu_state: ResMut<PauseMenuState>,
    pause_menu_root: Query<Entity, With<PauseMenuRoot>>,
) {
    if !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }

    if pause_menu_state.is_paused {
        despawn_pause_menu(&mut commands, &pause_menu_root);
        pause_menu_state.is_paused = false;
    } else {
        spawn_pause_menu(&mut commands);
        pause_menu_state.is_paused = true;
    }
}

fn spawn_pause_menu(commands: &mut Commands) {
    let mut continue_btn_builder = pause_button_builder();
    continue_btn_builder.text("Continue");

    let mut main_menu_btn_builder = pause_button_builder();
    main_menu_btn_builder.text("Back to Main Menu");

    let mut desktop_btn_builder = pause_button_builder();
    desktop_btn_builder.text("Back to Desktop");

    commands
        .spawn((
            PauseMenuRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
            DespawnOnExit(SCREEN),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(360.0),
                        padding: UiRect::all(Val::Px(28.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.08, 0.08, 0.08)),
                    BorderColor::all(Color::srgb(0.5, 0.5, 0.5)),
                ))
                .with_children(|menu| {
                    menu.spawn((
                        Text::new("Paused"),
                        TextFont {
                            font_size: 42.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    spawn_menu_button(menu, &continue_btn_builder, ContinueButton, continue_click);
                    spawn_menu_button(
                        menu,
                        &main_menu_btn_builder,
                        BackToMainMenuButton,
                        back_to_main_menu_click,
                    );
                    spawn_menu_button(
                        menu,
                        &desktop_btn_builder,
                        BackToDesktopButton,
                        back_to_desktop_click,
                    );
                });
        });
}

fn pause_button_builder() -> ButtonBuilder {
    let mut builder = ButtonBuilder::new();
    builder
        .font_size(24.0)
        .width(Val::Px(280.0))
        .height(Val::Px(52.0))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .background_color(BackgroundColor(Color::srgb(0.15, 0.15, 0.15)))
        .border_color(BorderColor::all(Color::srgb(0.5, 0.5, 0.5)));
    builder
}

fn despawn_pause_menu(
    commands: &mut Commands,
    pause_menu_root: &Query<Entity, With<PauseMenuRoot>>,
) {
    for entity in pause_menu_root {
        commands.entity(entity).despawn();
    }
}

fn continue_click(
    mut trigger: On<Pointer<Click>>,
    mut commands: Commands,
    mut pause_menu_state: ResMut<PauseMenuState>,
    pause_menu_root: Query<Entity, With<PauseMenuRoot>>,
) {
    trigger.propagate(false);
    despawn_pause_menu(&mut commands, &pause_menu_root);
    pause_menu_state.is_paused = false;
}

fn back_to_main_menu_click(
    mut trigger: On<Pointer<Click>>,
    save_store: Res<SaveStore>,
    game_context: Res<GameContextManager>,
    game_entities: Query<&GameEntity>,
    mut pause_menu_state: ResMut<PauseMenuState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    trigger.propagate(false);
    save_current_game(&save_store, &game_context, &game_entities);
    pause_menu_state.is_paused = false;
    next_state.set(AppState::MainMenuScreen);
}

fn back_to_desktop_click(
    mut trigger: On<Pointer<Click>>,
    save_store: Res<SaveStore>,
    game_context: Res<GameContextManager>,
    game_entities: Query<&GameEntity>,
    mut exit: MessageWriter<AppExit>,
) {
    trigger.propagate(false);
    save_current_game(&save_store, &game_context, &game_entities);
    exit.write(AppExit::Success);
}

fn save_current_game(
    save_store: &SaveStore,
    game_context: &GameContextManager,
    game_entities: &Query<&GameEntity>,
) {
    if let Some(game_entity) = game_context
        .current_game_entity()
        .and_then(|entity| game_entities.get(entity).ok())
    {
        match save_store.save_game(game_entity) {
            Ok(()) => println!("Saved game {}", game_entity.id),
            Err(error) => eprintln!("Failed to save game: {error:?}"),
        }
    } else {
        eprintln!("Failed to save game: no current game entity");
    }
}

fn process_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    pause_menu_state: Res<PauseMenuState>,
    game_context: Res<GameContextManager>,
    game_entities: Query<&GameEntity>,
) {
    if pause_menu_state.is_paused {
        return;
    }

    if keyboard.just_pressed(KeyCode::Space) {
        if let Some(current_game_entity) = game_context.current_game_entity() {
            match game_entities.get(current_game_entity) {
                Ok(game_entity) => println!("Current game entity id: {}", game_entity.id),
                Err(_) => println!("Current game entity is not available"),
            }
        } else {
            println!("No current game entity");
        }
    }
}

fn process_save_load_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    pause_menu_state: Res<PauseMenuState>,
    save_store: Res<SaveStore>,
    mut commands: Commands,
    mut game_context: ResMut<GameContextManager>,
    game_entities: Query<&GameEntity>,
) {
    if pause_menu_state.is_paused {
        return;
    }

    if keyboard.just_pressed(KeyCode::F5) {
        if let Some(game_entity) = game_context
            .current_game_entity()
            .and_then(|entity| game_entities.get(entity).ok())
        {
            match save_store.save_game(game_entity) {
                Ok(()) => println!("Saved game {}", game_entity.id),
                Err(error) => eprintln!("Failed to save game: {error:?}"),
            }
        } else {
            eprintln!("Failed to save game: no current game entity");
        }
    }

    if keyboard.just_pressed(KeyCode::F9) {
        match save_store.load_latest_game() {
            Ok(Some(loaded_game_entity)) => {
                let loaded_id = loaded_game_entity.id;
                let entity = if let Some(current_entity) = game_context.current_game_entity() {
                    commands.entity(current_entity).insert(loaded_game_entity);
                    current_entity
                } else {
                    commands.spawn(loaded_game_entity).id()
                };
                game_context.save_current_game_entity(entity);
                println!("Loaded game {loaded_id}");
            }
            Ok(None) => eprintln!("Failed to load game: no saves found"),
            Err(error) => eprintln!("Failed to load game: {error:?}"),
        }
    }
}

fn process_mouse_input(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    pause_menu_state: Res<PauseMenuState>,
    game_context: Res<GameContextManager>,
    mut game_entities: Query<&mut GameEntity>,
) {
    if pause_menu_state.is_paused {
        return;
    }

    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    if let Some(current_game_entity) = game_context.current_game_entity() {
        if let Ok(mut game_entity) = game_entities.get_mut(current_game_entity) {
            add_click(&mut game_entity);
        }
    }
}

fn update_game_stats_ui(
    game_context: Res<GameContextManager>,
    game_entities: Query<&GameEntity>,
    mut stats_text: Query<&mut Text, With<GameStatsText>>,
) {
    let value = match game_context
        .current_game_entity()
        .and_then(|entity| game_entities.get(entity).ok())
    {
        Some(game_entity) => format!(
            "Game ID: {}\nClicks: {}",
            game_entity.id, game_entity.clicks.0
        ),
        None => "Game ID: -\nClicks: 0".to_string(),
    };

    for mut text in &mut stats_text {
        **text = value.clone();
    }
}
