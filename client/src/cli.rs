// Intentionally not using a popular library
// To internalize the basic concepts of rust

use std::{error::Error, fmt, str::FromStr};

use common::request::{Request, RequestArg, RequestCmd};
use serde::Serialize;
use uuid::Uuid;

pub enum ClientCmd {
    New { name: String, desc: String },
    Start(Uuid),
    Stop(Uuid),
}

impl fmt::Display for ClientCmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientCmd::New { name, desc } => {
                write!(f, "New {{ name: {name}, desc: {desc} }}")
            }
            ClientCmd::Stop(id) => write!(f, "Stop {{ id: {id} }}"),
            ClientCmd::Start(id) => write!(f, "Start {{ id: {id} }}"),
        }
    }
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

pub fn create_request(client_cmd: ClientCmd) -> impl Serialize {
    match client_cmd {
        ClientCmd::Start(id) => Request {
            cmd: RequestCmd::Start,
            arg: RequestArg::Id(id),
        },
        ClientCmd::Stop(id) => Request {
            cmd: RequestCmd::Stop,
            arg: RequestArg::Id(id),
        },
        ClientCmd::New { name, desc } => Request {
            cmd: RequestCmd::New,
            arg: RequestArg::TimerInfo { name, desc },
        },
    }
}

pub struct Cli {}

impl Cli {
    pub fn parse() -> Result<ClientCmd, Box<dyn Error>> {
        let (name_or_id, desc) = (
            std::env::args().nth(2).unwrap_or_default(),
            std::env::args().nth(3).unwrap_or_default(),
        );

        let user_command = match std::env::args().nth(1) {
            Some(command) if command == "new" => ClientCmd::New {
                name: name_or_id,
                desc,
            },
            Some(command) if command == "stop" => ClientCmd::Stop(Uuid::from_str(&name_or_id)?),
            Some(command) if command == "start" => ClientCmd::Start(Uuid::from_str(&name_or_id)?),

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
