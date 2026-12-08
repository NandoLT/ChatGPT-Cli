use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{
    app::{App, ChatPlace, Dialog, Focus, Form, Message, Row, Section},
    editor::Editor,
    storage::Project,
};

const ACCENT: Color = Color::Cyan;
const WELCOME: &str = "Consulta y busca tus conversaciones desde tu terminal, sin cambiar de ventana ni dejar el teclado.\n\n\
                       Prueba Fijados, Proyectos y Chats con los datos de ejemplo. Para consultar tu historial de ChatGPT, pulsa Ctrl+O y abre el ZIP o JSON exportado.\n\n\
                       El archivo se lee en tu equipo y en modo de solo lectura. Ctrl+S vuelve a leerlo; el CLI no descarga chats ni se conecta a tu cuenta.";
pub const HELP: &str = "↑/↓  Moverse por la lista\n\
                    Enter  Abrir chat o confirmar\n\
                    Tab  Cambiar entre chats y borrador\n\
                    Ctrl+N  Crear chat\n\
                    Ctrl+P  Crear proyecto\n\
                    Ctrl+R  Renombrar el proyecto señalado\n\
                    Ctrl+F  Fijar o desfijar el chat abierto\n\
                    Ctrl+G  Asignar el chat abierto a un proyecto\n\
                    Ctrl+K  Buscar por título\n\
                    Ctrl+S  Actualizar el historial exportado de ChatGPT\n\
                    Ctrl+O  Elegir la exportación de ChatGPT (ZIP o JSON)\n\
                    Re Pág / Av Pág  Desplazar el historial exportado\n\
                    Esc  Cerrar diálogo, volver a la lista o borrar filtro\n\
                    Borrador: Enter añade una línea; ←/→, Inicio y Fin mueven el cursor\n\
                    Ctrl+Q / Ctrl+C  Salir";

pub fn draw(frame: &mut Frame, app: &mut App, list_state: &mut ListState, syncing: bool) {
    let area = frame.area();
    let has_status = syncing || app.status.is_some();
    let footer_height = if has_status && area.width < 60 { 3 } else { 2 };
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(footer_height),
    ])
    .areas(area);

    let title = if app.active_export().is_some() {
        " ChatGPT-Cli · Historial de ChatGPT"
    } else {
        " ChatGPT-Cli · Demostración"
    };
    frame.render_widget(
        Paragraph::new(title).style(Style::new().fg(ACCENT).bold()),
        header,
    );
    if area.width >= 68 {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]).areas(body);
        sidebar(frame, app, left, list_state);
        conversation(frame, app, right);
    } else {
        match app.focus {
            Focus::Sidebar => sidebar(frame, app, body, list_state),
            Focus::Draft => conversation(frame, app, body),
        }
    }

    let shortcuts = if area.width >= 80 {
        "Tab · Cambiar foco   Ctrl+N · Chat   Ctrl+P · Proyecto   Ctrl+K · Buscar   Ctrl+S · Actualizar   F1 · Ayuda   Ctrl+Q · Salir"
    } else {
        "Tab · Cambiar foco   Ctrl+S · Actualizar   F1 · Ayuda   Ctrl+Q · Salir"
    };
    let footer_text = if syncing {
        "Sincronizando datos…"
    } else {
        app.status.as_deref().unwrap_or(shortcuts)
    };
    let style = if has_status {
        Style::new().fg(Color::Yellow)
    } else {
        Style::new().add_modifier(Modifier::DIM)
    };
    frame.render_widget(
        Paragraph::new(footer_text)
            .style(style)
            .wrap(Wrap { trim: true }),
        footer,
    );
    if let Some(dialog) = &mut app.dialog {
        overlay(frame, &app.projects, dialog, body);
    }
}

