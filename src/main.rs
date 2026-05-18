mod app_state;
mod screens;
mod trunk;
pub mod game;

use bevy::app::Startup;
use bevy::camera::Camera2d;
use bevy::camera::ClearColorConfig;
use bevy::prelude::default;
use bevy::prelude::App;
use bevy::prelude::AppExtStates;
use bevy::prelude::Camera;
use bevy::prelude::Commands;
use bevy::prelude::MonitorSelection;
use bevy::prelude::PluginGroup;
use bevy::prelude::Window;
use bevy::prelude::WindowPlugin;
use bevy::window::PresentMode;
use bevy::window::WindowMode;
use bevy::DefaultPlugins;

use crate::app_state::AppState;
use crate::game::GameContextManager;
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
        .add_systems(Startup, setup_camera)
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
