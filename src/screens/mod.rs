use bevy::app::App;
use bevy::app::Plugin;

pub mod greetings_screen;
pub mod main_menu_screen;
pub mod game_screen;

pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        greetings_screen::register(app);
        // login_screen::register(app);
        main_menu_screen::register(app);
        // multiplayer_screen::register(app);
        game_screen::register(app);
    }
}