fn sidebar(frame: &mut Frame, app: &App, area: Rect, state: &mut ListState) {
    let title = if app.search.is_empty() {
        " Navegación ".into()
    } else {
        format!(" Buscar: {} ", app.search)
    };
    let rows = app.rows();
    let items = rows.iter().map(|row| match *row {
        Row::Heading(section) => {
            let label = match section {
                Section::Pinned => "📌 FIJADOS",
                Section::Projects => "📁 PROYECTOS",
                Section::Chats => "💬 CHATS",
                Section::Export => "📥 HISTORIAL DE CHATGPT",
            };
            ListItem::new(label).style(Style::new().fg(ACCENT).bold())
        }
        Row::Project(id) => {
            ListItem::new(format!("▸ {}", app.project(id).name)).style(Style::new().bold())
        }
        Row::Chat(id, place) => {
            let chat = app.chat(id);
            let indent = if place == ChatPlace::Project {
                "  "
            } else {
                ""
            };
            let style = if app.active_export().is_none()
                && app
                    .selected_chat()
                    .is_some_and(|selected| selected.id == id)
            {
                Style::new().fg(ACCENT)
            } else {
                Style::new()
            };
            ListItem::new(format!("{indent}{}", chat.title)).style(style)
        }
        Row::Export(index) => {
            let style = if app.active_export() == Some(index) {
                Style::new().fg(ACCENT)
            } else {
                Style::new()
            };
            ListItem::new(app.export_chat(index).title.as_str()).style(style)
        }
    });
    state.select(
        app.sidebar
            .and_then(|selected| rows.iter().position(|row| *row == selected)),
    );
    let focused = app.focus == Focus::Sidebar;
    let block = panel(title, focused);
    let visible_rows = usize::from(block.inner(area).height);
    *state.offset_mut() = state.offset().min(rows.len().saturating_sub(visible_rows));
    if app.sidebar.is_none() && !app.search.is_empty() {
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new("No hay chats con ese título.").wrap(Wrap { trim: true }),
            inner,
        );
    } else {
        frame.render_stateful_widget(
            List::new(items)
                .block(block)
                .highlight_symbol("› ")
                .highlight_style(highlight(focused)),
            area,
            state,
        );
    }
}

fn conversation(frame: &mut Frame, app: &mut App, area: Rect) {
    if let Some(index) = app.active_export() {
        let chat = app.export_chat(index);
        let block = panel(format!(" {} ", chat.title), app.focus == Focus::Draft);
        let body = block.inner(area);
        let mut history = vec![
            Line::from("ChatGPT · Solo lectura · Re Pág / Av Pág"),
            Line::default(),
        ];
        append_messages(
            &mut history,
            chat.transcript(),
            "No hay mensajes de texto visibles.",
        );
        let paragraph = Paragraph::new(history).wrap(Wrap { trim: false });
        if !body.is_empty() {
            let limit = paragraph
                .line_count(body.width)
                .saturating_sub(usize::from(body.height));
            let scroll = usize::from(app.history_scroll).min(limit) as u16;
            frame.render_widget(paragraph.scroll((scroll, 0)), body);
            app.history_scroll = scroll;
        }
        frame.render_widget(block, area);
        return;
    }
    let Some(chat) = app.selected_chat() else {
        frame.render_widget(Paragraph::new("Abre un chat o crea uno con Ctrl+N."), area);
        return;
    };
    let draft_height = if app.focus == Focus::Draft {
        (area.height / 2).max(3).min(area.height)
    } else {
        (area.height / 3).min(5)
    };
    let [history_area, draft_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(draft_height)]).areas(area);

    let project = chat
        .project
        .map_or("Sin proyecto", |id| app.project(id).name.as_str());
    let mut history = vec![Line::from(format!("Proyecto: {project}")), Line::default()];
    append_messages(
        &mut history,
        app.transcript().iter().copied(),
        "Todavía no hay mensajes. Puedes guardar un borrador en este chat de demostración.",
    );
    frame.render_widget(
        Paragraph::new(history)
            .block(panel(format!(" {} ", chat.title), false))
            .wrap(Wrap { trim: false }),
        history_area,
    );
    let active = app.focus == Focus::Draft;
    let block = panel(" Borrador · Enter añade una línea ", active);
    let inner = block.inner(draft_area);
    frame.render_widget(block, draft_area);
    render_editor(frame, &app.draft, inner, active && app.dialog.is_none());
}

