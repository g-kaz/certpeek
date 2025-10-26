mod cli;
mod core;

use core::command::check;

use anyhow::Result;

fn main() -> Result<()>{
    let args = cli::parse();

    match args.command {
        cli::Command::Check { domain, port } => {
            check(&domain, &port, args.json);
        }
    }

    Ok(())
}
