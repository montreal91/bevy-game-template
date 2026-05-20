use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::prelude::KeyCode;
use bevy::prelude::MessageWriter;
use bevy::prelude::Res;
pub mod ui;

pub fn exit_on_esc(keyboard: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
