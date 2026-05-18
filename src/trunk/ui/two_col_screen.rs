use crate::app_state::AppState;
use crate::trunk::ui::make_node;
use bevy::color::Color;
use bevy::prelude::DespawnOnExit;
use bevy::prelude::Node;
use bevy::prelude::{BackgroundColor, FlexDirection};

pub struct TwoColScreen {
    pub left_col: (Node, BackgroundColor, DespawnOnExit<AppState>),
    pub right_col: (Node, BackgroundColor, DespawnOnExit<AppState>),
}

pub fn make_screen(
    app_state: AppState,
    left_bg_color: Color,
    right_bg_color: Color,
    left_percent: f32,
    right_percent: f32,
) -> TwoColScreen {

    let left_col = (
        make_node(left_percent, FlexDirection::Column),
        BackgroundColor(left_bg_color),
        DespawnOnExit(app_state.clone()),
    );

    let right_col = (
        make_node(right_percent, FlexDirection::Column),
        BackgroundColor(right_bg_color),
        DespawnOnExit(app_state.clone()),
    );

    TwoColScreen {
        left_col,
        right_col,
    }
}
