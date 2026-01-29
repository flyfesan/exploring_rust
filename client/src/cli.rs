// Intentionally not using a popular library
// To internalize the basic concepts of rust

use std::error::Error;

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
    pub fn parse() -> Result<Self, Box<dyn Error>> {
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
                        return Err(format!(
                            "Expecting and id when stopping...\n{}",
                            get_help_text()
                        )
                        .into());
                    }
                })
            }

            Some(_) => {
                return Err(format!("No command was provided..\n{}", get_help_text()).into());
            }
            None => {
                return Err(format!("No command was provided..\n{}", get_help_text()).into());
            }
        };

        Ok(Self { cmd: user_command })
    }
}
