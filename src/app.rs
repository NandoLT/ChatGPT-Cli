use std::{collections::HashMap, error::Error, io, path::Path};

use crate::{
    demo,
    editor::Editor,
    export::ExportChat,
    storage::{Chat, Id, Project, Store},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Draft,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Heading(Section),
    Project(Id),
    Chat(Id, ChatPlace),
    Export(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Pinned,
    Projects,
    Chats,
    Export,
}

#[derive(Clone, Copy)]
pub enum Message<'a> {
    User(&'a str),
    Assistant(&'a str),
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
    ExportPath(Editor),
    Assign { chat: Id, cursor: usize },
    Help { first: usize },
    Welcome { scroll: u16 },
}

pub struct App {
    store: Store,
    pub projects: Vec<Project>,
    chats: Vec<Chat>,
    selected: Option<Id>,
    exported: Vec<ExportChat>,
    active_export: Option<usize>,
    pub history_scroll: u16,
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
        let dialog = (!store.welcome_seen()?).then_some(Dialog::Welcome { scroll: 0 });
        let mut app = Self {
            store,
            projects,
            chats,
            selected,
            exported: Vec::new(),
            active_export: None,
            history_scroll: 0,
            sidebar: None,
            focus: Focus::Sidebar,
            draft: Editor::default(),
            search: String::new(),
            dialog,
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

    pub fn transcript(&self) -> &[Message<'_>] {
        demo::transcript(self.selected_chat().and_then(|chat| chat.demo))
    }

    pub fn export_chat(&self, index: usize) -> &ExportChat {
        &self.exported[index]
    }

    pub fn active_export(&self) -> Option<usize> {
        self.active_export
    }

    pub fn export_path(&self) -> rusqlite::Result<Option<String>> {
        self.store.export_path()
    }

    pub fn dismiss_welcome(&self) -> rusqlite::Result<()> {
        self.store.mark_welcome_seen()
    }

    pub fn save_export_path(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let path = path.to_str().ok_or_else(|| {
            io::Error::other("la ruta contiene caracteres que no se pueden guardar")
        })?;
        Ok(self.store.save_export_path(path)?)
    }

    pub fn show_latest_export(&mut self) {
        if self.active_export.is_none() && !self.exported.is_empty() {
            self.search.clear();
            self.active_export = Some(0);
            self.sidebar = Some(Row::Export(0));
            self.history_scroll = 0;
        }
    }

    pub fn replace_export(&mut self, chats: Vec<ExportChat>) {
        let move_index = |index: usize| {
            chats
                .iter()
                .position(|chat| chat.id == self.exported[index].id)
        };
        let active = self.active_export.and_then(move_index);
        if let Some(Row::Export(index)) = self.sidebar {
            let query = self.search.to_lowercase();
            self.sidebar = move_index(index)
                .filter(|&index| {
                    query.is_empty() || chats[index].title.to_lowercase().contains(&query)
                })
                .map(Row::Export);
        }
        self.exported = chats;
        if self.active_export.is_some() && active.is_none() {
            self.history_scroll = 0;
        }
        self.active_export = active;
        if self.sidebar.is_none() {
            self.reset_sidebar();
        }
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
        let mut rows = vec![Row::Heading(Section::Pinned)];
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
        rows.push(Row::Heading(Section::Projects));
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
        rows.push(Row::Heading(Section::Chats));
        rows.extend(
            unassigned
                .into_iter()
                .map(|id| Row::Chat(id, ChatPlace::Unassigned)),
        );
        if !self.exported.is_empty() {
            rows.push(Row::Heading(Section::Export));
            rows.extend(
                self.exported
                    .iter()
                    .enumerate()
                    .filter_map(|(index, chat)| {
                        (query.is_empty() || chat.title.to_lowercase().contains(&query))
                            .then_some(Row::Export(index))
                    }),
            );
        }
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
        self.sidebar = rows
            .iter()
            .copied()
            .find(|row| match row {
                Row::Export(index) => self.active_export == Some(*index),
                Row::Chat(id, place) => {
                    self.active_export.is_none()
                        && Some(*id) == self.selected
                        && *place != ChatPlace::Pinned
                }
                _ => false,
            })
            .or_else(|| rows.into_iter().find(|row| row.selectable()));
    }

    pub fn open_sidebar_chat(&mut self) -> rusqlite::Result<()> {
        if let Some(Row::Chat(id, _)) = self.sidebar {
            self.store.select_chat(id)?;
            self.active_export = None;
            if self.selected != Some(id) {
                self.selected = Some(id);
                self.draft = Editor::new(self.chat(id).draft.clone());
            }
        }
        if let Some(Row::Export(index)) = self.sidebar {
            if self.active_export != Some(index) {
                self.history_scroll = 0;
            }
            self.active_export = Some(index);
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
        if self.active_export.is_some() {
            self.status = Some("El historial de ChatGPT es de solo lectura.".into());
            return;
        }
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
                self.active_export = None;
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
