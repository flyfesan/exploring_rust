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
    pub cmd: RequestCmd,
    #[serde(flatten)]
    pub arg: RequestArg,
}
