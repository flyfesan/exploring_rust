// Intentionally not using a popular library
// To internalize the basic concepts of rust

use std::process::ExitCode;

#[derive(Debug)]
pub enum Cmd {
    Start(String),
    Stop(i32),
}

pub struct Cli {
    pub cmd: Cmd,
}

fn get_help_text() -> String {
    "
help: session_timer [cmd] [sub_cmd]
    [cmd]:
        - start: starts the timer
        - stop: stops the timer
    [sub_cmd]:
        - description: description of the timer when starting
        - id: the id of the timer when stopping the timer
"
    .to_owned()
}

impl Cli {
    pub fn parse() -> Result<Self, ExitCode> {
        let parse_user_command_args = || match std::env::args().nth(2) {
            Some(arg) => arg,
            None => String::from(""),
        };

        let user_command = match std::env::args().nth(1) {
            Some(command) if command == "start" => Cmd::Start(parse_user_command_args()),
            Some(command) if command == "stop" => {
                Cmd::Stop(match parse_user_command_args().parse::<i32>() {
                    Ok(res) => res,
                    Err(_) => {
                        println!("Expecting and id when stopping...\n{}", get_help_text());
                        return Err(ExitCode::FAILURE);
                    }
                })
            }

            Some(_) => {
                println!("No command was provided..\n{}", get_help_text());
                return Err(ExitCode::FAILURE);
            }
            None => {
                println!("No command was provided..\n{}", get_help_text());
                return Err(ExitCode::FAILURE);
            }
        };

        Ok(Self { cmd: user_command })
    }
}
