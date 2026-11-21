mod backend;
mod cli;
mod ui;

use std::process::ExitCode;
use clap::Parser;
use cli::Cli;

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
