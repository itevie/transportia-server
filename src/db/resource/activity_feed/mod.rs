use crate::db::Database;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct ActivityFeed {
    pool: PgPool,
    db: Arc<Database>,
}

pub struct ActivityFeedQuery {
    pub page_length: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivityFeed {
    pub async fn search_feed(&self, _query: &ActivityFeedQuery) {}
}
