use env_logger;

mod cli;
mod core;

use core::command::view;

use anyhow::Result;

fn main() -> Result<()>{
    env_logger::init();

    let args = cli::parse();

    match args.command {
        cli::Command::Check { domain, port } => {
            view(&domain, &port, args.json);
        }
    }

    Ok(())
}
