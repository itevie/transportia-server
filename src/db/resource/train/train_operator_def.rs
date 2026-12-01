use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, FromRow)]
pub struct TrainOperator {
    pub id: i64,
    pub name: String,
    pub location: Option<String>,
    pub website: Option<String>,
}
