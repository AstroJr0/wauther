mod backend;
mod cli;
mod components;
mod ui;
mod update;

use clap::Parser;
use cli::Cli;
use std::process::ExitCode;

fn main() -> ExitCode {
    match Cli::parse().run() {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(vault)) => match ui::run(vault) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("wauther: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("wauther: {e}");
            ExitCode::FAILURE
        }
    }
}
