use std::{error::Error, fs, io, path::Path, time::Duration};

use rusqlite::{Connection, Result, TransactionBehavior, params};

pub type Id = i64;

pub struct Project {
    pub id: Id,
    pub name: String,
}

pub struct Chat {
    pub id: Id,
    pub title: String,
    pub project: Option<Id>,
    pub pinned: bool,
    pub draft: String,
    pub demo: Option<i64>,
}

pub struct Store(Connection);

impl Store {
    pub fn open(path: &Path) -> std::result::Result<Self, Box<dyn Error>> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_millis(500))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: u32 =
            transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
        match version {
            0 => transaction.execute_batch(
                "CREATE TABLE projects (
                    id INTEGER PRIMARY KEY,
                    name TEXT NOT NULL
                );
                CREATE TABLE chats (
                    id INTEGER PRIMARY KEY,
                    title TEXT NOT NULL,
                    project_id INTEGER REFERENCES projects(id),
                    pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
                    draft TEXT NOT NULL DEFAULT '',
                    demo INTEGER
                );
                CREATE TABLE ui_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    selected_chat_id INTEGER REFERENCES chats(id)
                );
                INSERT INTO projects (id, name) VALUES (1, 'Proyecto de ejemplo');
                INSERT INTO chats (id, title, project_id, pinned, demo) VALUES
                    (1, 'Revisar arquitectura', 1, 1, 1),
                    (2, 'Diseño de navegación', 1, 0, 2),
                    (3, 'Consulta puntual', NULL, 0, 3);
                INSERT INTO ui_state (id, selected_chat_id) VALUES (1, 1);
                PRAGMA user_version = 1;",
            )?,
            1..=3 => {}
            _ => {
                return Err(io::Error::other(format!(
                    "Versión de la base de datos no compatible: {version}."
                ))
                .into());
            }
        }
        if version < 2 {
            transaction.execute_batch(
                "ALTER TABLE ui_state ADD COLUMN export_path TEXT;
                 PRAGMA user_version = 2;",
            )?;
        }
        if version < 3 {
            transaction.execute_batch(
                "ALTER TABLE ui_state ADD COLUMN welcome_seen INTEGER NOT NULL DEFAULT 0;
                 PRAGMA user_version = 3;",
            )?;
        }
        transaction.commit()?;
        Ok(Self(connection))
    }

    pub fn projects(&self) -> Result<Vec<Project>> {
        self.0
            .prepare("SELECT id, name FROM projects ORDER BY id")?
            .query_map([], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })?
            .collect()
    }

    pub fn chats(&self) -> Result<Vec<Chat>> {
        self.0
            .prepare("SELECT id, title, project_id, pinned, draft, demo FROM chats ORDER BY id")?
            .query_map([], |row| {
                Ok(Chat {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    project: row.get(2)?,
                    pinned: row.get(3)?,
                    draft: row.get(4)?,
                    demo: row.get(5)?,
                })
            })?
            .collect()
    }

    pub fn selected_chat(&self) -> Result<Option<Id>> {
        self.0.query_row(
            "SELECT selected_chat_id FROM ui_state WHERE id = 1",
            [],
            |row| row.get(0),
        )
    }

    pub fn export_path(&self) -> Result<Option<String>> {
        self.0
            .query_row("SELECT export_path FROM ui_state WHERE id = 1", [], |row| {
                row.get(0)
            })
    }

    pub fn save_export_path(&self, path: &str) -> Result<()> {
        self.0
            .execute("UPDATE ui_state SET export_path = ?1 WHERE id = 1", [path])?;
        Ok(())
    }

    pub fn welcome_seen(&self) -> Result<bool> {
        self.0.query_row(
            "SELECT welcome_seen FROM ui_state WHERE id = 1",
            [],
            |row| row.get(0),
        )
    }

    pub fn mark_welcome_seen(&self) -> Result<()> {
        self.0
            .execute("UPDATE ui_state SET welcome_seen = 1 WHERE id = 1", [])?;
        Ok(())
    }

    pub fn select_chat(&self, id: Id) -> Result<()> {
        self.0.execute(
            "UPDATE ui_state SET selected_chat_id = ?1 WHERE id = 1",
            [id],
        )?;
        Ok(())
    }

    pub fn create_project(&self, name: &str) -> Result<Id> {
        self.0
            .execute("INSERT INTO projects (name) VALUES (?1)", [name])?;
        Ok(self.0.last_insert_rowid())
    }

    pub fn rename_project(&self, id: Id, name: &str) -> Result<()> {
        self.0.execute(
            "UPDATE projects SET name = ?1 WHERE id = ?2",
            params![name, id],
        )?;
        Ok(())
    }

    pub fn create_chat(&mut self, title: &str) -> Result<Id> {
        let transaction = self.0.transaction()?;
        transaction.execute("INSERT INTO chats (title) VALUES (?1)", [title])?;
        let id = transaction.last_insert_rowid();
        transaction.execute(
            "UPDATE ui_state SET selected_chat_id = ?1 WHERE id = 1",
            [id],
        )?;
        transaction.commit()?;
        Ok(id)
    }

    pub fn assign_chat(&self, id: Id, project: Option<Id>) -> Result<()> {
        self.0.execute(
            "UPDATE chats SET project_id = ?1 WHERE id = ?2",
            params![project, id],
        )?;
        Ok(())
    }

    pub fn toggle_pin(&mut self, id: Id) -> Result<bool> {
        let transaction = self.0.transaction()?;
        transaction.execute("UPDATE chats SET pinned = NOT pinned WHERE id = ?1", [id])?;
        let pinned =
            transaction.query_row("SELECT pinned FROM chats WHERE id = ?1", [id], |row| {
                row.get(0)
            })?;
        transaction.commit()?;
        Ok(pinned)
    }

    pub fn save_draft(&self, id: Id, draft: &str) -> Result<()> {
        self.0.execute(
            "UPDATE chats SET draft = ?1 WHERE id = ?2",
            params![draft, id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_an_export_path_after_migrating_an_existing_database() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("demo.sqlite3");
        let mut original = Store::open(&path).unwrap();
        let chat = original.create_chat("Chat anterior").unwrap();
        original.save_draft(chat, "Borrador anterior").unwrap();
        original
            .0
            .execute_batch(
                "ALTER TABLE ui_state DROP COLUMN welcome_seen;
                 ALTER TABLE ui_state DROP COLUMN export_path;
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        drop(original);

        let migrated = Store::open(&path).unwrap();
        assert_eq!(migrated.selected_chat().unwrap(), Some(chat));
        assert_eq!(
            migrated.chats().unwrap().last().unwrap().draft,
            "Borrador anterior"
        );
        assert_eq!(migrated.export_path().unwrap(), None);
        assert!(!migrated.welcome_seen().unwrap());
        migrated.mark_welcome_seen().unwrap();
        migrated
            .save_export_path("/datos/Exportación de ChatGPT.zip")
            .unwrap();
        drop(migrated);
        let reopened = Store::open(&path).unwrap();
        assert!(reopened.welcome_seen().unwrap());
        assert_eq!(
            reopened.export_path().unwrap().as_deref(),
            Some("/datos/Exportación de ChatGPT.zip"),
        );
    }

    #[test]
    fn shows_the_welcome_after_upgrading_without_losing_the_export_path() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("demo.sqlite3");
        let original = Store::open(&path).unwrap();
        original.save_export_path("/datos/export.zip").unwrap();
        original
            .0
            .execute_batch(
                "ALTER TABLE ui_state DROP COLUMN welcome_seen;
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        drop(original);

        let reopened = Store::open(&path).unwrap();
        assert!(!reopened.welcome_seen().unwrap());
        assert_eq!(
            reopened.export_path().unwrap().as_deref(),
            Some("/datos/export.zip")
        );
    }

    #[test]
    fn independent_connections_only_change_the_target_fields() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("demo.sqlite3");
        let mut first = Store::open(&path).unwrap();
        let mut second = Store::open(&path).unwrap();
        let project = first.create_project("Trabajo").unwrap();
        let chat = second.create_chat("Revisar pruebas").unwrap();
        first.assign_chat(chat, Some(project)).unwrap();
        second.save_draft(chat, "Pendiente").unwrap();
        assert!(first.toggle_pin(chat).unwrap());
        assert!(!second.toggle_pin(chat).unwrap());
        first.rename_project(project, "Pruebas").unwrap();

        let reopened = Store::open(&path).unwrap();
        assert_eq!(reopened.selected_chat().unwrap(), Some(chat));
        let chats = reopened.chats().unwrap();
        let chat = chats.last().unwrap();
        assert_eq!(chat.project, Some(project));
        assert_eq!(chat.draft, "Pendiente");
        assert!(!chat.pinned);
        assert_eq!(reopened.projects().unwrap().last().unwrap().name, "Pruebas");
    }
}
