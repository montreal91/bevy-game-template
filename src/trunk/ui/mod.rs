use crate::app_state::AppState;
use crate::trunk::ui::button_builder::ButtonBuilder;
use bevy::app::AppExit;
use bevy::color::Color;
use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::ecs::system::IntoObserverSystem;
use bevy::prelude::default;
use bevy::prelude::AlignItems;
use bevy::prelude::BackgroundColor;
use bevy::prelude::ChildOf;
use bevy::prelude::Click;
use bevy::prelude::Component;
use bevy::prelude::DespawnOnExit;
use bevy::prelude::FlexDirection;
use bevy::prelude::JustifyContent;
use bevy::prelude::MessageWriter;
use bevy::prelude::Node;
use bevy::prelude::On;
use bevy::prelude::Pointer;
use bevy::prelude::Val;

pub mod button_builder;
pub mod text_input_builder;
pub mod two_col_screen;


pub fn exit_btn_click(mut trigger: On<Pointer<Click>>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
    trigger.propagate(false);
}

pub fn make_root(
    app_state: AppState,
    bg_color: Color,
    flex_direction: FlexDirection,
) -> (Node, BackgroundColor, DespawnOnExit<AppState>) {
    (
        make_node(100.0, flex_direction),
        BackgroundColor(bg_color),
        DespawnOnExit(app_state),
    )
}

pub fn spawn_menu_button<TMarker, O, M>(
    parent: &mut RelatedSpawnerCommands<ChildOf>,
    builder: &ButtonBuilder,
    marker: TMarker,
    on_click: O,
) where
    TMarker: Component,
    O: IntoObserverSystem<Pointer<Click>, (), M> + 'static,
{
    parent
        .spawn(builder.clone().build_btn_bundle(marker))
        .observe(on_click)
        .with_children(|btn| {
            btn.spawn(builder.clone().build_text_bundle());
        });
}


fn make_node(width_percent: f32, flex_direction: FlexDirection) -> Node {
    Node {
        width: Val::Percent(width_percent),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        flex_direction,
        row_gap: Val::Px(16.0),
        ..default()
    }
}
