use std::collections::HashMap;

use crate::{
    demo,
    editor::Editor,
    storage::{Chat, Id, Project, Store},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Draft,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Heading(&'static str),
    Project(Id),
    Chat(Id, ChatPlace),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatPlace {
    Pinned,
    Project,
    Unassigned,
}

#[derive(Clone, Copy)]
pub enum Form {
    Chat,
    Project,
    Rename(Id),
    Search,
}

pub enum Dialog {
    Form(Form, Editor),
    Assign { chat: Id, cursor: usize },
    Help { first: usize },
}

pub struct App {
    store: Store,
    pub projects: Vec<Project>,
    chats: Vec<Chat>,
    selected: Option<Id>,
    pub sidebar: Option<Row>,
    pub focus: Focus,
    pub draft: Editor,
    pub search: String,
    pub dialog: Option<Dialog>,
    pub status: Option<String>,
}

impl App {
    pub fn load(store: Store) -> Result<Self, Box<dyn std::error::Error>> {
        // Las tablas solo crecen: leer las referencias antes que sus destinos
        // permite que otra instancia cree proyectos y chats durante el arranque.
        let selected = store.selected_chat()?;
        let chats = store.chats()?;
        let projects = store.projects()?;
        let mut app = Self {
            store,
            projects,
            chats,
            selected,
            sidebar: None,
            focus: Focus::Sidebar,
            draft: Editor::default(),
            search: String::new(),
            dialog: None,
            status: None,
        };
        if let Some(chat) = app.selected_chat() {
            app.draft = Editor::new(chat.draft.clone());
        }
        app.reset_sidebar();
        Ok(app)
    }

    pub fn chat(&self, id: Id) -> &Chat {
        &self.chats[self.chat_index(id)]
    }

    fn chat_index(&self, id: Id) -> usize {
        self.chats
            .binary_search_by_key(&id, |chat| chat.id)
            .expect("existe el chat")
    }

    pub fn selected_chat(&self) -> Option<&Chat> {
        self.selected.map(|id| self.chat(id))
    }

    pub fn transcript(&self) -> &str {
        demo::transcript(self.selected_chat().and_then(|chat| chat.demo))
    }

    pub fn project(&self, id: Id) -> &Project {
        let index = self
            .projects
            .binary_search_by_key(&id, |project| project.id)
            .expect("existe el proyecto");
        &self.projects[index]
    }

    pub fn rows(&self) -> Vec<Row> {
        let query = self.search.to_lowercase();
        let mut rows = vec![Row::Heading("FIJADOS")];
        let mut by_project: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut unassigned = Vec::new();
        for chat in &self.chats {
            if !query.is_empty() && !chat.title.to_lowercase().contains(&query) {
                continue;
            }
            if chat.pinned {
                rows.push(Row::Chat(chat.id, ChatPlace::Pinned));
            }
            match chat.project {
                Some(id) => by_project.entry(id).or_default().push(chat.id),
                None => unassigned.push(chat.id),
            }
        }
        rows.push(Row::Heading("PROYECTOS"));
        for project in &self.projects {
            let chats = by_project.remove(&project.id);
            if query.is_empty() || chats.is_some() {
                rows.push(Row::Project(project.id));
            }
            if let Some(chats) = chats {
                rows.extend(
                    chats
                        .into_iter()
                        .map(|id| Row::Chat(id, ChatPlace::Project)),
                );
            }
        }
        rows.push(Row::Heading("CHATS"));
        rows.extend(
            unassigned
                .into_iter()
                .map(|id| Row::Chat(id, ChatPlace::Unassigned)),
        );
        rows
    }

    pub fn move_sidebar(&mut self, direction: isize) {
        let rows: Vec<_> = self
            .rows()
            .into_iter()
            .filter(|row| row.selectable())
            .collect();
        if rows.is_empty() {
            return;
        }
        let next = self
            .sidebar
            .and_then(|current| rows.iter().position(|row| *row == current))
            .map_or(0, |index| {
                index.saturating_add_signed(direction).min(rows.len() - 1)
            });
        self.sidebar = Some(rows[next]);
    }

    fn reset_sidebar(&mut self) {
        let rows = self.rows();
        self.sidebar = rows.iter().copied().find(|row| {
            matches!(row, Row::Chat(id, place) if Some(*id) == self.selected && *place != ChatPlace::Pinned)
        }).or_else(|| rows.into_iter().find(|row| row.selectable()));
    }

    pub fn open_sidebar_chat(&mut self) -> rusqlite::Result<()> {
        if let Some(Row::Chat(id, _)) = self.sidebar {
            self.store.select_chat(id)?;
            if self.selected != Some(id) {
                self.selected = Some(id);
                self.draft = Editor::new(self.chat(id).draft.clone());
            }
        }
        Ok(())
    }

    pub fn open_rename(&mut self) {
        if let (Focus::Sidebar, Some(Row::Project(id))) = (self.focus, self.sidebar) {
            let editor = Editor::new(self.project(id).name.clone());
            self.dialog = Some(Dialog::Form(Form::Rename(id), editor));
        } else {
            self.status = Some("Selecciona un proyecto en la barra lateral.".into());
        }
    }

    pub fn open_assign(&mut self) {
        if let Some(chat) = self.selected_chat() {
            let cursor = self
                .projects
                .iter()
                .position(|project| Some(project.id) == chat.project)
                .map_or(0, |index| index + 1);
            self.dialog = Some(Dialog::Assign {
                chat: chat.id,
                cursor,
            });
        }
    }

    pub fn submit(&mut self, form: Form, text: &str) -> rusqlite::Result<()> {
        if matches!(form, Form::Search) {
            self.search = text.to_owned();
            self.focus = Focus::Sidebar;
            self.reset_sidebar();
            return Ok(());
        }
        match form {
            Form::Search => unreachable!(),
            Form::Project => {
                let id = self.store.create_project(text)?;
                self.projects.push(Project {
                    id,
                    name: text.into(),
                });
                self.search.clear();
                self.sidebar = Some(Row::Project(id));
            }
            Form::Rename(id) => {
                self.store.rename_project(id, text)?;
                self.projects
                    .iter_mut()
                    .find(|project| project.id == id)
                    .expect("existe el proyecto")
                    .name = text.into();
            }
            Form::Chat => {
                let id = self.store.create_chat(text)?;
                self.chats.push(Chat {
                    id,
                    title: text.into(),
                    project: None,
                    pinned: false,
                    draft: String::new(),
                    demo: None,
                });
                self.selected = Some(id);
                self.draft = Editor::default();
                self.search.clear();
                self.sidebar = Some(Row::Chat(id, ChatPlace::Unassigned));
            }
        }
        self.focus = Focus::Sidebar;
        Ok(())
    }

    pub fn assign(&mut self, id: Id, cursor: usize) -> rusqlite::Result<()> {
        let project = cursor.checked_sub(1).map(|index| self.projects[index].id);
        self.store.assign_chat(id, project)?;
        let index = self.chat_index(id);
        self.chats[index].project = project;
        self.reset_sidebar();
        Ok(())
    }

    pub fn toggle_pin(&mut self) -> rusqlite::Result<()> {
        if let Some(id) = self.selected {
            let index = self.chat_index(id);
            self.chats[index].pinned = self.store.toggle_pin(id)?;
            if !self.chats[index].pinned && self.sidebar == Some(Row::Chat(id, ChatPlace::Pinned)) {
                self.reset_sidebar();
            }
        }
        Ok(())
    }

    pub fn edit_draft(&mut self, edit: impl FnOnce(&mut Editor)) -> rusqlite::Result<()> {
        if let Some(id) = self.selected {
            let mut draft = self.draft.clone();
            edit(&mut draft);
            if draft.text() != self.draft.text() {
                self.store.save_draft(id, draft.text())?;
                let index = self.chat_index(id);
                self.chats[index].draft = draft.text().into();
            }
            self.draft = draft;
        }
        Ok(())
    }

    pub fn clear_search(&mut self) {
        self.search.clear();
        self.reset_sidebar();
    }
}

impl Row {
    fn selectable(self) -> bool {
        !matches!(self, Self::Heading(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_and_project_rows_reopen_the_same_saved_draft() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("demo.sqlite3");
        let chat_id;
        {
            let mut app = App::load(Store::open(&path).unwrap()).unwrap();
            app.submit(Form::Project, "Documentación").unwrap();
            app.submit(Form::Chat, "Diseño CLI").unwrap();
            chat_id = app.selected_chat().unwrap().id;
            app.assign(chat_id, 2).unwrap();
            app.toggle_pin().unwrap();
            app.edit_draft(|editor| editor.insert("¡Hola!\n¿Qué tal?", true))
                .unwrap();
        }

        let mut app = App::load(Store::open(&path).unwrap()).unwrap();
        assert_eq!(app.selected_chat().unwrap().id, chat_id);
        app.submit(Form::Search, "DISEÑO CLI").unwrap();
        let rows = app.rows();
        for place in [ChatPlace::Pinned, ChatPlace::Project] {
            let row = Row::Chat(chat_id, place);
            assert!(rows.contains(&row));
            app.sidebar = Some(row);
            app.open_sidebar_chat().unwrap();
            assert_eq!(app.selected_chat().unwrap().id, chat_id);
            assert_eq!(app.draft.text(), "¡Hola!\n¿Qué tal?");
        }
    }

    #[test]
    fn failed_write_leaves_the_draft_unchanged() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("demo.sqlite3");
        let mut app = App::load(Store::open(&path).unwrap()).unwrap();
        let lock = rusqlite::Connection::open(&path).unwrap();
        lock.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert!(
            app.edit_draft(|editor| editor.insert("Sin guardar", true))
                .is_err()
        );
        assert_eq!(app.draft.text(), "");
        lock.execute_batch("ROLLBACK").unwrap();
        app.edit_draft(|editor| editor.insert("Guardado", true))
            .unwrap();
        let reopened = App::load(Store::open(&path).unwrap()).unwrap();
        assert_eq!(reopened.draft.text(), "Guardado");
    }
}
