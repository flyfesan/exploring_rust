// Intentionally not using a popular library
// To internalize the basic concepts of rust

use std::error::Error;

pub enum ClientCmd {
    New(String),
    Start(i32),
    Stop(i32),
}

fn get_help_text() -> String {
    "
help: session_timer [cmd] [sub_cmd]
    [cmd]:
        - start: starts the timer
            [sub_cmd]:
                - description: description of the timer when starting
        - stop: stops the timer
            [sub_cmd]:
                - id: the id of the timer to start it.
        - stop: stops the timer
            [sub_cmd]:
                - id: the id of the timer stop it.
"
    .to_owned()
}

pub struct Cli {}

impl Cli {
    pub fn parse() -> Result<ClientCmd, Box<dyn Error>> {
        let parse_user_command_args = || match std::env::args().nth(2) {
            Some(arg) => arg,
            None => String::from(""),
        };

        let user_command = match std::env::args().nth(1) {
            Some(command) if command == "new" => ClientCmd::New(parse_user_command_args()),
            Some(command) if command == "stop" => {
                ClientCmd::Stop(match parse_user_command_args().parse::<i32>() {
                    Ok(res) => res,
                    Err(_) => {
                        return Err(format!(
                            "Expecting and id when stopping a timer...\n{}",
                            get_help_text()
                        )
                        .into());
                    }
                })
            }
            Some(command) if command == "start" => {
                ClientCmd::Start(match parse_user_command_args().parse::<i32>() {
                    Ok(res) => res,
                    Err(_) => {
                        return Err(format!(
                            "Expecting and id when starting a timer...\n{}",
                            get_help_text()
                        )
                        .into());
                    }
                })
            }

            Some(_) => {
                return Err(format!("Unknown command was provided..\n{}", get_help_text()).into());
            }
            None => {
                return Err(format!("No command was provided..\n{}", get_help_text()).into());
            }
        };

        Ok(user_command)
    }
}
