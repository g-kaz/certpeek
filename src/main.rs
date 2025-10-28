mod cli;
mod core;

use core::command::{view, file};

use anyhow::Result;

fn main() -> Result<()>{
    env_logger::init();

    let args = cli::parse();

    match args.command {
        cli::Command::View { domain, port } => {
            view(&domain, &port, args.json);
        },
        cli::Command::File { filename } => {
            file(&filename, args.json);
        }
    }

    Ok(())
}
