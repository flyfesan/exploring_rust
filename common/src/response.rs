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
