use crate::app_state::AppState;
use crate::game::add_click;
use crate::game::GameContextManager;
use crate::game::GameEntity;
use crate::trunk::exit_on_esc;
use bevy::app::App;
use bevy::app::Update;
use bevy::color::Color;
use bevy::input::ButtonInput;
use bevy::mesh::Meshable;
use bevy::prelude::default;
use bevy::prelude::in_state;
use bevy::prelude::Assets;
use bevy::prelude::Camera3d;
use bevy::prelude::Commands;
use bevy::prelude::Cuboid;
use bevy::prelude::DespawnOnExit;
use bevy::prelude::FlexDirection;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::JustifyContent;
use bevy::prelude::KeyCode;
use bevy::prelude::Mesh;
use bevy::prelude::Mesh3d;
use bevy::prelude::MeshMaterial3d;
use bevy::prelude::MouseButton;
use bevy::prelude::Node;
use bevy::prelude::OnEnter;
use bevy::prelude::Plane3d;
use bevy::prelude::PointLight;
use bevy::prelude::Query;
use bevy::prelude::Res;
use bevy::prelude::ResMut;
use bevy::prelude::StandardMaterial;
use bevy::prelude::Text;
use bevy::prelude::TextColor;
use bevy::prelude::TextFont;
use bevy::prelude::Transform;
use bevy::prelude::Vec3;
use bevy::prelude::With;
use bevy::ui::AlignItems;
use bevy::ui::BackgroundColor;
use bevy::ui::PositionType;
use bevy::ui::UiRect;
use bevy::ui::Val;

pub fn register(app: &mut App) {
    app.add_systems(OnEnter(SCREEN), setup);
    app.add_systems(Update, exit_on_esc.run_if(in_state(SCREEN)));
    app.add_systems(Update, process_keyboard_input.run_if(in_state(SCREEN)));
    app.add_systems(Update, process_mouse_input.run_if(in_state(SCREEN)));
    app.add_systems(Update, update_game_stats_ui.run_if(in_state(SCREEN)));
}

const SCREEN: AppState = AppState::GameScreen;

#[derive(bevy::prelude::Component)]
struct GameStatsText;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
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

fn process_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    game_context: Res<GameContextManager>,
    game_entities: Query<&GameEntity>,
) {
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

fn process_mouse_input(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    game_context: Res<GameContextManager>,
    mut game_entities: Query<&mut GameEntity>,
) {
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
