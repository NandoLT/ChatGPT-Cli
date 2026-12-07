use std::{io, path::PathBuf};

use clap::Parser;
use directories::ProjectDirs;

#[derive(Parser)]
#[command(version, about)]
pub struct Config {
    /// Guarda los datos de demostración en este directorio.
    #[arg(long, value_name = "DIRECTORIO")]
    data_dir: Option<PathBuf>,

    /// Lee una exportación de ChatGPT desde un ZIP o un JSON local.
    #[arg(long, value_name = "ARCHIVO")]
    pub chatgpt_export: Option<PathBuf>,
}

impl Config {
    pub fn data_directory(&self) -> io::Result<PathBuf> {
        match &self.data_dir {
            Some(directory) => Ok(directory.clone()),
            None => ProjectDirs::from("io", "NandoLT", "ChatGPT-Cli")
                .map(|dirs| dirs.data_local_dir().to_owned())
                .ok_or_else(|| {
                    io::Error::other("No se encuentra el directorio de datos; usa --data-dir.")
                }),
        }
    }
}
