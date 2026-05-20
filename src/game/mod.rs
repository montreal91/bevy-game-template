pub mod save;

use std::time::SystemTime;

use bevy::prelude::Component;
use bevy::prelude::Entity;
use bevy::prelude::Resource;
use uuid::Uuid;

#[derive(Component, Debug, Clone)]
pub struct GameEntity {
    pub id: Uuid,
    pub created_at: SystemTime,
    pub clicks: ClickCount,
}

impl GameEntity {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            created_at: SystemTime::now(),
            clicks: ClickCount::default(),
        }
    }
}

impl Default for GameEntity {
    fn default() -> Self {
        Self::new()
    }
}

pub fn add_click(game_entity: &mut GameEntity) {
    game_entity.clicks.0 = game_entity.clicks.0.saturating_add(1);
}

#[derive(Resource, Debug, Default)]
pub struct GameContextManager {
    current_game_entity: Option<Entity>,
}

impl GameContextManager {
    pub fn save_current_game_entity(&mut self, entity: Entity) {
        self.current_game_entity = Some(entity);
    }

    pub fn current_game_entity(&self) -> Option<Entity> {
        self.current_game_entity
    }

    pub fn clear_current_game_entity(&mut self) {
        self.current_game_entity = None;
    }
}

#[derive(Component, Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct ClickCount(pub u32);
