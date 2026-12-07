use std::{io, path::PathBuf};

use clap::Parser;
use directories::ProjectDirs;

#[derive(Parser)]
#[command(version, about)]
pub struct Config {
    /// Guarda los datos de demostración en este directorio.
    #[arg(long, value_name = "DIRECTORIO")]
    data_dir: Option<PathBuf>,
}

impl Config {
    pub fn database_path(self) -> io::Result<PathBuf> {
        let directory = match self.data_dir {
            Some(directory) => directory,
            None => ProjectDirs::from("io", "NandoLT", "ChatGPT-Cli")
                .map(|dirs| dirs.data_local_dir().to_owned())
                .ok_or_else(|| {
                    io::Error::other("No se encuentra el directorio de datos; usa --data-dir.")
                })?,
        };
        Ok(directory.join("demo.sqlite3"))
    }
}
