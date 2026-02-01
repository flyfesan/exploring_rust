use crate::cli::ClientCmd;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum RequestCmd {
    #[serde(rename = "new")]
    New,
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "stop")]
    Stop,
}

#[derive(Serialize, Deserialize)]
pub enum RequestArg {
    #[serde(rename = "id")]
    Id(i32),
    #[serde(rename = "desc")]
    Desc(String),
}

#[derive(Serialize, Deserialize)]
pub struct Request {
    cmd: RequestCmd,
    #[serde(flatten)]
    arg: RequestArg,
}

impl Request {
    pub fn new(client_cmd: ClientCmd) -> Self {
        let request = match client_cmd {
            ClientCmd::Start(id) => Request {
                cmd: RequestCmd::Start,
                arg: RequestArg::Id(id),
            },
            ClientCmd::Stop(id) => Request {
                cmd: RequestCmd::Stop,
                arg: RequestArg::Id(id),
            },
            ClientCmd::New(desc) => Request {
                cmd: RequestCmd::New,
                arg: RequestArg::Desc(desc),
            },
        };

        request
    }
}
