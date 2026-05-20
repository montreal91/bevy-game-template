use crate::game::ClickCount;
use crate::game::GameEntity;
use bevy::prelude::Resource;
use rusqlite::named_params;
use rusqlite::Connection;
use serde::Deserialize;
use serde::Serialize;
use std::path::PathBuf;
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Resource, Debug, Clone)]
pub struct SaveStore {
    database_path: PathBuf,
}

impl Default for SaveStore {
    fn default() -> Self {
        Self {
            database_path: default_save_database_path(),
        }
    }
}

impl SaveStore {
    pub fn new(database_path: impl Into<PathBuf>) -> Self {
        Self {
            database_path: database_path.into(),
        }
    }

    pub fn initialize(&self) -> rusqlite::Result<()> {
        if let Some(parent) = self.database_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }

        let connection = self.open_connection()?;
        connection.execute(
            "CREATE TABLE IF NOT EXISTS saves (
                id TEXT PRIMARY KEY NOT NULL,
                created_at INTEGER NOT NULL,
                last_updated_at INTEGER NOT NULL,
                state TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    pub fn save_game(&self, game_entity: &GameEntity) -> Result<(), SaveGameError> {
        let connection = self.open_connection()?;
        let state = SavedGameState::from_game_entity(game_entity)?;
        let state_json = serde_json::to_string(&state)?;
        let now = unix_timestamp_millis(SystemTime::now())?;

        connection.execute(
            "INSERT INTO saves (id, created_at, last_updated_at, state)
            VALUES (:id, :created_at, :last_updated_at, :state)
            ON CONFLICT(id) DO UPDATE SET
                last_updated_at = excluded.last_updated_at,
                state = excluded.state",
            named_params! {
                ":id": state.id,
                ":created_at": state.created_at,
                ":last_updated_at": now,
                ":state": state_json,
            },
        )?;

        Ok(())
    }

    pub fn load_latest_game(&self) -> Result<Option<GameEntity>, SaveGameError> {
        let connection = self.open_connection()?;
        let mut statement =
            connection.prepare("SELECT state FROM saves ORDER BY last_updated_at DESC LIMIT 1")?;
        let mut rows = statement.query([])?;

        let Some(row) = rows.next()? else {
            return Ok(None);
        };

        let state_json: String = row.get(0)?;
        let state = serde_json::from_str::<SavedGameState>(&state_json)?;
        Ok(Some(state.into_game_entity()?))
    }

    pub fn load_game(&self, id: &str) -> Result<Option<GameEntity>, SaveGameError> {
        let connection = self.open_connection()?;
        let mut statement = connection.prepare("SELECT state FROM saves WHERE id = :id LIMIT 1")?;
        let mut rows = statement.query(named_params! { ":id": id })?;

        let Some(row) = rows.next()? else {
            return Ok(None);
        };

        let state_json: String = row.get(0)?;
        let state = serde_json::from_str::<SavedGameState>(&state_json)?;
        Ok(Some(state.into_game_entity()?))
    }

    pub fn list_saves(&self) -> Result<Vec<SaveInfo>, SaveGameError> {
        let connection = self.open_connection()?;
        let mut statement = connection.prepare(
            "SELECT id, created_at, last_updated_at
            FROM saves
            ORDER BY last_updated_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(SaveInfo {
                id: row.get(0)?,
                created_at: row.get(1)?,
                last_updated_at: row.get(2)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    fn open_connection(&self) -> rusqlite::Result<Connection> {
        Connection::open(&self.database_path)
    }
}

#[derive(Debug, Clone)]
pub struct SaveInfo {
    pub id: String,
    pub created_at: i64,
    pub last_updated_at: i64,
}

#[derive(Debug)]
pub enum SaveGameError {
    Database(rusqlite::Error),
    Serialization(serde_json::Error),
    TimeBeforeUnixEpoch,
    InvalidSavedGameId(uuid::Error),
}

impl From<rusqlite::Error> for SaveGameError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

impl From<serde_json::Error> for SaveGameError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}

impl From<uuid::Error> for SaveGameError {
    fn from(error: uuid::Error) -> Self {
        Self::InvalidSavedGameId(error)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedGameState {
    id: String,
    created_at: i64,
    clicks: u32,
}

impl SavedGameState {
    fn from_game_entity(game_entity: &GameEntity) -> Result<Self, SaveGameError> {
        Ok(Self {
            id: game_entity.id.to_string(),
            created_at: unix_timestamp_millis(game_entity.created_at)?,
            clicks: game_entity.clicks.0,
        })
    }

    fn into_game_entity(self) -> Result<GameEntity, SaveGameError> {
        Ok(GameEntity {
            id: Uuid::parse_str(&self.id)?,
            created_at: SystemTime::UNIX_EPOCH
                + std::time::Duration::from_millis(self.created_at as u64),
            clicks: ClickCount(self.clicks),
        })
    }
}

fn unix_timestamp_millis(time: SystemTime) -> Result<i64, SaveGameError> {
    let duration = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|_| SaveGameError::TimeBeforeUnixEpoch)?;
    Ok(duration.as_millis() as i64)
}

fn default_save_database_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("resources")
        .join("saves.sqlite3")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn saves_and_loads_latest_game() {
        let database_path = test_database_path();
        let save_store = SaveStore::new(database_path.clone());
        let game_entity = GameEntity {
            id: Uuid::new_v4(),
            created_at: SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(12_345),
            clicks: ClickCount(7),
        };

        save_store.initialize().unwrap();
        save_store.save_game(&game_entity).unwrap();

        let loaded_game_entity = save_store.load_latest_game().unwrap().unwrap();
        assert_eq!(loaded_game_entity.id, game_entity.id);
        assert_eq!(
            unix_timestamp_millis(loaded_game_entity.created_at).unwrap(),
            unix_timestamp_millis(game_entity.created_at).unwrap()
        );
        assert_eq!(loaded_game_entity.clicks, game_entity.clicks);

        fs::remove_file(database_path).unwrap();
    }

    #[test]
    fn lists_saves_by_last_updated_descending() {
        let database_path = test_database_path();
        let save_store = SaveStore::new(database_path.clone());
        let first_game_entity = GameEntity {
            id: Uuid::new_v4(),
            created_at: SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(1_000),
            clicks: ClickCount(1),
        };
        let second_game_entity = GameEntity {
            id: Uuid::new_v4(),
            created_at: SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(2_000),
            clicks: ClickCount(2),
        };

        save_store.initialize().unwrap();
        save_store.save_game(&first_game_entity).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        save_store.save_game(&second_game_entity).unwrap();

        let saves = save_store.list_saves().unwrap();
        assert_eq!(saves.len(), 2);
        assert_eq!(saves[0].id, second_game_entity.id.to_string());
        assert_eq!(saves[1].id, first_game_entity.id.to_string());

        fs::remove_file(database_path).unwrap();
    }

    fn test_database_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "bevy-game-template-test-{}.sqlite3",
            Uuid::new_v4()
        ))
    }
}
