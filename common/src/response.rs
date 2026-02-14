use std::fmt::Display;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub id: Uuid,
    pub name: String,
    pub desc: String,
    pub created_at: DateTime<Local>,
    pub session_count: i32,
}

impl Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "id: {}\nname: {}\ndesc: {}\ncreated_at: {}\nsession_cound: {}",
            self.id, self.name, self.desc, self.created_at, self.session_count
        )
    }
}
