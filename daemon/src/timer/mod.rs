use std::time::Duration;

use chrono::{DateTime, Local};
use common::request::RequestArg;
use std::error::Error;
use uuid::Uuid;

#[derive(Default)]
pub struct Timer {
    pub id: Uuid,
    pub name: String,
    pub desc: String,
    pub created_at: DateTime<Local>,
    pub session_count: i32,
    pub duration: Duration,
}

impl Timer {
    pub fn new(req_arg_list: RequestArg) -> Result<Self, Box<dyn Error>> {
        let (name, desc) = match req_arg_list {
            RequestArg::TimerInfo { name, desc } => Ok((name, desc)),
            _ => Err("couldn't parse the description of the timer'"),
        }?;

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            desc,
            session_count: 0,
            ..Default::default()
        })
    }

    pub fn stop(_req_arg_list: RequestArg) -> Result<Self, Box<dyn Error>> {
        todo!("not implemented")
    }

    pub fn start(_req_arg_list: RequestArg) -> Result<Self, Box<dyn Error>> {
        todo!("not implemented")
    }
}
