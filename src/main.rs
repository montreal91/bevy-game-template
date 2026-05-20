mod app_state;
pub mod game;
mod screens;
mod trunk;

use bevy::DefaultPlugins;
use bevy::app::Startup;
use bevy::camera::Camera2d;
use bevy::camera::ClearColorConfig;
use bevy::prelude::App;
use bevy::prelude::AppExtStates;
use bevy::prelude::Camera;
use bevy::prelude::Commands;
use bevy::prelude::MonitorSelection;
use bevy::prelude::PluginGroup;
use bevy::prelude::Window;
use bevy::prelude::WindowPlugin;
use bevy::prelude::default;
use bevy::window::PresentMode;
use bevy::window::WindowMode;

use crate::app_state::AppState;
use crate::game::GameContextManager;
use crate::game::save::SaveStore;
use crate::screens::ScreensPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Simple Game Template".to_string(),
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .init_resource::<GameContextManager>()
        .init_resource::<SaveStore>()
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, setup_save_store)
        .add_plugins(ScreensPlugin)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
    ));
}

fn setup_save_store(save_store: bevy::prelude::Res<SaveStore>) {
    if let Err(error) = save_store.initialize() {
        eprintln!("Failed to initialize save store: {error:?}");
    }
}
