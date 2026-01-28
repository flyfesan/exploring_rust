use std::{process::ExitCode, time::Instant};
mod cli;

use cli::Cli;

use crate::cli::Cmd;

fn main() -> ExitCode {
    let _now = Instant::now();
    let arg = match Cli::parse() {
        Ok(arg) => arg,
        Err(code) => return code,
    };
    println!(
        "{:?}",
        match arg.cmd {
            Cmd::Start(desc) => desc,
            Cmd::Stop(id) => id.to_string(),
        }
    );

    ExitCode::SUCCESS
}
