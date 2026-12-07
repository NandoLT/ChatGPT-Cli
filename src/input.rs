use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::{
    app::{App, Dialog, Focus, Form},
    editor::Editor,
    ui::HELP,
};

pub fn handle(app: &mut App, event: Event) -> bool {
    let key = match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => key,
        Event::Paste(text) => {
            if let Some(Dialog::Form(_, editor)) = &mut app.dialog {
                editor.insert(&text, false);
            } else if app.dialog.is_none() && app.focus == Focus::Draft {
                let result = app.edit_draft(|editor| editor.insert(&text, true));
                report(app, result);
            }
            return false;
        }
        _ => return false,
    };
    if key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char('q' | 'c')) {
        return true;
    }

    app.status = None;
    if let Some(dialog) = app.dialog.take() {
        app.dialog = handle_dialog(app, dialog, key);
        return false;
    }
    if key.modifiers == KeyModifiers::CONTROL {
        match key.code {
            KeyCode::Char('n') => {
                app.dialog = Some(Dialog::Form(Form::Chat, Editor::default()));
            }
            KeyCode::Char('p') => {
                app.dialog = Some(Dialog::Form(Form::Project, Editor::default()));
            }
            KeyCode::Char('r') => app.open_rename(),
            KeyCode::Char('k') => {
                app.dialog = Some(Dialog::Form(Form::Search, Editor::new(app.search.clone())));
            }
            KeyCode::Char('g') => app.open_assign(),
            KeyCode::Char('f') => {
                let result = app.toggle_pin();
                report(app, result);
            }
            _ => {}
        }
    } else if !key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        || text_key(key)
    {
        match key.code {
            KeyCode::F(1) => app.dialog = Some(Dialog::Help { first: 0 }),
            KeyCode::Tab | KeyCode::BackTab => {
                app.focus = match app.focus {
                    Focus::Sidebar => Focus::Draft,
                    Focus::Draft => Focus::Sidebar,
                };
            }
            KeyCode::Esc if app.focus == Focus::Draft => app.focus = Focus::Sidebar,
            KeyCode::Esc => app.clear_search(),
            code if app.focus == Focus::Draft => {
                let result = app.edit_draft(|editor| editor.key(code, true));
                report(app, result);
            }
            KeyCode::Up => app.move_sidebar(-1),
            KeyCode::Down => app.move_sidebar(1),
            KeyCode::Enter => {
                let result = app.open_sidebar_chat();
                report(app, result);
            }
            _ => {}
        }
    }
    false
}

fn handle_dialog(app: &mut App, mut dialog: Dialog, key: KeyEvent) -> Option<Dialog> {
    if key.code == KeyCode::Esc {
        return None;
    }
    if key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        && !text_key(key)
    {
        return Some(dialog);
    }
    match &mut dialog {
        Dialog::Help { first } => match key.code {
            KeyCode::Enter | KeyCode::F(1) => return None,
            KeyCode::Up => *first = first.saturating_sub(1),
            KeyCode::Down => *first = (*first + 1).min(HELP.lines().count() - 1),
            _ => {}
        },
        Dialog::Form(form, editor) if key.code == KeyCode::Enter => {
            let text = editor.text().trim();
            if text.is_empty() && !matches!(form, Form::Search) {
                app.status = Some("Escribe un nombre antes de continuar.".into());
            } else {
                let result = app.submit(*form, text);
                if report(app, result) {
                    return None;
                }
            }
        }
        Dialog::Form(_, editor) => editor.key(key.code, false),
        Dialog::Assign { chat, cursor } => match key.code {
            KeyCode::Up => *cursor = cursor.saturating_sub(1),
            KeyCode::Down => *cursor = (*cursor + 1).min(app.projects.len()),
            KeyCode::Enter => {
                let result = app.assign(*chat, *cursor);
                if report(app, result) {
                    return None;
                }
            }
            _ => {}
        },
    }
    Some(dialog)
}

fn text_key(key: KeyEvent) -> bool {
    // AltGr puede llegar como Ctrl+Alt en Windows.
    matches!(key.code, KeyCode::Char(_))
        && key
            .modifiers
            .contains(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

fn report(app: &mut App, result: rusqlite::Result<()>) -> bool {
    match result {
        Ok(()) => {
            app.status = None;
            true
        }
        Err(error) => {
            app.status = Some(format!("No se ha guardado: {error}"));
            false
        }
    }
}
