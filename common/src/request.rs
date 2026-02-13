use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
pub enum RequestCmd {
    #[serde(rename = "new")]
    New,
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "stop")]
    Stop,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum RequestArg {
    #[serde(rename = "id")]
    Id(Uuid),
    #[serde(rename = "timer_info")]
    TimerInfo { name: String, desc: String },
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Request {
    pub cmd: RequestCmd,
    #[serde(flatten)]
    pub arg: RequestArg,
}

impl fmt::Display for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{cmd: {}arg: {}}}", self.cmd, self.arg)
    }
}

impl fmt::Display for RequestCmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RequestCmd::New => write!(f, "new"),
            RequestCmd::Start => write!(f, "start"),
            RequestCmd::Stop => write!(f, "stop"),
        }
    }
}

impl fmt::Display for RequestArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RequestArg::Id(id) => write!(f, "id: {id}"),
            RequestArg::TimerInfo { name, desc } => {
                write!(f, "{{name: {name}, desc: {desc}}}")
            }
        }
    }
}