fn append_messages<'a>(
    history: &mut Vec<Line<'a>>,
    messages: impl Iterator<Item = Message<'a>>,
    empty: &'static str,
) {
    let mut messages = messages.peekable();
    if messages.peek().is_none() {
        history.push(Line::from(empty));
    }
    for message in messages {
        let (label, text, alignment, color) = match message {
            Message::User(text) => ("🧑 Tú", text, Alignment::Left, ACCENT),
            Message::Assistant(text) => ("Asistente 🤖", text, Alignment::Right, Color::Green),
        };
        history.push(
            Line::from(label)
                .style(Style::new().fg(color).bold())
                .alignment(alignment),
        );
        history.extend(
            text.lines()
                .map(|line| Line::from(line).alignment(alignment)),
        );
        history.push(Line::default());
    }
}

fn overlay(frame: &mut Frame, projects: &[Project], dialog: &mut Dialog, body: Rect) {
    let (title, height) = match dialog {
        Dialog::Form(form, _) => (
            match form {
                Form::Chat => " Nuevo chat ",
                Form::Project => " Nuevo proyecto ",
                Form::Rename(_) => " Renombrar proyecto ",
                Form::Search => " Buscar por título ",
            },
            6,
        ),
        Dialog::ExportPath(_) => (" Ruta de la exportación de ChatGPT (ZIP o JSON) ", 6),
        Dialog::Assign { .. } => (
            " Asignar chat ",
            projects.len().saturating_add(4).min(16) as u16,
        ),
        Dialog::Help { .. } => (" Atajos ", 17),
        Dialog::Welcome { .. } => (" Bienvenida a ChatGPT-Cli ", 18),
    };
    let width = body.width.saturating_sub(2).min(76);
    let height = body.height.min(height);
    let area = Rect::new(
        body.x + (body.width - width) / 2,
        body.y + (body.height - height) / 2,
        width,
        height,
    );
    let block = panel(title, true);
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    if inner.is_empty() {
        return;
    }
    let [content, hint] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
    let hint_text = match dialog {
        Dialog::Form(_, editor) | Dialog::ExportPath(editor) => {
            render_editor(frame, editor, content, true);
            "Enter · Confirmar   Esc · Cancelar"
        }
        Dialog::Assign { cursor, .. } => {
            let items =
                std::iter::once("Sin proyecto").chain(projects.iter().map(|p| p.name.as_str()));
            let mut state = ListState::default().with_selected(Some(*cursor));
            frame.render_stateful_widget(
                List::new(items)
                    .highlight_symbol("› ")
                    .highlight_style(highlight(true)),
                content,
                &mut state,
            );
            "↑/↓ · Elegir   Enter · Guardar   Esc · Cancelar"
        }
        Dialog::Help { first } => {
            let lines: Vec<_> = HELP.lines().skip(*first).map(Line::from).collect();
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), content);
            "↑/↓ · Desplazar   Esc · Cerrar"
        }
        Dialog::Welcome { scroll } => {
            let paragraph = Paragraph::new(WELCOME).wrap(Wrap { trim: true });
            let max_scroll = paragraph
                .line_count(content.width)
                .saturating_sub(usize::from(content.height));
            *scroll = usize::from(*scroll).min(max_scroll) as u16;
            frame.render_widget(paragraph.scroll((*scroll, 0)), content);
            "Enter / Esc · Continuar   ↑/↓ · Leer"
        }
    };
    frame.render_widget(
        Paragraph::new(hint_text).style(Style::new().fg(ACCENT)),
        hint,
    );
}

fn render_editor(frame: &mut Frame, editor: &Editor, area: Rect, show_cursor: bool) {
    if area.is_empty() {
        return;
    }
    let (lines, (column, row)) = editor.layout(usize::from(area.width));
    let height = usize::from(area.height);
    let offset = (row + 1).saturating_sub(height);
    let lines: Vec<_> = lines
        .into_iter()
        .skip(offset)
        .take(height)
        .map(Line::from)
        .collect();
    frame.render_widget(Paragraph::new(lines), area);
    if show_cursor {
        frame.set_cursor_position((area.x + column as u16, area.y + (row - offset) as u16));
    }
}

fn panel<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let style = if focused {
        Style::new().fg(ACCENT)
    } else {
        Style::new()
    };
    Block::bordered().title(title).border_style(style)
}

fn highlight(focused: bool) -> Style {
    if focused {
        Style::new().fg(Color::Black).bg(ACCENT).bold()
    } else {
        Style::new().add_modifier(Modifier::UNDERLINED)
    }
}
