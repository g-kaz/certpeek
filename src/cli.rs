use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Утилита проверки валидности сертификатов
#[derive(Parser)]
#[command(name = "certpeek")]
#[command(
    version,
    about = "Проверка SSL/TLS сертификатов", 
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Вывод в формате JSON
    #[arg(long)]
    pub json: bool
}

#[derive(Subcommand)]
pub enum Command {
    /// Команда отображения данных сертификата по доменному имени хоста и порту
    View {
        /// Имя хоста
        #[arg(short, long)]
        domain: String,
        /// Порт хоста
        #[arg(short, long, default_value="443")]
        port: u16,
    },
    /// Команда отображения данных сертификата по файлу
    File {
        /// Путь к файлу сертификата
        #[arg(value_name = "FILENAME")]
        filename: PathBuf,
    }
}

pub fn parse() -> Cli {
    Cli::parse()
}