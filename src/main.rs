mod app;
mod config;
mod demo;
mod editor;
mod input;
mod storage;
mod ui;

use std::{
    error::Error,
    io::{self, IsTerminal, Stdout, stdout},
    process::ExitCode,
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

use crate::{app::App, config::Config, storage::Store};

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
    let path = config.database_path()?;
    let mut app = (|| App::load(Store::open(&path)?))().map_err(|error| {
        io::Error::other(format!("No se pudo abrir {}: {error}", path.display()))
    })?;
    let (_session, mut terminal) = TerminalSession::enter()?;
    // Escucha los cambios de tamaño antes de dibujar el primer fotograma.
    event::poll(Duration::ZERO)?;
    let mut list_state = ListState::default();
    loop {
        terminal.draw(|frame| ui::draw(frame, &app, &mut list_state))?;
        if input::handle(&mut app, event::read()?) {
            return Ok(());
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
