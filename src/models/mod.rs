use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// what should the Task hold as in informations
#[derive(Serialize, Deserialize, Debug, Clone, sqlx::FromRow)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub categorie: String,
    pub description: String,
    pub progress: i16,
    pub achieved: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
//when u create a task, what you actually have control of
#[derive(Serialize, Deserialize, Debug)]
pub struct CreateTaskRequest {
    pub title: String,
    pub categorie: String,
    pub description: String,
}
// same thing with creation but added progress and if the task is achieved to update your task progress
#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub categorie: Option<String>,
    pub description: Option<String>,
    pub progress: Option<i16>,
    pub achieved: Option<bool>,
}
