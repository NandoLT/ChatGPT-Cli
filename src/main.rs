mod app;
mod config;
mod demo;
mod editor;
mod export;
mod input;
mod storage;
mod ui;

use std::{
    error::Error,
    io::{self, IsTerminal, Stdout, stdout},
    path::{PathBuf, absolute},
    process::ExitCode,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Duration,
};

use clap::Parser;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, DisableBracketedPaste, EnableBracketedPaste},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::ListState};

use crate::{app::App, config::Config, export::ExportChat, input::Action, storage::Store};

type ExportResult = Result<Vec<ExportChat>, String>;

struct SyncJob {
    result: Receiver<ExportResult>,
    path: PathBuf,
    remember_path: bool,
    open_history: bool,
}

impl SyncJob {
    fn start(path: PathBuf, remember_path: bool, open_history: bool) -> io::Result<Self> {
        let path = absolute(path)?;
        let source = path.clone();
        let (sender, result) = mpsc::channel();
        thread::Builder::new()
            .name("chatgpt-export".into())
            .spawn(move || {
                let result = export::read(&source).map_err(|error| {
                    if error
                        .downcast_ref::<io::Error>()
                        .is_some_and(|error| error.kind() == io::ErrorKind::NotFound)
                    {
                        format!(
                            "No encuentro la exportación. Ctrl+O para elegir otro archivo: {}",
                            source.display()
                        )
                    } else {
                        format!(
                            "No se pudo leer la exportación ({}): {error}",
                            source.display()
                        )
                    }
                });
                let _ = sender.send(result);
            })?;
        Ok(Self {
            result,
            path,
            remember_path,
            open_history,
        })
    }
}

struct TerminalSession;

impl TerminalSession {
    fn enter() -> io::Result<(Self, Terminal<CrosstermBackend<Stdout>>)> {
        terminal::enable_raw_mode()?;
        let session = Self;
        execute!(stdout(), EnterAlternateScreen, EnableBracketedPaste, Hide)?;
        let terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        Ok((session, terminal))
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let mut output = stdout();
        let _ = execute!(output, DisableBracketedPaste);
        let _ = execute!(output, LeaveAlternateScreen);
        let _ = execute!(output, Show);
        let _ = terminal::disable_raw_mode();
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("Abre ChatGPT-Cli en una terminal interactiva.").into());
    }
    let directory = config.data_directory()?;
    let path = directory.join("demo.sqlite3");
    let fallback = directory.join("chatgpt-export.zip");
    let mut app = (|| App::load(Store::open(&path)?))().map_err(|error| {
        io::Error::other(format!("No se pudo abrir {}: {error}", path.display()))
    })?;
    let mut export_path = app.export_path()?.map(PathBuf::from);
    let (_session, mut terminal) = TerminalSession::enter()?;
    // Escucha los cambios de tamaño antes de dibujar el primer fotograma.
    event::poll(Duration::ZERO)?;
    let mut list_state = ListState::default();
    let remember_path = config.chatgpt_export.is_some();
    let startup_path = config
        .chatgpt_export
        .or_else(|| export_source(&export_path, &fallback));
    let mut sync = startup_path.and_then(|path| request_sync(&mut app, path, remember_path, true));
    loop {
        terminal.draw(|frame| ui::draw(frame, &mut app, &mut list_state, sync.is_some()))?;
        if let Some(job) = &sync {
            // Mientras se importa, espera al teclado en intervalos cortos para actualizar el estado.
            let has_event = event::poll(Duration::from_millis(100))?;
            let result = match job.result.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => {
                    Some(Err("La lectura de la exportación se interrumpió.".into()))
                }
                Err(TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                match result {
                    Ok(chats) => {
                        let label = if chats.len() == 1 { "chat" } else { "chats" };
                        let mut status = format!("Historial actualizado: {} {label}.", chats.len());
                        if job.remember_path {
                            export_path = Some(job.path.clone());
                            if let Err(error) = app.save_export_path(&job.path) {
                                status.push_str(&format!(" No se pudo guardar la ruta: {error}"));
                            }
                        }
                        app.status = Some(status);
                        app.replace_export(chats);
                        if job.open_history {
                            app.show_latest_export();
                        }
                    }
                    Err(error) => app.status = Some(error),
                }
                sync = None;
                continue;
            }
            if !has_event {
                continue;
            }
        }
        match input::handle(&mut app, event::read()?) {
            Action::Continue => {}
            Action::Quit => return Ok(()),
            Action::SyncExport if sync.is_none() => {
                if let Some(path) = export_source(&export_path, &fallback) {
                    sync = request_sync(&mut app, path, false, false);
                } else if app.dialog.is_none() {
                    input::choose_export(&mut app);
                }
            }
            Action::SetExport(path) if sync.is_none() => {
                sync = request_sync(&mut app, path, true, true);
            }
            Action::SetExport(_) => {
                app.status =
                    Some("Espera a que termine la sincronización y vuelve a pulsar Ctrl+O.".into());
            }
            Action::SyncExport => {}
        }
    }
}

fn export_source(saved: &Option<PathBuf>, fallback: &std::path::Path) -> Option<PathBuf> {
    saved
        .clone()
        .or_else(|| (!matches!(fallback.try_exists(), Ok(false))).then(|| fallback.to_path_buf()))
}

fn request_sync(
    app: &mut App,
    path: PathBuf,
    remember_path: bool,
    open_history: bool,
) -> Option<SyncJob> {
    match SyncJob::start(path, remember_path, open_history) {
        Ok(job) => Some(job),
        Err(error) => {
            app.status = Some(format!("No se pudo iniciar la sincronización: {error}"));
            None
        }
    }
}

fn main() -> ExitCode {
    match run(Config::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ChatGPT-Cli: {error}");
            ExitCode::FAILURE
        }
    }
}
